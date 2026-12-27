//! `test` and `[` (XCU test): the parser of dash, where `-a` binds tighter than `-o`. Also the tests
//! of `[[ ]]`.

use std::os::fd::RawFd;

use psh_syntax::{Test, Word};

use crate::arith::Number;
use crate::expand::{Mode, expand};
use crate::field::{Field, Origin};
use crate::pattern::{Pattern, regex};
use crate::shell::{Flow, Key, Shell, Value, deeper, enough_stack, is_name, report};
use crate::{arith, array, sys};

type Truth = Result<bool, String>;

/// Runs `test` or `[` with `argv`, the name first. Gives 0 for true, 1 for false and 2 for an error.
pub(super) fn run(sh: &mut Shell, src: &str, offset: usize, argv: &[Vec<u8>]) -> u8 {
    let mut words = argv.get(1..).unwrap_or_default();
    if argv.first().is_some_and(|name| name == b"[") {
        match words.split_last() {
            Some((last, rest)) if last == b"]" => words = rest,
            _ => {
                report(src, offset, "[: missing ]");
                return 2;
            }
        }
    }
    match evaluate(sh, words) {
        Ok(truth) => u8::from(!truth),
        Err(message) => {
            report(src, offset, format_args!("test: {message}"));
            2
        }
    }
}

fn evaluate(sh: &mut Shell, args: &[Vec<u8>]) -> Truth {
    match args {
        // The rules of XCU test for up to four arguments, which the grammar below gets wrong.
        [lhs, op, rhs] if is_binary(sh, op) => binary(op, lhs, rhs),
        [bang, rest @ ..] if bang == b"!" && rest.len() < 4 => Ok(!evaluate(sh, rest)?),
        [open, inner @ .., close]
            if open == b"(" && close == b")" && (1..3).contains(&inner.len()) =>
        {
            evaluate(sh, inner)
        }
        _ => {
            let mut parser = Parser { sh, args, pos: 0 };
            let truth = parser.or()?;
            parser.finish()?;
            Ok(truth)
        }
    }
}

struct Parser<'a> {
    sh: &'a mut Shell,
    args: &'a [Vec<u8>],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&'a [u8]> {
        self.args.get(self.pos).map(Vec::as_slice)
    }

    /// The error for an argument that no rule takes: it names the one before it, as dash does.
    fn unexpected(&self) -> String {
        let before =
            self.pos.checked_sub(1).and_then(|i| self.args.get(i)).map_or(&[][..], Vec::as_slice);
        format!("{}: unexpected operator", String::from_utf8_lossy(before))
    }

    fn finish(&self) -> Result<(), String> {
        if self.peek().is_some() { Err(self.unexpected()) } else { Ok(()) }
    }

    fn or(&mut self) -> Truth {
        let mut truth = self.and()?;
        while self.peek() == Some(b"-o") {
            self.pos += 1;
            truth |= self.and()?;
        }
        Ok(truth)
    }

    fn and(&mut self) -> Truth {
        let mut truth = self.not()?;
        while self.peek() == Some(b"-a") {
            self.pos += 1;
            truth &= self.not()?;
        }
        Ok(truth)
    }

    fn not(&mut self) -> Truth {
        if sys::stack_is_low() {
            return Err("expression nested too deeply".to_owned());
        }
        // A `!` at the end is false negated, which gives the same truth as the string `!`.
        if self.peek() == Some(b"!") {
            self.pos += 1;
            return Ok(!self.not()?);
        }
        self.primary()
    }

    fn primary(&mut self) -> Truth {
        // dash reads a missing operand after `-a`, `-o` or `!` as false.
        let Some(first) = self.peek() else {
            return Ok(false);
        };
        // An operator that lacks its operands is a plain string, as in dash. A binary operator
        // wins over a unary one: `-n = x` compares two strings.
        let operands = self.args.get(self.pos + 1..).unwrap_or_default();
        if first == b"(" && !operands.is_empty() {
            self.pos += 1;
            if self.peek() == Some(b")") {
                self.pos += 1;
                return Ok(false);
            }
            let truth = self.or()?;
            return match self.peek() {
                Some(b")") => {
                    self.pos += 1;
                    Ok(truth)
                }
                Some(_) => Err(self.unexpected()),
                None => Err("closing paren expected".to_owned()),
            };
        }
        if let [op, rhs, ..] = operands
            && is_binary(self.sh, op)
        {
            self.pos += 3;
            return binary(op, first, rhs);
        }
        if let [b'-', letter] = *first
            && let [arg, ..] = operands
            && (b"bcdefghkLOGprsStuwxzn".contains(&letter)
                // `-o` is an option test only where it can not be the binary operator.
                || !self.sh.options.posix && (letter == b'v' || letter == b'o' && operands.len() == 1))
        {
            self.pos += 2;
            return unary(self.sh, letter, arg, true);
        }
        self.pos += 1;
        Ok(!first.is_empty())
    }
}

