//! `echo` and `printf`, with the output of dash.

use super::{options, write_out};
use crate::arith;
use crate::array;
use crate::param::quote_for_input;
use crate::shell::{Exec, Shell, Value, is_name, report};
use crate::sys;

/// The byte that the escape at the start of `s` (the text after a backslash) stands for, and the
/// length of the escape. `None` for an unknown escape, which stays as typed. With `zero_prefix`
/// (the arguments of `echo` and `%b`), `\0` takes up to three more octal digits; in a `printf`
/// format, up to three digits in all.
fn escape(s: &[u8], zero_prefix: bool) -> Option<(u8, usize)> {
    let single = |byte| Some((byte, 1));
    match *s.first()? {
        b'a' => single(7),
        b'b' => single(8),
        b'f' => single(12),
        b'n' => single(b'\n'),
        b'r' => single(b'\r'),
        b't' => single(b'\t'),
        b'v' => single(11),
        b'\\' => single(b'\\'),
        b'0'..=b'7' => {
            let skip = usize::from(zero_prefix && s.first() == Some(&b'0'));
            let digits = s.get(skip..).unwrap_or_default().iter().take(3);
            let digits = digits.take_while(|b| (b'0'..=b'7').contains(b));
            let (value, count) = digits.fold((0_u8, 0), |(value, count), b| {
                (value.wrapping_mul(8).wrapping_add(b - b'0'), count + 1)
            });
            Some((value, skip + count))
        }
        _ => None,
    }
}

/// `\xHH` of zsh and bash: the value of one or two hex digits at the start of `s`, and the length
/// of the escape with its `x`. `None` when there is no digit.
fn hex(s: &[u8]) -> Option<(u8, usize)> {
    let digits: Vec<u32> = s.iter().take(2).map_while(|b| char::from(*b).to_digit(16)).collect();
    let value = digits.iter().fold(0, |acc, d| acc * 16 + d);
    (!digits.is_empty()).then(|| (u8::try_from(value).unwrap_or(0), digits.len() + 1))
}

/// `\uHHHH` and `\UHHHHHHHH` of bash and zsh: the UTF-8 of the code point that up to `max` hex
/// digits at the start of `s` give, and the length of the escape with its letter. No digit is NUL
/// in zsh and `None` in bash. `None` for a value that is no character (bash and zsh write bytes or
/// an error).
fn unicode(s: &[u8], max: usize, style: Style) -> Option<(Vec<u8>, usize)> {
    let digits: Vec<u32> = s.iter().take(max).map_while(|b| char::from(*b).to_digit(16)).collect();
    let value = digits.iter().fold(0, |acc, d| acc * 16 + d);
    let found = char::from_u32(value).filter(|_| style == Style::Zsh || !digits.is_empty())?;
    Some((found.to_string().into_bytes(), digits.len() + 1))
}

/// The escapes that `echo`, `%b` and zsh's `print` read: `Dash` is XSI. `Zsh` and `Bash`
/// (`echo -e`) add `\e`, `\x`, `\u` and `\U`. `Zsh` also has `\C-x` and `\M-x`; `Bash` takes
/// `\0nnn` as octal but `\1` to `\7` as text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Style {
    Dash,
    Zsh,
    Bash,
}

