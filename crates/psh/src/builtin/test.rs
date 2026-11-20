//! `test` and `[` (XCU test): the parser of dash, where `-a` binds tighter than `-o`.

use std::os::fd::RawFd;

use crate::shell::report;
use crate::sys;

type Truth = Result<bool, String>;

/// Runs `test` or `[` with `argv`, the name first. Gives 0 for true, 1 for false and 2 for an error.
pub(super) fn run(src: &str, offset: usize, argv: &[Vec<u8>]) -> u8 {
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
    match evaluate(words) {
        Ok(truth) => u8::from(!truth),
        Err(message) => {
            report(src, offset, format_args!("test: {message}"));
            2
        }
    }
}

fn evaluate(args: &[Vec<u8>]) -> Truth {
    match args {
        // The rules of XCU test for up to four arguments, which the grammar below gets wrong.
        [lhs, op, rhs] if BINARY.contains(&op.as_slice()) => binary(op, lhs, rhs),
        [bang, rest @ ..] if bang == b"!" && rest.len() < 4 => Ok(!evaluate(rest)?),
        [open, inner @ .., close]
            if open == b"(" && close == b")" && (1..3).contains(&inner.len()) =>
        {
            evaluate(inner)
        }
        _ => {
            let mut parser = Parser { args, pos: 0 };
            let truth = parser.or()?;
            parser.finish()?;
            Ok(truth)
        }
    }
}

struct Parser<'a> {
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
            && BINARY.contains(&op.as_slice())
        {
            self.pos += 3;
            return binary(op, first, rhs);
        }
        if let [b'-', letter] = *first
            && let [arg, ..] = operands
            && b"bcdefghkLOGprsStuwxzn".contains(&letter)
        {
            self.pos += 2;
            return unary(letter, arg);
        }
        self.pos += 1;
        Ok(!first.is_empty())
    }
}

const BINARY: [&[u8]; 13] = [
    b"=", b"!=", b"<", b">", b"-eq", b"-ne", b"-gt", b"-ge", b"-lt", b"-le", b"-nt", b"-ot", b"-ef",
];

fn unary(letter: u8, arg: &[u8]) -> Truth {
    Ok(match letter {
        b'n' => !arg.is_empty(),
        b'z' => arg.is_empty(),
        b't' => RawFd::try_from(number(arg)?).is_ok_and(sys::is_tty),
        _ => sys::file_test(letter, arg),
    })
}

fn binary(op: &[u8], lhs: &[u8], rhs: &[u8]) -> Truth {
    Ok(match op {
        b"=" => lhs == rhs,
        b"!=" => lhs != rhs,
        b"<" => lhs < rhs,
        b">" => lhs > rhs,
        b"-nt" | b"-ot" | b"-ef" => sys::file_cmp(op, lhs, rhs),
        _ => {
            let (lhs, rhs) = (number(lhs)?, number(rhs)?);
            match op {
                b"-eq" => lhs == rhs,
                b"-ne" => lhs != rhs,
                b"-gt" => lhs > rhs,
                b"-ge" => lhs >= rhs,
                b"-lt" => lhs < rhs,
                _ => lhs <= rhs,
            }
        }
    })
}

/// An integer as dash reads it: leading white space and a sign are fine, a number too large for
/// 64 bits gives the nearest limit, and anything else is an error.
fn number(arg: &[u8]) -> Result<i64, String> {
    let illegal = || format!("Illegal number: {}", String::from_utf8_lossy(arg));
    let trimmed = arg.trim_ascii_start();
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
