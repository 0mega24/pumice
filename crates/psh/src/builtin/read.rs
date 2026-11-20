//! `read` (XCU 4 read).

use super::options;
use crate::field::{Field, Origin};
use crate::shell::{DEFAULT_IFS, Shell, is_name, report};
use crate::sys;

/// `read [-r] var...`: reads a line from standard input and splits it into the variables. Gives 1
/// when the input ends before a newline; the variables are set anyway.
pub(super) fn read(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    let Some((letters, names)) = options(src, offset, "read", args, b"r") else {
        return 2;
    };
    if names.is_empty() {
        report(src, offset, "read: arg count");
        return 2;
    }
    if let Some(bad) = names.iter().find(|name| !is_name(name)) {
        let bad = String::from_utf8_lossy(bad);
        report(src, offset, format_args!("read: {bad}: bad variable name"));
        return 2;
    }
    let (line, complete) = match read_line(!letters.contains(&b'r')) {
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
/// with the quoted bytes marked, and whether a newline ended it.
fn read_line(escapes: bool) -> std::io::Result<(Field, bool)> {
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
            (false, [b'\n']) => return Ok((line, true)),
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
    let skip_space = |mut at: usize| {
        while at < bytes.len() && is_space(at) {
            at += 1;
        }
        at
    };
    let mut values = Vec::with_capacity(count);
    let mut at = skip_space(0);
    for left in (0..count).rev() {
        let mut end = at;
        while end < bytes.len() && !is_sep(end) {
            end += 1;
        }
        // The separator after the field: white space, one other `IFS` byte, white space.
        let mut next = skip_space(end);
        if next < bytes.len() && is_sep(next) {
            next = skip_space(next + 1);
        }
        // The last variable keeps the rest, unless the separator ended the line.
        if left == 0 && next < bytes.len() {
            end = bytes.len();
            while end > at && is_space(end - 1) {
                end -= 1;
            }
        }
        values.push(bytes.get(at..end).unwrap_or_default().to_vec());
        at = next;
    }
    values
}