/// Appends `text` with its escapes made, as `echo` and `%b` read them. Gives true at `\c`, which
/// ends all output.
pub(crate) fn unescape(text: &[u8], out: &mut Vec<u8>, style: Style) -> bool {
    let mut at = 0;
    // The `\C` and `\M` of zsh wait for the next byte. `meta` is 2 for `\M` after `\C`: zsh then
    // sets the high bit before it makes the control byte.
    let (mut control, mut meta) = (false, 0_u8);
    while let Some(&byte) = text.get(at) {
        at += 1;
        let start = out.len();
        if byte == b'\\' {
            let rest = text.get(at..).unwrap_or_default();
            if rest.first() == Some(&b'c') {
                return true;
            }
            let tail = rest.get(1..).unwrap_or_default();
            if style == Style::Zsh
                && let Some(&letter @ (b'C' | b'M')) = rest.first()
            {
                if letter == b'C' {
                    control = true;
                } else {
                    meta = 1 + u8::from(control);
                }
                at += 1 + usize::from(tail.first() == Some(&b'-'));
                continue;
            }
            let found = match rest.first() {
                Some(b'e' | b'E') if style != Style::Dash => Some((vec![27], 1)),
                Some(b'x') if style != Style::Dash => {
                    hex(tail).map(|(value, len)| (vec![value], len))
                }
                Some(b'u') if style != Style::Dash => unicode(tail, 4, style),
                Some(b'U') if style != Style::Dash => unicode(tail, 8, style),
                Some(b'1'..=b'7') if style == Style::Bash => None,
                _ => escape(rest, style != Style::Zsh).map(|(value, len)| (vec![value], len)),
            };
            match found {
                Some((bytes, len)) => {
                    out.extend(bytes);
                    at += len;
                    // `\C` and `\M` pass over a `\u` character.
                    if matches!(rest.first(), Some(b'u' | b'U')) {
                        continue;
                    }
                }
                // zsh drops the backslash of an unknown escape here, so they act on its letter.
                None if control || meta > 0 => {}
                None => out.push(b'\\'),
            }
        } else {
            out.push(byte);
        }
        if let Some(first) = out.get_mut(start) {
            if meta == 2 {
                *first |= 0x80;
            }
            if control {
                *first = if *first == b'?' { 0x7f } else { *first & 0x9f };
            }
            if meta == 1 {
                *first |= 0x80;
            }
            (control, meta) = (false, 0);
        }
    }
    false
}

/// `echo [-n] [string...]`: only `-n` as the first argument is an option. Outside posix mode `-e`,
/// `-E` and the joined forms are options too, as in bash; `-E` keeps backslashes.
pub(super) fn echo(src: &str, offset: usize, args: &[Vec<u8>], posix: bool) -> u8 {
    let (mut newline, mut strings) = match args.split_first() {
        Some((first, rest)) if first == b"-n" => (false, rest),
        _ => (true, args),
    };
    let mut style = Some(Style::Dash);
    while !posix && let Some((word, rest)) = strings.split_first() {
        let flags = word.strip_prefix(b"-").unwrap_or_default();
        // `-n` alone first is text here, as in dash; after `-e` or `-E` it is an option.
        let known = !flags.is_empty() && flags.iter().all(|c| b"neE".contains(c));
        if !known || (style == Some(Style::Dash) && !flags.iter().any(|c| b"eE".contains(c))) {
            break;
        }
        newline &= !flags.contains(&b'n');
        style = match flags.iter().rfind(|c| b"eE".contains(c)) {
            Some(b'e') => Some(Style::Bash),
            Some(_) => None,
            None => style,
        };
        strings = rest;
    }
    let mut out = Vec::new();
    for (index, string) in strings.iter().enumerate() {
        if index > 0 {
            out.push(b' ');
        }
        match style {
            Some(style) if unescape(string, &mut out, style) => {
                return write_out(src, offset, "echo", &out);
            }
            Some(_) => {}
            None => out.extend_from_slice(string),
        }
    }
    if newline {
        out.push(b'\n');
    }
    write_out(src, offset, "echo", &out)
}

/// A width or precision: a number in the format, or the next argument (`*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Count {
    Fixed(usize),
    Star,
}

/// One conversion of a format: `%`, the flags, the width, the precision and the letter.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Spec {
    flags: Vec<u8>,
    width: Option<Count>,
    precision: Option<Count>,
    conversion: u8,
}

/// A part of a format.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Piece {
    Text(Vec<u8>),
    Conversion(Spec),

    /// A format error. It ends the format: the pieces before it still run.
    Bad(String),
}

