//! `read` (XCU 4 read).

use crate::field::{Field, Origin};
use crate::shell::{DEFAULT_IFS, Shell, is_name, report};
use crate::sys;

/// `read [-r] [-d delim] var...`: reads a line from standard input, up to `delim` (the first byte
/// of it, newline by default), and splits it into the variables. Gives 1 when the input ends
/// before the delimiter; the variables are set anyway.
pub(super) fn read(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    let (mut raw, mut delim, mut names) = (false, b'\n', args);
    while let Some((arg, tail)) = names.split_first() {
        let letters = match arg.as_slice() {
            b"--" => {
                names = tail;
                break;
            }
            [b'-', letters @ ..] if !letters.is_empty() => letters,
            _ => break,
        };
        names = tail;
        for (at, &letter) in letters.iter().enumerate() {
            match letter {
                b'r' => raw = true,
                b'd' => {
                    let given = letters.get(at + 1..).filter(|value| !value.is_empty());
                    let Some(value) = given.or_else(|| {
                        names.split_first().map(|(v, t)| {
                            names = t;
                            v.as_slice()
                        })
                    }) else {
                        report(src, offset, "read: No arg for -d option");
                        return 2;
                    };
                    delim = value.first().copied().unwrap_or(0);
                    break;
                }
                _ => {
                    report(
                        src,
                        offset,
                        format_args!("read: Illegal option -{}", char::from(letter)),
                    );
                    return 2;
                }
            }
        }
    }
    if names.is_empty() {
        report(src, offset, "read: arg count");
        return 2;
    }
    if let Some(bad) = names.iter().find(|name| !is_name(name)) {
        let bad = String::from_utf8_lossy(bad);
        report(src, offset, format_args!("read: {bad}: bad variable name"));
        return 2;
    }
    let (line, complete) = match read_line(!raw, delim) {
        Ok(read) => read,
        Err(err) => {
            report(src, offset, format_args!("read: {}", sys::error_text(&err)));
            return 1;
        }
    };
    let (bytes, origin) = line.parts();
    let ifs = sh.var(b"IFS").unwrap_or(DEFAULT_IFS).to_vec();
    for (name, value) in names.iter().zip(split(bytes, origin, &ifs, names.len())) {
        if sh.set_var(name, value).is_err() {
            let name = String::from_utf8_lossy(name);
            report(src, offset, format_args!("read: {name}: is read only"));
            return 2;
        }
    }
    u8::from(!complete)
}

/// Reads one line, a byte at a time, so that the bytes after it stay for the next command. With
/// `escapes` a backslash quotes the next byte, and backslash-newline is removed. Gives the line,
/// with the quoted bytes marked, and whether `delim` ended it.
fn read_line(escapes: bool, delim: u8) -> std::io::Result<(Field, bool)> {
    let mut line = Field::default();
    let mut byte = [0_u8; 1];
    let mut quote = false;
    loop {
        if sys::read_stdin(&mut byte)? == 0 {
            return Ok((line, false));
        }
        match (quote, byte) {
            (true, [b'\n']) => quote = false,
            (true, _) => {
                line.push(&byte, Origin::Quoted);
                quote = false;
            }
            (false, [b]) if b == delim => return Ok((line, true)),
            (false, [b'\\']) if escapes => quote = true,
            (false, _) => line.push(&byte, Origin::Expanded),
        }
    }
}

/// Splits a line into `count` values as the shell does for `read` (XCU 2.6.5): the last value
/// gets the rest of the line, with its inner separators and with no `IFS` white space at the end.
fn split(bytes: &[u8], origin: &[Origin], ifs: &[u8], count: usize) -> Vec<Vec<u8>> {
    let is_sep = |at: usize| {
        origin.get(at) != Some(&Origin::Quoted) && bytes.get(at).is_some_and(|b| ifs.contains(b))
    };
    let is_space = |at: usize| is_sep(at) && bytes.get(at).is_some_and(|b| b" \t\n".contains(b));
    let skip_space =
        |from: usize| (from..bytes.len()).find(|&i| !is_space(i)).unwrap_or(bytes.len());
    let mut values = Vec::with_capacity(count);
    let mut at = skip_space(0);
    for left in (0..count).rev() {
        let mut end = (at..bytes.len()).find(|&i| is_sep(i)).unwrap_or(bytes.len());
        // The separator after the field: white space, one other `IFS` byte, white space.
        let mut next = skip_space(end);
        if is_sep(next) {
            next = skip_space(next + 1);
        }
        // The last variable keeps the rest, unless the separator ended the line.
        if left == 0 && next < bytes.len() {
            end = (at..bytes.len()).rfind(|&i| !is_space(i)).map_or(at, |i| i + 1);
        }
        values.push(bytes.get(at..end).unwrap_or_default().to_vec());
        at = next;
    }
    values
}
