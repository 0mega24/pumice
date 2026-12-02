//! Arithmetic expansion (XCU 2.6.4), `(( ))` and `let`.

use psh_syntax::WordPart;

use crate::array;
use crate::expand::expand_body;
use crate::shell::{Flow, Key, Shell, Value, report};
use crate::sys;

/// The value of `$((text))` as decimal text. `text` is expanded as in double quotes first, then
/// evaluated. An error is an expansion error: the shell exits with status 2 (XCU 2.8.1).
pub(crate) fn expand(
    sh: &mut Shell,
    src: &str,
    offset: usize,
    text: &str,
) -> Result<Vec<u8>, Flow> {
    let expr = expand_text(sh, src, offset, text)?;
    let value = number(sh, &expr, false).or_else(|message| fail(src, offset, &message))?;
    Ok(value.text())
}

/// The expression `text` after its expansions. Its double quotes do nothing outside posix mode (bash).
fn expand_text(sh: &mut Shell, src: &str, offset: usize, text: &str) -> Result<Vec<u8>, Flow> {
    let quotes = !sh.options.posix && text.contains('"');
    if !quotes && !text.contains(['$', '`', '\\']) {
        return Ok(text.into());
    }
    let mut word = psh_syntax::parse_arithmetic(text, sh.options.posix)
        .or_else(|err| fail(src, offset, &format!("arithmetic expression: {}", err.message)))?;
    for part in &mut word.parts {
        if let WordPart::Literal(_, literal) = part {
            literal.retain(|c| !quotes || c != '"');
        }
    }
    // The spans of `word` are offsets into `text`. As in double quotes: no tilde expansion.
    expand_body(sh, text, &word.parts)
}

/// The value of the expression of a command. An error is reported and gives `None`, because it fails
/// only that command.
type Checked = Result<Option<Number>, Flow>;

/// The value of the expression `text` of `(( ))` and `for (( ; ; ))`.
pub(crate) fn command(sh: &mut Shell, src: &str, offset: usize, text: &str) -> Checked {
    if sh.options.posix {
        return fail(src, offset, "`((` is off in posix mode");
    }
    let expr = expand_text(sh, src, offset, text)?;
    let value = number(sh, &expr, false);
    checked(src, offset, value)
}

/// The result of [`number`] for a command. The error of `set -u` ends the shell (XCU 2.14 `set`).
pub(crate) fn checked(src: &str, offset: usize, value: Result<Number, String>) -> Checked {
    match value {
        Ok(value) => Ok(Some(value)),
        Err(message) if message.split(": ").nth(1) == Some(NOT_SET) => fail(src, offset, &message),
        Err(message) => {
            report(src, offset, message);
            Ok(None)
        }
    }
}

/// The value of [`number`] where only an integer has a use: a subscript or an integer variable.
pub(crate) fn integer(sh: &mut Shell, expr: &[u8], data: bool) -> Result<i64, String> {
    number(sh, expr, data).map(Number::int)
}

/// The value of the expression `expr`, or a message. It is `data`, or expanded already: in data the
/// subscripts are expanded.
pub(crate) fn number(sh: &mut Shell, expr: &[u8], data: bool) -> Result<Number, String> {
    let shown = String::from_utf8_lossy(expr);
    nested(sh, expr, 0, data)
        .map_err(|message| format!("arithmetic expression: {message}: \"{shown}\""))
}

fn fail<T>(src: &str, offset: usize, message: &str) -> Result<T, Flow> {
    report(src, offset, message);
    Err(Flow::Fatal(2))
}

/// Operators of the binary levels, loosest first. All but `**` are left to right.
const LEVELS: [&[&[u8]]; 11] = [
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
    &[b"**"],
];

/// Every operator token, longest first, so that `<<=` is not read as `<<` and `=`.
const TOKENS: [&[u8]; 19] = [
    b"<<=", b">>=", b"<<", b">>", b"<=", b">=", b"==", b"!=", b"&&", b"||", b"**", b"*=", b"/=",
    b"%=", b"+=", b"-=", b"&=", b"^=", b"|=",
];

const SINGLE: &[u8] = b"*/%+-<>&^|=?:!~(),";

/// The limit for the nesting of an expression, so that data can not use up the stack.
const MAX_DEPTH: usize = 256;

pub(crate) const BAD_SUBSCRIPT: &str = "bad array subscript";
pub(crate) const NOT_SET: &str = "parameter not set";
const OVERFLOW: &str = "arithmetic overflow";
const NO_OPERAND: &str = "syntax error: operand expected";