/// Reads the number at the start of `at` in `format`. Gives `None` when there is no digit.
fn digits(format: &[u8], at: &mut usize) -> Option<usize> {
    let count = format.get(*at..)?.iter().take_while(|b| b.is_ascii_digit()).count();
    let text = format.get(*at..*at + count)?;
    *at += count;
    let value = text
        .iter()
        .fold(0_usize, |acc, b| acc.saturating_mul(10).saturating_add(usize::from(b - b'0')));
    (count > 0).then_some(value)
}

/// Reads a width or precision: `*` or digits.
fn count(format: &[u8], at: &mut usize) -> Option<Count> {
    if format.get(*at) == Some(&b'*') {
        *at += 1;
        return Some(Count::Star);
    }
    digits(format, at).map(Count::Fixed)
}

/// Splits a `printf` format into text and conversions, with the escapes of the text made. `%q`
/// is no conversion in posix mode.
fn parse(format: &[u8], posix: bool) -> Vec<Piece> {
    let mut pieces = Vec::new();
    let mut text = Vec::new();
    let mut at = 0;
    while let Some(&byte) = format.get(at) {
        at += 1;
        match byte {
            b'\\' => match escape(format.get(at..).unwrap_or_default(), false) {
                Some((value, len)) => {
                    text.push(value);
                    at += len;
                }
                None => text.push(b'\\'),
            },
            b'%' if format.get(at) == Some(&b'%') => {
                text.push(b'%');
                at += 1;
            }
            b'%' => {
                let start = at - 1;
                let flags = format.get(at..).unwrap_or_default();
                let flags: Vec<u8> =
                    flags.iter().copied().take_while(|b| b"-+ #0".contains(b)).collect();
                at += flags.len();
                let width = count(format, &mut at);
                let mut precision = None;
                if format.get(at) == Some(&b'.') {
                    at += 1;
                    precision = Some(count(format, &mut at).unwrap_or(Count::Fixed(0)));
                }
                let conversion = format.get(at).copied();
                let piece = match conversion {
                    Some(letter)
                        if b"diouxXcsbeEfFgG".contains(&letter) || (letter == b'q' && !posix) =>
                    {
                        at += 1;
                        Piece::Conversion(Spec { flags, width, precision, conversion: letter })
                    }
                    Some(_) => {
                        let shown = String::from_utf8_lossy(format.get(start..=at).unwrap_or(b""));
                        Piece::Bad(format!("{shown}: invalid directive"))
                    }
                    None => Piece::Bad("missing format character".to_owned()),
                };
                if !text.is_empty() {
                    pieces.push(Piece::Text(std::mem::take(&mut text)));
                }
                let bad = matches!(piece, Piece::Bad(_));
                pieces.push(piece);
                if bad {
                    return pieces;
                }
            }
            _ => text.push(byte),
        }
    }
    if !text.is_empty() {
        pieces.push(Piece::Text(text));
    }
    pieces
}

/// The message of bash and dash for a number that does not fit.
const TOO_LARGE: &str = "Value too large for defined data type";

const RANGE: &str = "Numerical result out of range";