/// `==` is `=` outside posix mode.
fn is_binary(sh: &Shell, op: &[u8]) -> bool {
    BINARY.contains(&op) || (op == b"==" && !sh.options.posix)
}

const BINARY: [&[u8]; 13] = [
    b"=", b"!=", b"<", b">", b"-eq", b"-ne", b"-gt", b"-ge", b"-lt", b"-le", b"-nt", b"-ot", b"-ef",
];

/// A unary test; for `quoted` see [`is_set`].
fn unary(sh: &mut Shell, letter: u8, arg: &[u8], quoted: bool) -> Truth {
    Ok(match letter {
        b'v' => return is_set(sh, arg, quoted),
        // bash has this option on at a prompt; `set` has it not.
        b'o' => sh.options.interactive && arg == b"history" || sh.options.is_on(arg),
        b'n' => !arg.is_empty(),
        b'z' => arg.is_empty(),
        b't' => RawFd::try_from(number(arg)?).is_ok_and(sys::is_tty),
        _ => sys::file_test(letter, arg),
    })
}

/// `-v`: true for a set variable, positional parameter or element. With `quoted` (`test`, and `[[ ]]`
/// when the `[` is not from the source) the subscript is data, see [`array::data_subscript`].
fn is_set(sh: &mut Shell, operand: &[u8], quoted: bool) -> Truth {
    let text = String::from_utf8_lossy(operand);
    let Some((name, rest)) = text.split_once('[') else {
        let known = is_name(operand) || operand.iter().all(u8::is_ascii_digit);
        return Ok(known && sh.param(&text).is_some());
    };
    let Some(subscript) = rest.strip_suffix(']').filter(|_| is_name(name.as_bytes())) else {
        return Ok(false);
    };
    let name = name.as_bytes();
    let value = sh.vars.get(name).and_then(|var| var.value.as_ref());
    let assoc = matches!(value, Some(Value::Assoc(_)));
    if matches!(subscript, "@" | "*") && !assoc {
        return Ok(value.is_some_and(|value| !value.values().is_empty()));
    }
    let mut key = subscript.as_bytes().to_vec();
    if quoted {
        let found = array::data_subscript(sh, rest.as_bytes(), true);
        let (expanded, len) = found.map_err(|message| format!("{text}: {message}"))?;
        if len < rest.len() {
            return Ok(false);
        }
        key = expanded;
    }
    let key = if assoc {
        Some(Key::Name(key))
    } else {
        let index = arith::integer(sh, &key, false)?;
        array::index_key(sh, name, index)
    };
    Ok(key.is_some_and(|key| sh.element(name, &key).is_some()))
}

fn binary(op: &[u8], lhs: &[u8], rhs: &[u8]) -> Truth {
    Ok(match op {
        b"=" | b"==" => lhs == rhs,
        b"!=" => lhs != rhs,
        b"<" => lhs < rhs,
        b">" => lhs > rhs,
        b"-nt" | b"-ot" | b"-ef" => sys::file_cmp(op, lhs, rhs),
        _ => compare(op, number(lhs)?, number(rhs)?),
    })
}

fn compare<T: PartialOrd + Copy>(op: &[u8], lhs: T, rhs: T) -> bool {
    match op {
        b"-eq" => lhs == rhs,
        b"-ne" => lhs != rhs,
        b"-gt" => lhs > rhs,
        b"-ge" => lhs >= rhs,
        b"-lt" => lhs < rhs,
        _ => lhs <= rhs,
    }
}