pub(crate) type Num<T = Number> = Result<T, &'static str>;

/// An integer, or outside posix mode a float, as in zsh (0039).
#[derive(Debug, Clone, Copy)]
pub(crate) enum Number {
    Int(i64),
    Float(f64),
}

impl Number {
    /// A float loses its fraction. One that is out of range gives the nearest limit, NaN gives 0.
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        reason = "the truncation is the conversion"
    )]
    fn int(self) -> i64 {
        match self {
            Self::Int(value) => value,
            Self::Float(value) => value as i64,
        }
    }

    #[expect(
        clippy::as_conversions,
        clippy::cast_precision_loss,
        reason = "C converts an integer operand this way"
    )]
    pub(crate) fn float(self) -> f64 {
        match self {
            Self::Int(value) => value as f64,
            Self::Float(value) => value,
        }
    }

    pub(crate) fn is_true(self) -> bool {
        match self {
            Self::Int(value) => value != 0,
            Self::Float(value) => value != 0.0,
        }
    }

    /// The text of zsh: 17 digits, and a point when nothing else shows that it is a float.
    fn text(self) -> Vec<u8> {
        let value = match self {
            Self::Int(value) => return value.to_string().into_bytes(),
            Self::Float(value) if value.is_nan() => return b"NaN".to_vec(),
            Self::Float(value) if value == f64::INFINITY => return b"Inf".to_vec(),
            Self::Float(value) if value == f64::NEG_INFINITY => return b"-Inf".to_vec(),
            Self::Float(value) => value,
        };
        let mut text = sys::format_float(b"", 0, 17, b'g', value).unwrap_or_default();
        if !text.iter().any(|b| matches!(b, b'.' | b'e')) {
            text.push(b'.');
        }
        text
    }
}

/// Evaluates the expression `expr`, `depth` levels deep in another one. Assignments in it change the
/// variables of `sh`. For `data` see [`integer`].
fn nested(sh: &mut Shell, expr: &[u8], depth: usize, data: bool) -> Num {
    let mut p = Parser { sh, src: expr, pos: 0, start: 0, live: true, depth, data };
    p.skip_blanks();
    if p.pos == expr.len() {
        return Ok(Number::Int(0));
    }
    let value = p.comma()?;
    p.skip_blanks();
    if p.pos < expr.len() { Err("syntax error") } else { Ok(value) }
}

struct Parser<'a> {
    sh: &'a mut Shell,
    src: &'a [u8],
    pos: usize,

    /// Where the last assignment expression starts: only a variable there can be its target.
    start: usize,

    /// False inside the side of `&&`, `||` or `?:` that is not taken: it is parsed, not evaluated.
    live: bool,

    /// The nesting, also of the expressions around this one.
    depth: usize,

    /// The expression is data, see [`integer`].
    data: bool,
}

/// A variable, or with a key an element. An empty name as the key is a bad subscript.
struct Place<'a> {
    name: &'a [u8],
    key: Option<Key>,
}