/// The value of a number argument as `strtoimax` (`signed`) or `strtoumax` reads it, which gives
/// the limit for a number out of range, with the message of dash when the argument is not a whole
/// number in range. `'c` and `"c` give the code of `c`.
fn number(arg: &[u8], signed: bool) -> (i64, Option<String>) {
    if let [b'\'' | b'"', rest @ ..] = arg {
        return (i64::from(rest.first().copied().unwrap_or(0)), None);
    }
    let text = arg.trim_ascii_start();
    let (negative, text) = match text {
        [b'-', rest @ ..] => (true, rest),
        [b'+', rest @ ..] => (false, rest),
        _ => (false, text),
    };
    let (radix, body) = match text {
        [b'0', b'x' | b'X', rest @ ..] if rest.first().is_some_and(u8::is_ascii_hexdigit) => {
            (16, rest)
        }
        [b'0', ..] => (8, text),
        _ => (10, text),
    };
    let used = body.iter().take_while(|b| char::from(**b).is_digit(radix)).count();
    let magnitude = body.iter().take(used).try_fold(0_u64, |acc, &b| {
        let digit = u64::from(char::from(b).to_digit(radix).unwrap_or(0));
        acc.checked_mul(u64::from(radix))?.checked_add(digit)
    });
    let limit = match (signed, negative) {
        (false, _) => u64::MAX,
        (true, false) => i64::MAX.unsigned_abs(),
        (true, true) => i64::MIN.unsigned_abs(),
    };
    let fits = magnitude.filter(|&magnitude| magnitude <= limit);
    let value = match fits {
        Some(size) if negative => size.wrapping_neg(),
        Some(size) => size,
        None if signed && negative => i64::MIN.cast_unsigned(),
        None => limit,
    };
    let shown = String::from_utf8_lossy(arg);
    let note = if arg.is_empty() {
        None
    } else if used == 0 {
        Some(format!("{shown}: expected numeric value"))
    } else if used < body.len() {
        Some(format!("{shown}: not completely converted"))
    } else {
        fits.is_none().then(|| format!("{shown}: {RANGE}"))
    };
    (value.cast_signed(), note)
}

/// The value of a float argument as C `strtod` reads it, with the message of bash when the
/// argument is not a number or is out of range. `'c` and `"c` give the code of `c`, a missing argument 0.
fn float(arg: Option<&[u8]>) -> (f64, Option<String>) {
    let Some(arg) = arg else { return (0.0, None) };
    if matches!(arg.first(), Some(b'\'' | b'"')) {
        return (arith::Number::Int(number(arg, true).0).float(), None);
    }
    let (value, used, range) = sys::parse_float(arg);
    let note =
        if used == 0 || used < arg.len() { Some("invalid number") } else { range.then_some(RANGE) };
    (value, note.map(|note| format!("{}: {note}", String::from_utf8_lossy(arg))))
}

/// Writes the integer conversions (`d i o u x X`) of `value` with the flags, width and precision to
/// `out`, which has the room for them. `value` is the number as dash reads it; the unsigned
/// conversions read its bits.
fn integer(
    out: &mut Vec<u8>,
    spec: &Spec,
    (width, left, precision): (usize, bool, Option<usize>),
    value: i64,
) {
    let flag = |f: u8| spec.flags.contains(&f);
    let signed = matches!(spec.conversion, b'd' | b'i');
    let negative = signed && value < 0;
    let magnitude = if signed { value.unsigned_abs() } else { value.cast_unsigned() };
    let mut digits = match spec.conversion {
        b'o' => format!("{magnitude:o}"),
        b'x' => format!("{magnitude:x}"),
        b'X' => format!("{magnitude:X}"),
        _ => magnitude.to_string(),
    };
    if precision == Some(0) && magnitude == 0 {
        digits.clear();
    }
    // The zeros in front of the digits are counted, not made, so that no buffer has the width.
    let mut zeros = precision.map_or(0, |min| min.saturating_sub(digits.len()));
    if flag(b'#') && spec.conversion == b'o' && zeros == 0 && !digits.starts_with('0') {
        zeros = 1;
    }
    let mut prefix = String::new();
    if negative {
        prefix.push('-');
    } else if signed && flag(b'+') {
        prefix.push('+');
    } else if signed && flag(b' ') {
        prefix.push(' ');
    }
    if flag(b'#') && magnitude != 0 && matches!(spec.conversion, b'x' | b'X') {
        prefix.push_str(if spec.conversion == b'x' { "0x" } else { "0X" });
    }
    if flag(b'0') && !left && precision.is_none() {
        zeros = width.saturating_sub(prefix.len() + digits.len()).max(zeros);
    }
    let fill = width.saturating_sub(prefix.len() + zeros + digits.len());
    if !left {
        out.resize(out.len() + fill, b' ');
    }
    out.extend_from_slice(prefix.as_bytes());
    out.resize(out.len() + zeros, b'0');
    out.extend_from_slice(digits.as_bytes());
    if left {
        out.resize(out.len() + fill, b' ');
    }
}

