//! Decoder for the text of `$'..'` words (XCU 2.2.4).

/// Decodes the escape sequences of `text`, the text between `$'` and `'`. An unknown escape keeps its
/// backslash. A NUL byte stays in the result; the exec path cuts the argument there, as dash does.
pub(crate) fn decode(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while let Some(&b) = bytes.get(i) {
        i += 1;
        if b != b'\\' {
            out.push(b);
            continue;
        }
        let Some(&e) = bytes.get(i) else {
            out.push(b'\\');
            break;
        };
        i += 1;
        match e {
            b'"' | b'\'' | b'\\' => out.push(e),
            b'a' => out.push(0x07),
            b'b' => out.push(0x08),
            b'e' => out.push(0x1b),
            b'f' => out.push(0x0c),
            b'n' => out.push(b'\n'),
            b'r' => out.push(b'\r'),
            b't' => out.push(b'\t'),
            b'v' => out.push(0x0b),
            b'c' => match bytes.get(i) {
                Some(b'\\') if bytes.get(i + 1) == Some(&b'\\') => {
                    out.push(0x1c);
                    i += 2;
                }
                Some(&x) => {
                    out.push(if x == b'?' { 0x7f } else { x & 0x1f });
                    i += 1;
                }
                None => out.extend_from_slice(b"\\c"),
            },
            b'x' => {
                let (value, used) = number(bytes.get(i..).unwrap_or_default(), 16, 2);
                i += used;
                out.extend(value.map(low_byte));
            }
            b'u' | b'U' => {
                let max = if e == b'u' { 4 } else { 8 };
                let (value, used) = number(bytes.get(i..).unwrap_or_default(), 16, max);
                // No digit, or not a Unicode scalar value: the escape stays as written.
                match value.and_then(char::from_u32) {
                    Some(c) => {
                        i += used;
                        out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
                    }
                    None => {
                        out.push(b'\\');
                        out.push(e);
                    }
                }
            }
            b'0'..=b'7' => {
                i -= 1;
                let (value, used) = number(bytes.get(i..).unwrap_or_default(), 8, 3);
                i += used;
                out.extend(value.map(low_byte));
            }
            _ => {
                out.push(b'\\');
                out.push(e);
            }
        }
    }
    out
}

/// The value modulo 256: `\x` and octal escapes wrap, as in dash.
fn low_byte(value: u32) -> u8 {
    u8::try_from(value & 0xff).unwrap_or_default()
}

/// Reads up to `max` digits of `radix` from `rest`. Gives the value (none when there is no digit)
/// and the digit count.
fn number(rest: &[u8], radix: u32, max: usize) -> (Option<u32>, usize) {
    let mut value: u32 = 0;
    let mut used = 0;
    for &d in rest.iter().take(max) {
        let Some(digit) = char::from(d).to_digit(radix) else {
            break;
        };
        value = value * radix + digit;
        used += 1;
    }
    ((used > 0).then_some(value), used)
}

#[cfg(test)]
mod tests;