impl<'a> Parser<'a> {
    fn skip_blanks(&mut self) {
        self.pos += self.rest().iter().take_while(|b| matches!(b, b' ' | b'\t' | b'\n')).count();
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

    /// An error of value (overflow, zero divisor) is not an error where nothing is evaluated.
    fn value(&self, result: Num) -> Num {
        if self.live { result } else { Ok(Number::Int(0)) }
    }

    /// Runs `parse` one level deeper.
    fn deeper(&mut self, parse: impl FnOnce(&mut Self) -> Num) -> Num {
        if self.depth == MAX_DEPTH {
            return Err("expression nested too deeply");
        }
        self.depth += 1;
        let result = parse(self);
        self.depth -= 1;
        result
    }

    fn comma(&mut self) -> Num {
        let mut value = self.assign()?;
        while !self.sh.options.posix && self.eat(b",") {
            value = self.assign()?;
        }
        Ok(value)
    }

    fn assign(&mut self) -> Num {
        self.skip_blanks();
        self.start = self.pos;
        self.deeper(Self::ternary)
    }

    fn ternary(&mut self) -> Num {
        let cond = self.binary(0)?;
        if !self.eat(b"?") {
            return Ok(cond);
        }
        let live = self.live;
        self.live = live && cond.is_true();
        let yes = self.comma()?;
        self.live = live;
        if !self.eat(b":") {
            return Err("syntax error: missing \":\"");
        }
        self.live = live && !cond.is_true();
        let no = self.assign()?;
        self.live = live;
        Ok(if cond.is_true() { yes } else { no })
    }

    /// The operators of `level` and of the levels that bind tighter.
    fn binary(&mut self, level: usize) -> Num {
        let mut left = self.unary()?;
        loop {
            let op = self.peek_op();
            let power = op == b"**";
            let found = LEVELS.iter().position(|ops| ops.contains(&op));
            let Some(found) = found.filter(|&l| l >= level && !(power && self.sh.options.posix))
            else {
                return Ok(left);
            };
            self.pos += op.len();
            let live = self.live;
            // The right side of `&&` and `||` is not evaluated when the left side decides. Both
            // read a float as an integer (zsh): `0.5 || 0` is 0.
            let decided = |when: &[u8], value: bool| op == when && (left.int() != 0) == value;
            self.live = live && !(decided(b"&&", false) || decided(b"||", true));
            let right = self.deeper(|p| p.binary(if power { found } else { found + 1 }));
            self.live = live;
            let right = right?;
            left = match op {
                b"&&" => Number::Int(i64::from(left.int() != 0 && right.int() != 0)),
                b"||" => Number::Int(i64::from(left.int() != 0 || right.int() != 0)),
                _ => self.value(apply(op, left, right))?,
            };
        }
    }

    fn unary(&mut self) -> Num {
        let op = self.peek_op();
        let after = self.rest().get(2..).unwrap_or_default().trim_ascii_start();
        if let Some(step) = self.step()
            && after.first().is_some_and(|b| b.is_ascii_alphabetic() || *b == b'_')
        {
            self.pos += 2;
            let word = self.word();
            let place = self.place(word)?;
            let old = self.load(&place)?;
            return self.add(&place, old, step);
        }
        match op {
            b"+" | b"-" | b"~" | b"!" => {
                self.pos += 1;
                let v = self.deeper(Self::unary)?;
                match op {
                    b"-" => self.value(match v {
                        Number::Int(v) => v.checked_neg().map(Number::Int).ok_or(OVERFLOW),
                        Number::Float(v) => Ok(Number::Float(-v)),
                    }),
                    b"~" => Ok(Number::Int(!v.int())),
                    b"!" => Ok(Number::Int(i64::from(!v.is_true()))),
                    _ => Ok(v),
                }
            }
            b"(" => {
                self.pos += 1;
                let v = self.comma()?;
                if self.eat(b")") { Ok(v) } else { Err("syntax error: missing \")\"") }
            }
            _ => self.operand(),
        }
    }

    /// 1 for a `++` after blanks and -1 for a `--`, not consumed.
    fn step(&mut self) -> Option<i64> {
        self.skip_blanks();
        match self.rest() {
            _ if self.sh.options.posix => None,
            [b'+', b'+', ..] => Some(1),
            [b'-', b'-', ..] => Some(-1),
            _ => None,
        }
    }

    fn operand(&mut self) -> Num {
        let word = self.word();
        // zsh reads these names as floats; here a variable of that name comes first.
        let named = matches!(word, b"Inf" | b"NaN") && self.sh.var(word).is_none();
        let float = if named { Some(word.len()) } else { float_len(self.rest()) };
        if let Some(len) = float.filter(|_| !self.sh.options.posix) {
            let text = std::str::from_utf8(self.rest().get(..len).unwrap_or_default());
            self.pos += len;
            let value = text.ok().and_then(|text| text.parse().ok());
            return value.map(Number::Float).ok_or("bad floating point constant");
        }
        let Some(first) = word.first() else { return Err(NO_OPERAND) };
        let target = self.pos == self.start;
        if first.is_ascii_digit() {
            self.pos += word.len();
            let Some(after) = self.rest().strip_prefix(b"#").filter(|_| !self.sh.options.posix)
            else {
                return constant(word).map(Number::Int);
            };
            let digit = |b: &&u8| b.is_ascii_alphanumeric() || matches!(b, b'@' | b'_');
            let len = after.iter().take_while(digit).count();
            self.pos += 1 + len;
            return based(word, after.get(..len).unwrap_or_default()).map(Number::Int);
        }
        let place = self.place(word)?;
        let op = self.peek_op();
        if target && op.ends_with(b"=") && !LEVELS.iter().any(|ops| ops.contains(&op)) {
            self.pos += op.len();
            let arith = op.split_last().map_or(op, |(_, arith)| arith);
            let old = if arith.is_empty() { Number::Int(0) } else { self.load(&place)? };
            let mut value = self.assign()?;
            if !arith.is_empty() {
                value = self.value(apply(arith, old, value))?;
            }
            return self.store(&place, value);
        }
        let value = self.load(&place)?;
        // `n--1` stays `n - -1`, as POSIX reads it.
        if let Some(step) = self.step()
            && !self.rest().get(2).is_some_and(|b| b.is_ascii_alphanumeric() || b"_(~.".contains(b))
        {
            self.pos += 2;
            self.add(&place, value, step)?;
        }
        Ok(value)
    }

    /// The place of `name`, which is at the cursor, and of the subscript after it. A subscript is
    /// evaluated here and so one time only.
    fn place(&mut self, name: &'a [u8]) -> Result<Place<'a>, &'static str> {
        self.pos += name.len();
        if self.sh.options.posix || !self.rest().starts_with(b"[") {
            return Ok(Place { name, key: None });
        }
        self.pos += 1;
        let expanded;
        let (text, len) = if self.data {
            expanded = array::data_subscript(self.sh, self.rest(), self.live)?;
            (expanded.0.as_slice(), expanded.1)
        } else {
            let mut open = 1_usize;
            let close = self.rest().iter().position(|b| {
                open += usize::from(*b == b'[');
                open -= usize::from(*b == b']');
                open == 0
            });
            let close = close.ok_or("syntax error: missing \"]\"")?;
            (self.rest().get(..close).unwrap_or_default(), close + 1)
        };
        self.pos += len;
        let value = self.sh.vars.get(name).and_then(|var| var.value.as_ref());
        let key = if matches!(value, Some(Value::Assoc(_))) {
            // shortcut: a key with an odd `]`, or in single quotes that are data, is misread; upgrade
            // when an expression has the origin of its bytes, as a field has.
            let inner = text.strip_prefix(b"'").and_then(|key| key.strip_suffix(b"'"));
            let key = inner.filter(|_| !self.data).unwrap_or(text);
            Some(Key::Name(key.to_vec()))
        } else if len == 1 {
            return Err(NO_OPERAND);
        } else if self.live {
            let index = nested(self.sh, text, self.depth, false)?.int();
            array::index_key(self.sh, name, index).or(Some(Key::Name(Vec::new())))
        } else {
            None
        };
        Ok(Place { name, key })
    }

    /// The value of a place: a constant, with blanks and a sign allowed, or an expression. Unset is
    /// 0, or an error with `set -u` (XCU 2.14 `set`).
    fn load(&mut self, place: &Place<'_>) -> Num {
        let key = place.key.as_ref().unwrap_or(&Key::Index(0));
        let clock = self.sh.clock(place.name);
        let text = match clock.as_deref().or_else(|| self.sh.element(place.name, key)) {
            _ if !self.live => return Ok(Number::Int(0)),
            Some(text) => text.trim_ascii(),
            None if self.sh.options.nounset => return Err(NOT_SET),
            None => return Ok(Number::Int(0)),
        };
        let (negative, digits) = match text.split_first() {
            Some((b'-', rest)) => (true, rest),
            Some((b'+', rest)) => (false, rest),
            _ => (false, text),
        };
        if text.is_empty() {
            return Ok(Number::Int(0));
        }
        match constant(digits) {
            Ok(value) => Ok(Number::Int(if negative { -value } else { value })),
            Err(message) if self.sh.options.posix => Err(message),
            Err(_) => {
                let text = text.to_vec();
                nested(self.sh, &text, self.depth, true)
            }
        }
    }

    /// Sets a place to `value`, which is the result.
    fn store(&mut self, place: &Place<'_>, value: Number) -> Num {
        if !self.live {
            return Ok(Number::Int(0));
        }
        if matches!(&place.key, Some(Key::Name(name)) if name.is_empty()) {
            return Err(BAD_SUBSCRIPT);
        }
        self.sh
            .set_element(place.name, place.key.clone(), false, value.text())
            .map_err(|_| "read-only variable")?;
        Ok(value)
    }

    /// Sets a place to `old` plus `step`, which is the result.
    fn add(&mut self, place: &Place<'_>, old: Number, step: i64) -> Num {
        let new = self.value(apply(b"+", old, Number::Int(step)))?;
        self.store(place, new)
    }
}

/// The length of the float constant at the start of `s`: digits with a point or an exponent.
fn float_len(s: &[u8]) -> Option<usize> {
    s.first().filter(|b| b.is_ascii_digit() || **b == b'.')?;
    let digits = |from| s.iter().skip(from).take_while(|b| b.is_ascii_digit()).count();
    let mut len = digits(0);
    let point = s.get(len) == Some(&b'.');
    if point {
        len += 1 + digits(len + 1);
    }
    let sign = usize::from(matches!(s.get(len + 1), Some(b'+' | b'-')));
    let marker = matches!(s.get(len), Some(b'e' | b'E'));
    let power = if marker { digits(len + 1 + sign) } else { 0 };
    if power > 0 {
        len += 1 + sign + power;
    }
    (point || power > 0).then_some(len)
}

/// A decimal, octal (`0` prefix) or hex (`0x` prefix) constant that fits `i64`.
fn constant(word: &[u8]) -> Num<i64> {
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

/// The constant `base#digits` (bash): the digits above 9 are the letters, then `@` and `_`. The
/// case of a letter counts only in a base above 36.
fn based(prefix: &[u8], digits: &[u8]) -> Num<i64> {
    let text = std::str::from_utf8(prefix).ok().filter(|text| !text.starts_with('0'));
    let base = text.and_then(|text| text.parse().ok()).filter(|b| (2..=64).contains(b));
    let base: i64 = base.ok_or("invalid arithmetic base")?;
    let value = digits.iter().try_fold(0_i64, |value, &b| {
        let digit = i64::from(match b {
            b'0'..=b'9' => b - b'0',
            b'a'..=b'z' => b - b'a' + 10,
            b'A'..=b'Z' if base <= 36 => b - b'A' + 10,
            b'A'..=b'Z' => b - b'A' + 36,
            b'@' => 62,
            _ => 63,
        });
        value.checked_mul(base)?.checked_add(digit).filter(|_| digit < base)
    });
    value.filter(|_| !digits.is_empty()).ok_or("invalid number")
}

/// One binary operator. With a float operand the result is a float; the bit operators and the
/// shifts take both operands as integers.
fn apply(op: &[u8], a: Number, b: Number) -> Num {
    let bits = matches!(op, b"&" | b"^" | b"|" | b"<<" | b">>");
    let (x, y) = match (a, b) {
        (Number::Int(a), Number::Int(b)) => return integers(op, a, b).map(Number::Int),
        _ if bits => return integers(op, a.int(), b.int()).map(Number::Int),
        _ => (a.float(), b.float()),
    };
    match op {
        b"+" => Ok(Number::Float(x + y)),
        b"-" => Ok(Number::Float(x - y)),
        b"*" => Ok(Number::Float(x * y)),
        b"/" => Ok(Number::Float(x / y)),
        b"%" => Ok(Number::Float(x % y)),
        b"**" if x < 0.0 && y.fract() != 0.0 => Err("imaginary power"),
        b"**" => Ok(Number::Float(x.powf(y))),
        _ => compare(op, x, y).map(|holds| Number::Int(i64::from(holds))).ok_or("syntax error"),
    }
}

/// The result of a comparison operator, or `None` for another one.
fn compare<T: PartialOrd + Copy>(op: &[u8], a: T, b: T) -> Option<bool> {
    Some(match op {
        b"<" => a < b,
        b"<=" => a <= b,
        b">" => a > b,
        b">=" => a >= b,
        b"==" => a == b,
        b"!=" => a != b,
        _ => return None,
    })
}

/// [`apply`] for two integers, with checked arithmetic.
fn integers(op: &[u8], a: i64, b: i64) -> Num<i64> {
    match op {
        b"+" => a.checked_add(b).ok_or(OVERFLOW),
        b"-" => a.checked_sub(b).ok_or(OVERFLOW),
        b"*" => a.checked_mul(b).ok_or(OVERFLOW),
        b"**" => {
            let exponent = u32::try_from(b).map_err(|_| "exponent out of range")?;
            a.checked_pow(exponent).ok_or(OVERFLOW)
        }
        b"/" | b"%" if b == 0 => Err("division by zero"),
        b"/" => a.checked_div(b).ok_or(OVERFLOW),
        b"%" => a.checked_rem(b).ok_or(OVERFLOW),
        b"<<" | b">>" => {
            let count =
                u32::try_from(b).ok().filter(|c| *c < 64).ok_or("shift count out of range")?;
            Ok(if op == b"<<" { a << count } else { a >> count })
        }
        b"&" => Ok(a & b),
        b"^" => Ok(a ^ b),
        b"|" => Ok(a | b),
        _ => compare(op, a, b).map(i64::from).ok_or("syntax error"),
    }
}

#[cfg(test)]
mod tests;