/// Writes `text` to `out`, which has the room for it, filled with spaces to `width`, on the right
/// when `left`.
fn pad(out: &mut Vec<u8>, text: &[u8], width: usize, left: bool) {
    let fill = width.saturating_sub(text.len());
    if !left {
        out.resize(out.len() + fill, b' ');
    }
    out.extend_from_slice(text);
    if left {
        out.resize(out.len() + fill, b' ');
    }
}

/// What a run of the format gives.
#[derive(Debug, Default, PartialEq, Eq)]
struct Rendered {
    out: Vec<u8>,

    /// The messages for standard error, in order.
    notes: Vec<String>,

    /// The status: 1 after a bad number, 2 after a format error.
    status: u8,
}

impl Rendered {
    /// Takes the message of a bad argument, which makes the status 1.
    fn note(&mut self, note: Option<String>) {
        if let Some(note) = note {
            self.notes.push(note);
            self.status = self.status.max(1);
        }
    }
}

/// Runs the pieces of a format for `args`, and again while arguments are left and the last run
/// used one.
fn render(pieces: &[Piece], args: &[Vec<u8>]) -> Rendered {
    let mut done = Rendered::default();
    let mut used = 0;
    loop {
        let start = used;
        for piece in pieces {
            match piece {
                Piece::Text(text) => done.out.extend_from_slice(text),
                Piece::Bad(message) => {
                    done.notes.push(message.clone());
                    done.status = 2;
                    return done;
                }
                Piece::Conversion(spec) => {
                    if convert(spec, args, &mut used, &mut done) {
                        return done;
                    }
                }
            }
        }
        if used >= args.len() || used == start {
            return done;
        }
    }
}

/// Runs one conversion. Gives true when `%b` met `\c`, which ends all output.
fn convert(spec: &Spec, args: &[Vec<u8>], used: &mut usize, done: &mut Rendered) -> bool {
    let mut next = || {
        let arg = args.get(*used).cloned().unwrap_or_default();
        *used += 1;
        arg
    };
    // A width or precision from an argument is a C `int`: another value is not used.
    let star = |arg: &[u8], run: &mut Rendered| {
        let (value, note) = number(arg, true);
        let int = i32::try_from(value).ok();
        let range = || Some(format!("{}: {RANGE}", String::from_utf8_lossy(arg)));
        run.note(if int.is_some() { note } else { range() });
        int
    };
    let mut width = 0;
    let mut left = spec.flags.contains(&b'-');
    match spec.width {
        Some(Count::Fixed(n)) => width = n,
        Some(Count::Star) => {
            let value = star(&next(), done).unwrap_or(0);
            left |= value.is_negative();
            width = usize::try_from(value.unsigned_abs()).unwrap_or(usize::MAX);
        }
        None => {}
    }
    let precision = match spec.precision {
        Some(Count::Fixed(n)) => Some(n),
        Some(Count::Star) => star(&next(), done).and_then(|value| usize::try_from(value).ok()),
        None => None,
    };
    // As in bash, a size that no `int` holds is an error; one that memory can not hold is too.
    // The room has the width and the precision, and some bytes for a sign and a prefix. The
    // conversions write to `done.out`, so that no other buffer has the size of the width.
    let size = width.max(precision.unwrap_or(0));
    if i32::try_from(size).is_err() || sys::may_fail(|| done.out.try_reserve(size + 32)).is_err() {
        done.note(Some(TOO_LARGE.to_owned()));
        return false;
    }
    if b"eEfFgG".contains(&spec.conversion) {
        let (value, note) = float(args.get(*used).map(Vec::as_slice));
        *used += 1;
        done.note(note);
        let limit = |n| i32::try_from(n).unwrap_or(i32::MAX);
        let width = if left { -limit(width) } else { limit(width) };
        let precision = precision.map_or(-1, limit);
        let Some(text) = sys::format_float(&spec.flags, width, precision, spec.conversion, value)
        else {
            done.note(Some(TOO_LARGE.to_owned()));
            return false;
        };
        done.out.extend(text);
        return false;
    }
    let arg = next();
    let mut stop = false;
    let mut text = match spec.conversion {
        b'c' => vec![arg.first().copied().unwrap_or(0)],
        b's' => arg,
        b'q' => quote_for_input(&arg),
        b'b' => {
            let mut text = Vec::new();
            stop = unescape(&arg, &mut text, Style::Dash);
            text
        }
        _ => {
            let (value, note) = number(&arg, matches!(spec.conversion, b'd' | b'i'));
            done.note(note);
            integer(&mut done.out, spec, (width, left, precision), value);
            return false;
        }
    };
    if let (b's' | b'b' | b'q', Some(n)) = (spec.conversion, precision) {
        text.truncate(n);
    }
    pad(&mut done.out, &text, width, left);
    stop
}

