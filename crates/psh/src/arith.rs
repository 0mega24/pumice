//! Arithmetic expansion (XCU 2.6.4).

use crate::expand::expand_body;
use crate::shell::{Flow, Shell, report};

/// The value of `$((text))` as decimal text. `text` is expanded as in double quotes first, then
/// evaluated. An error is an expansion error: the shell exits with status 2 (XCU 2.8.1).
pub(crate) fn expand(
    sh: &mut Shell,
    src: &str,
    offset: usize,
    text: &str,
) -> Result<Vec<u8>, Flow> {
    let word = psh_syntax::parse_arithmetic(text)
        .or_else(|err| fail(src, offset, &format!("arithmetic expression: {}", err.message)))?;
    // The spans of `word` are offsets into `text`. As in double quotes: no tilde expansion.
    let expr = expand_body(sh, text, &word.parts)?;
    let value = integer(sh, &expr).or_else(|message| fail(src, offset, &message))?;
    Ok(value.to_string().into_bytes())
}

/// The value of the expression `expr`, which is expanded already, or a message.
pub(crate) fn integer(sh: &mut Shell, expr: &[u8]) -> Result<i64, String> {
    let shown = String::from_utf8_lossy(expr);
    eval(sh, expr).map_err(|message| format!("arithmetic expression: {message}: \"{shown}\""))
}

fn fail<T>(src: &str, offset: usize, message: &str) -> Result<T, Flow> {
    report(src, offset, message);
    Err(Flow::Fatal(2))
}

/// Operators of the binary levels, loosest first. All are left to right.
const LEVELS: [&[&[u8]]; 10] = [
    &[b"||"],
    &[b"&&"],
    &[b"|"],
    &[b"^"],
    &[b"&"],
    &[b"==", b"!="],
    &[b"<", b"<=", b">", b">="],
    &[b"<<", b">>"],
    &[b"+", b"-"],
    &[b"*", b"/", b"%"],
];

/// Every operator token, longest first, so that `<<=` is not read as `<<` and `=`.
const TOKENS: [&[u8]; 18] = [
    b"<<=", b">>=", b"<<", b">>", b"<=", b">=", b"==", b"!=", b"&&", b"||", b"*=", b"/=", b"%=",
    b"+=", b"-=", b"&=", b"^=", b"|=",
];

const SINGLE: &[u8] = b"*/%+-<>&^|=?:!~()";

type Num = Result<i64, &'static str>;

/// Evaluates the expression `expr`. Assignments in it change the variables of `sh`.
fn eval(sh: &mut Shell, expr: &[u8]) -> Num {
    let mut p = Parser { sh, src: expr, pos: 0, live: true };
    p.skip_blanks();
    if p.pos == expr.len() {
        return Ok(0);
    }
    let value = p.assign()?;
    p.skip_blanks();
    if p.pos < expr.len() { Err("syntax error") } else { Ok(value) }
}

struct Parser<'a> {
    sh: &'a mut Shell,
    src: &'a [u8],
    pos: usize,

    /// False inside the side of `&&`, `||` or `?:` that is not taken: it is parsed, not evaluated.
    live: bool,
}

impl<'a> Parser<'a> {
    fn skip_blanks(&mut self) {
        while self.src.get(self.pos).is_some_and(|b| matches!(b, b' ' | b'\t' | b'\n')) {
            self.pos += 1;
        }
    }

