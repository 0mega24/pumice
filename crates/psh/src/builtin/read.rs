//! `read` (XCU 4 read), and `mapfile` of bash.

use std::os::fd::{AsFd, BorrowedFd};

use super::compgen::given;
use super::trap;
use crate::field::{Field, Origin};
use crate::shell::{DEFAULT_IFS, Exec, Flow, Key, Shell, Value, is_name, report};
use crate::sys;

/// `read [-r] [-d delim] [-a array] var...`: reads a line from standard input, up to `delim` (the
/// first byte of it, newline by default), and splits it into the variables, or with `-a` (not in
/// posix mode) into the elements of `array`. Gives 1 when the input ends before the
/// delimiter; the variables are set anyway.
pub(super) fn read(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> Exec {
    let (mut raw, mut delim, mut names) = (false, b'\n', args);
    let mut array: Option<&[u8]> = None;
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
                b'd' | b'a' if letter == b'd' || !sh.options.posix => {
                    let given = letters.get(at + 1..).filter(|value| !value.is_empty());
                    let Some(value) = given.or_else(|| {
                        names.split_first().map(|(v, t)| {
                            names = t;
                            v.as_slice()
                        })
                    }) else {
                        let option =
                            format_args!("read: No arg for -{} option", char::from(letter));
                        report(src, offset, option);
                        return Ok(2);
                    };
                    if letter == b'd' {
                        delim = value.first().copied().unwrap_or(0);
                    } else {
                        array = Some(value);
                    }
                    break;
                }
                _ => {
                    report(
                        src,
                        offset,
                        format_args!("read: Illegal option -{}", char::from(letter)),
                    );
                    return Ok(2);
                }
            }
        }
    }
    if names.is_empty() && array.is_none() {
        report(src, offset, "read: arg count");
        return Ok(2);
    }
    if let Some(bad) = names.iter().map(Vec::as_slice).chain(array).find(|name| !is_name(name)) {
        let bad = String::from_utf8_lossy(bad);
        report(src, offset, format_args!("read: {bad}: bad variable name"));
        return Ok(2);
    }
    let (line, complete) = match read_line(sh, !raw, delim)? {
        Ok(read) => read,
        Err(err) => {
            report(src, offset, format_args!("read: {}", sys::error_text(&err)));
            return Ok(1);
        }
    };
    let (bytes, origin) = line.parts();
    let ifs = sh.var(b"IFS").unwrap_or(DEFAULT_IFS).to_vec();
    if let Some(array) = array {
        if let Some(Value::Assoc(_)) = sh.vars.get(array).and_then(|var| var.value.as_ref()) {
            let name = String::from_utf8_lossy(array);
            report(src, offset, format_args!("read: {name}: not an indexed array"));
            return Ok(2);
        }
        let fields = split(bytes, origin, &ifs, usize::MAX);
        let stored = sh.make_array(array, false).and_then(|()| {
            (0..).zip(fields).try_for_each(|(at, value)| {
                sh.set_element(array, Some(Key::Index(at)), false, value)
            })
        });
        if let Err(err) = stored {
            let name = String::from_utf8_lossy(array);
            report(src, offset, format_args!("read: {name}: {err}"));
            return Ok(2);
        }
        return Ok(u8::from(!complete));
    }
    for (name, value) in names.iter().zip(split(bytes, origin, &ifs, names.len())) {
        if let Err(err) = sh.set_var(name, value) {
            let name = String::from_utf8_lossy(name);
            report(src, offset, format_args!("read: {name}: {err}"));
            return Ok(2);
        }
    }
    Ok(u8::from(!complete))
}