/// The field of a word in `[[ ]]` or of a here-string, where spaces join the values of `"$@"`.
pub(crate) fn operand(sh: &mut Shell, src: &str, word: &Word) -> Result<Field, Flow> {
    Ok(expand(sh, src, word, Mode::Test)?.pop().unwrap_or_default())
}

/// The result of `[[ test ]]`. An error in it is reported, and is [`Flow::Error`]: it fails the
/// command only.
pub(crate) fn conditional(
    sh: &mut Shell,
    src: &str,
    offset: usize,
    test: &Test,
) -> Result<bool, Flow> {
    deeper(sh, src, offset, None)?;
    let fail = |message: &str| {
        report(src, offset, format_args!("[[: {message}"));
        Flow::Error(2)
    };
    let (left, op, right) = match test {
        Test::List(groups) => {
            'groups: for group in groups {
                for part in group {
                    if !conditional(sh, src, offset, part)? {
                        continue 'groups;
                    }
                }
                return Ok(true);
            }
            return Ok(false);
        }
        Test::Not(inner) => return Ok(!conditional(sh, src, offset, inner)?),
        Test::Word(word) => return Ok(!operand(sh, src, word)?.parts().0.is_empty()),
        Test::Unary(letter, word) => {
            let arg = operand(sh, src, word)?;
            let (bytes, origin) = arg.parts();
            let open = bytes.iter().zip(origin).find(|(b, _)| **b == b'[');
            let quoted = open.is_some_and(|(_, from)| *from != Origin::Literal);
            let letter = u8::try_from(*letter).unwrap_or_default();
            return unary(sh, letter, bytes, quoted).map_err(|message| fail(&message));
        }
        Test::Binary(left, op, right) => (left, *op, right),
    };
    let left = operand(sh, src, left)?.into_bytes();
    let right = operand(sh, src, right)?;
    match op {
        "==" | "=" | "!=" => {
            let pattern = Pattern::test(&right, &sh.options).folded(sh.options.nocasematch);
            let found = pattern.matches(&left);
            enough_stack()?;
            Ok(found == (op != "!="))
        }
        "=~" => {
            let found = sys::regex_match(&regex(&right), &left, sh.options.nocasematch);
            let found = found.ok_or_else(|| fail("bad regular expression"))?;
            let matched = !found.is_empty();
            let name = b"BASH_REMATCH";
            let groups = Value::Indexed(found.into_iter().enumerate().collect());
            // The groups are data: an integer attribute does not evaluate them.
            sh.change(name, |var| var.value = Some(groups))
                .map_err(|err| fail(&format!("BASH_REMATCH: {err}")))?;
            Ok(matched)
        }
        "<" | ">" | "-nt" | "-ot" | "-ef" => {
            binary(op.as_bytes(), &left, right.parts().0).map_err(|message| fail(&message))
        }
        _ => {
            let mut value = |expr: &[u8]| {
                let result = arith::number(sh, expr, true);
                arith::checked(src, offset, result)?.ok_or(Flow::Error(1))
            };
            let (left, right) = (value(&left)?, value(right.parts().0)?);
            Ok(match (left, right) {
                (Number::Int(left), Number::Int(right)) => compare(op.as_bytes(), left, right),
                (left, right) => compare(op.as_bytes(), left.float(), right.float()),
            })
        }
    }
}

/// An integer as dash reads it: white space around it and a sign are fine, a number too large for
/// 64 bits gives the nearest limit, and anything else is an error.
fn number(arg: &[u8]) -> Result<i64, String> {
    let illegal = || format!("Illegal number: {}", String::from_utf8_lossy(arg));
    let trimmed = arg.trim_ascii();
    let (negative, digits) = match trimmed {
        [b'-', rest @ ..] => (true, rest),
        [b'+', rest @ ..] => (false, rest),
        _ => (false, trimmed),
    };
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return Err(illegal());
    }
    let magnitude = digits
        .iter()
        .fold(0_i64, |acc, &d| acc.saturating_mul(10).saturating_add(i64::from(d - b'0')));
    Ok(if negative { -magnitude } else { magnitude })
}

#[cfg(test)]
mod tests;