    /// The operator at the cursor after blanks, not consumed. Empty when there is none.
    fn peek_op(&mut self) -> &'static [u8] {
        self.skip_blanks();
        let rest = self.rest();
        if let Some(tok) = TOKENS.iter().find(|t| rest.starts_with(t)) {
            return tok;
        }
        SINGLE
            .iter()
            .position(|c| rest.first() == Some(c))
            .and_then(|i| SINGLE.get(i..=i))
            .unwrap_or(b"")
    }

    fn rest(&self) -> &'a [u8] {
        self.src.get(self.pos..).unwrap_or_default()
    }

    /// The run of letters, digits and `_` at the cursor after blanks, not consumed.
    fn word(&mut self) -> &'a [u8] {
        self.skip_blanks();
        let rest = self.rest();
        let len = rest.iter().take_while(|b| b.is_ascii_alphanumeric() || **b == b'_').count();
        rest.get(..len).unwrap_or_default()
    }

    fn eat(&mut self, op: &[u8]) -> bool {
        let found = self.peek_op() == op;
        if found {
            self.pos += op.len();
        }
        found
    }

    /// The name at the cursor and the end of the name, without consuming it.
    fn name(&mut self) -> Option<(&'a [u8], usize)> {
        let name = self.word();
        crate::shell::is_name(name).then_some((name, self.pos + name.len()))
    }

    /// An error of value (overflow, zero divisor) is not an error where nothing is evaluated.
    fn value(&self, result: Num) -> Num {
        if self.live { result } else { Ok(0) }
    }

    fn assign(&mut self) -> Num {
        if let Some((name, end)) = self.name() {
            let save = self.pos;
            self.pos = end;
            let op = self.peek_op();
            if op == b"="
                || (op.len() >= 2
                    && op.ends_with(b"=")
                    && !matches!(op, b"==" | b"!=" | b"<=" | b">="))
            {
                self.pos += op.len();
                let right = self.assign()?;
                if !self.live {
                    return Ok(0);
                }
                let value = if op == b"=" {
                    right
                } else {
                    let old = self.variable(name)?;
                    apply(op.split_last().map_or(op, |(_, arith)| arith), old, right)?
                };
                self.sh
                    .set_var(name, value.to_string().into_bytes())
                    .map_err(|_| "read-only variable")?;
                return Ok(value);
            }
            self.pos = save;
        }
        self.ternary()
    }

    fn ternary(&mut self) -> Num {
        let cond = self.binary(0)?;
        if !self.eat(b"?") {
            return Ok(cond);
        }
        let live = self.live;
        self.live = live && cond != 0;
        let yes = self.assign()?;
        self.live = live;
        if !self.eat(b":") {
            return Err("syntax error: missing \":\"");
        }
        self.live = live && cond == 0;
        let no = self.assign()?;
        self.live = live;
        Ok(if cond != 0 { yes } else { no })
    }

    fn binary(&mut self, level: usize) -> Num {
        let Some(ops) = LEVELS.get(level) else { return self.unary() };
        let mut left = self.binary(level + 1)?;
        loop {
            let op = self.peek_op();
            if !ops.contains(&op) {
                return Ok(left);
            }
            self.pos += op.len();
            let live = self.live;
            // The right side of `&&` and `||` is not evaluated when the left side decides.
            self.live = live && !((op == b"&&" && left == 0) || (op == b"||" && left != 0));
            let right = self.binary(level + 1);
            self.live = live;
            let right = right?;
            left = match op {
                b"&&" => i64::from(left != 0 && right != 0),
                b"||" => i64::from(left != 0 || right != 0),
                _ => self.value(apply(op, left, right))?,
            };
        }
    }

    fn unary(&mut self) -> Num {
        let op = self.peek_op();
        match op {
            b"+" | b"-" | b"~" | b"!" => {
                self.pos += 1;
                let v = self.unary()?;
                match op {
                    b"-" => self.value(v.checked_neg().ok_or("arithmetic overflow")),
                    b"~" => Ok(!v),
                    b"!" => Ok(i64::from(v == 0)),
                    _ => Ok(v),
                }
            }
            b"(" => {
                self.pos += 1;
                let v = self.assign()?;
                if self.eat(b")") { Ok(v) } else { Err("syntax error: missing \")\"") }
            }
            _ => self.operand(),
        }
    }

    fn operand(&mut self) -> Num {
        let word = self.word();
        let Some(first) = word.first() else { return Err("syntax error: operand expected") };
        self.pos += word.len();
        if first.is_ascii_digit() { constant(word) } else { self.value(self.variable(word)) }
    }

    /// The value of a variable: a constant, with blanks and a sign allowed. Unset is 0, or an error
    /// with `set -u` (XCU 2.14 `set`).
    fn variable(&self, name: &[u8]) -> Num {
        let Some(text) = self.sh.var(name) else {
            return if self.sh.options.nounset { Err("parameter not set") } else { Ok(0) };
        };
        let text = text.trim_ascii();
        let (negative, digits) = match text.split_first() {
            Some((b'-', rest)) => (true, rest),
            Some((b'+', rest)) => (false, rest),
            _ => (false, text),
        };
        if text.is_empty() {
            return Ok(0);
        }
        let value = constant(digits)?;
        if negative { Ok(-value) } else { Ok(value) }
    }
}

/// A decimal, octal (`0` prefix) or hex (`0x` prefix) constant that fits `i64`.
fn constant(word: &[u8]) -> Num {
    let (radix, digits) = match word {
        [b'0', b'x' | b'X', rest @ ..] => (16, rest),
        [b'0', rest @ ..] if !rest.is_empty() => (8, rest),
        _ => (10, word),
    };
    let text = std::str::from_utf8(digits).map_err(|_| "invalid number")?;
    if !text.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err("invalid number");
    }
    i64::from_str_radix(text, radix).map_err(|_| "invalid number")
}

/// One binary operator with checked arithmetic.
fn apply(op: &[u8], a: i64, b: i64) -> Num {
    const OVERFLOW: &str = "arithmetic overflow";
    match op {
        b"+" => a.checked_add(b).ok_or(OVERFLOW),
        b"-" => a.checked_sub(b).ok_or(OVERFLOW),
        b"*" => a.checked_mul(b).ok_or(OVERFLOW),
        b"/" | b"%" if b == 0 => Err("division by zero"),
        b"/" => a.checked_div(b).ok_or(OVERFLOW),
        b"%" => a.checked_rem(b).ok_or(OVERFLOW),
        b"<<" | b">>" => {
            let count =
                u32::try_from(b).ok().filter(|c| *c < 64).ok_or("shift count out of range")?;
            Ok(if op == b"<<" { a << count } else { a >> count })
        }
        b"<" => Ok(i64::from(a < b)),
        b"<=" => Ok(i64::from(a <= b)),
        b">" => Ok(i64::from(a > b)),
        b">=" => Ok(i64::from(a >= b)),
        b"==" => Ok(i64::from(a == b)),
        b"!=" => Ok(i64::from(a != b)),
        b"&" => Ok(a & b),
        b"^" => Ok(a ^ b),
        b"|" => Ok(a | b),
        _ => Err("syntax error"),
    }
}

#[cfg(test)]
mod tests;