/// `mapfile [-t] [-n count] [-s count] [-d delim] [-u fd] [array]`, also `readarray` (bash): the
/// lines of standard input, or of `fd`, become the elements of `array` (`MAPFILE`), which is empty
/// first. A line ends with `delim` (newline), which `-t` removes. `-s` skips lines, and `-n` stops
/// after that many (0: no limit), with the rest of the input left for the next command.
// Not inlined: its buffer would be in the frame of each `eval`.
#[inline(never)]
pub(super) fn mapfile(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> Exec {
    let Some((found, names)) = given(src, offset, "mapfile", args, (b"tndsucCO", b"ndsucCO"))
    else {
        return Ok(2);
    };
    let fail = |message: std::fmt::Arguments<'_>| {
        report(src, offset, format_args!("mapfile: {message}"));
        Ok(1)
    };
    let (mut trim, mut delim, mut count, mut skip, mut fd) = (false, b'\n', 0, 0, None);
    for (_, letter, value) in found {
        let number = std::str::from_utf8(&value).ok().and_then(|text| text.parse::<usize>().ok());
        match (letter, number) {
            (b't', _) => trim = true,
            (b'd', _) => delim = value.first().copied().unwrap_or(0),
            (b'n', Some(number)) => count = number,
            (b's', Some(number)) => skip = number,
            (b'u', Some(number)) => fd = Some(i32::try_from(number).unwrap_or(i32::MAX)),
            (b'n' | b's' | b'u', None) => {
                let value = String::from_utf8_lossy(&value);
                return fail(format_args!("{value}: invalid number"));
            }
            _ => return fail(format_args!("-{}: not supported", char::from(letter))),
        }
    }
    let array = names.first().map_or(&b"MAPFILE"[..], Vec::as_slice);
    let shown = String::from_utf8_lossy(array);
    if !is_name(array) {
        return fail(format_args!("{shown}: bad variable name"));
    }
    if let Some(Value::Assoc(_)) = sh.vars.get(array).and_then(|var| var.value.as_ref()) {
        return fail(format_args!("{shown}: not an indexed array"));
    }
    if let Some(fd) = fd.filter(|&fd| crate::policy::holds(fd)) {
        return fail(format_args!("{fd}: bad fd number"));
    }
    // A copy of `fd` above the descriptors of the user: the check that it is open.
    let copy = fd.map(|fd| sys::dup_above(fd, 10));
    let copy = match copy.transpose() {
        Ok(copy) => copy,
        Err(err) => return fail(format_args!("bad fd: {}", sys::error_text(&err))),
    };
    if let Err(err) = sh.make_array(array, false) {
        return fail(format_args!("{shown}: {err}"));
    }
    let stdin = std::io::stdin();
    let source = copy.as_ref().map_or_else(|| stdin.as_fd(), AsFd::as_fd);
    // All of the input, or with a `count` the bytes to the end of the last line that is needed, so
    // that the rest stays for the next command.
    let (mut input, mut buf) = (Vec::new(), [0_u8; sys::LINE_BLOCK]);
    let (size, end, mut left) = match count {
        0 => (buf.len(), None, usize::MAX),
        count => (sys::line_block(source), Some(delim), count.saturating_add(skip)),
    };
    let mut ended = Ok(0);
    while left > 0 {
        let chunk = buf.get_mut(..size).unwrap_or_default();
        let read = match read_trapped(sh, source, chunk, end) {
            Ok(Ok(0)) => break,
            Ok(Ok(read)) => read,
            Ok(Err(err)) => return fail(format_args!("{}", sys::error_text(&err))),
            Err(flow) => {
                // The complete lines are stored before the trap ends the builtin.
                let lines = input.iter().rposition(|&b| b == delim).map_or(0, |at| at + 1);
                input.truncate(lines);
                ended = Err(flow);
                break;
            }
        };
        let chunk = chunk.get(..read).unwrap_or_default();
        input.extend_from_slice(chunk);
        left -= usize::from(count > 0 && chunk.ends_with(&[delim]));
    }
    for (at, line) in input.split_inclusive(|&b| b == delim).skip(skip).enumerate() {
        let line = line.strip_suffix(&[delim]).filter(|_| trim).unwrap_or(line);
        // A NUL ends a value, as in bash.
        let value = line.split(|&b| b == 0).next().unwrap_or_default().to_vec();
        if let Err(err) = sh.set_element(array, Some(Key::Index(at)), false, value) {
            return fail(format_args!("{shown}: {err}"));
        }
    }
    ended
}

/// Reads from `fd` as [`sys::read_until`]. A trap runs when its signal comes, and its `exit`
/// or `return` ends the read.
fn read_trapped(
    sh: &mut Shell,
    fd: BorrowedFd<'_>,
    buf: &mut [u8],
    delim: Option<u8>,
) -> Result<std::io::Result<usize>, Flow> {
    loop {
        // shortcut: a signal between this check and the system call waits for the next byte, as in
        // `wait`; use `ppoll` if a script needs it.
        trap::run_pending(sh)?;
        // In a hook the wait for input ends with the time of the hook.
        if sys::await_input(fd, None, None) == Some(false) {
            continue;
        }
        match sys::read_until(fd, buf, delim) {
            Err(err) if err.kind() == std::io::ErrorKind::Interrupted => {}
            result => return Ok(result),
        }
    }
}

/// Reads one line. The bytes after it stay for the next command. With
/// `escapes` a backslash quotes the next byte, and backslash-newline is removed. Gives the line,
/// with the quoted bytes marked, and whether `delim` ended it. Traps run as in [`read_trapped`].
// Not inlined, as `mapfile`.
#[inline(never)]
fn read_line(
    sh: &mut Shell,
    escapes: bool,
    delim: u8,
) -> Result<std::io::Result<(Field, bool)>, Flow> {
    let mut line = Field::default();
    let stdin = std::io::stdin();
    let mut buf = [0_u8; sys::LINE_BLOCK];
    let buf = buf.get_mut(..sys::line_block(stdin.as_fd())).unwrap_or_default();
    let mut quote = false;
    loop {
        let read = match read_trapped(sh, stdin.as_fd(), buf, Some(delim))? {
            Ok(0) => return Ok(Ok((line, false))),
            Ok(read) => read,
            Err(err) => return Ok(Err(err)),
        };
        for &byte in buf.iter().take(read) {
            match (quote, byte) {
                (true, b'\n') => quote = false,
                (true, _) => {
                    line.push(&[byte], Origin::Quoted);
                    quote = false;
                }
                // The last byte that was read.
                (false, _) if byte == delim => return Ok(Ok((line, true))),
                (false, b'\\') if escapes => quote = true,
                (false, _) => line.push(&[byte], Origin::Expanded),
            }
        }
    }
}

/// Splits a line into `count` values as the shell does for `read` (XCU 2.6.5): the last value
/// gets the rest of the line, with its inner separators and with no `IFS` white space at the end.
/// With `usize::MAX` as count it gives every field.
fn split(bytes: &[u8], origin: &[Origin], ifs: &[u8], count: usize) -> Vec<Vec<u8>> {
    let is_sep = |at: usize| {
        origin.get(at) != Some(&Origin::Quoted) && bytes.get(at).is_some_and(|b| ifs.contains(b))
    };
    let is_space = |at: usize| is_sep(at) && bytes.get(at).is_some_and(|b| b" \t\n".contains(b));
    let skip_space =
        |from: usize| (from..bytes.len()).find(|&i| !is_space(i)).unwrap_or(bytes.len());
    let mut values = Vec::with_capacity(count.min(16));
    let mut at = skip_space(0);
    for left in (0..count).rev() {
        // With no count (`read -a`) the fields end with the line.
        if count == usize::MAX && at >= bytes.len() {
            break;
        }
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