/// `printf [-v name] format [argument...]`: with `-v` the output goes to the variable or element
/// `name` (bash). `-v` is off in posix mode.
pub(super) fn printf(sh: &mut Shell, src: &str, offset: usize, operands: &[Vec<u8>]) -> Exec {
    let (mut target, mut rest) = (None, operands);
    // As in bash, `-v name` or `-vname` comes before `--`; each name is checked, the last one counts.
    while !sh.options.posix
        && let Some((word, tail)) = rest.split_first()
        && let Some(joined) = word.strip_prefix(b"-v")
    {
        let (name, tail) = match tail.split_first() {
            _ if !joined.is_empty() => (joined, tail),
            Some((name, tail)) => (name.as_slice(), tail),
            None => {
                report(src, offset, "printf: -v: option requires an argument");
                return Ok(2);
            }
        };
        let element = array::split_element(name).filter(|(_, subscript)| *subscript != "]");
        let variable = element.map_or(name, |(variable, _)| variable.as_bytes());
        if !is_name(variable) {
            let shown = String::from_utf8_lossy(name);
            report(src, offset, format_args!("printf: {shown}: not a valid identifier"));
            return Ok(2);
        }
        (target, rest) = (Some((name, variable, element)), tail);
    }
    let Some((_, words)) = options(src, offset, "printf", rest, b"") else {
        return Ok(2);
    };
    let Some((format, args)) = words.split_first() else {
        report(src, offset, "printf: usage: printf format [arg ...]");
        return Ok(2);
    };
    let mut done = render(&parse(format, sh.options.posix), args);
    let written = match target {
        None => write_out(src, offset, "printf", &done.out),
        Some((target, name, element)) => {
            let shown = String::from_utf8_lossy(target);
            let value = sh.vars.get(name).and_then(|var| var.value.as_ref());
            let assoc = matches!(value, Some(Value::Assoc(_)));
            let key = match element {
                // `@` and `*` are keys of an associative array only.
                Some((_, "@]" | "*]")) if !assoc => {
                    report(src, offset, format_args!("printf: {shown}: bad array subscript"));
                    return Ok(1);
                }
                Some((array, _)) => match array::data_key(sh, src, (offset, array), target)? {
                    None => return Ok(1),
                    key => key,
                },
                None => None,
            };
            // A variable holds no NUL: bash ends the value there.
            let end = done.out.iter().position(|&b| b == 0).unwrap_or(done.out.len());
            done.out.truncate(end);
            match sh.set_element(name, key, false, done.out) {
                Ok(()) => 0,
                Err(err) => {
                    report(src, offset, format_args!("printf: {shown}: {err}"));
                    1
                }
            }
        }
    };
    for note in &done.notes {
        report(src, offset, format_args!("printf: {note}"));
    }
    Ok(done.status.max(written))
}
