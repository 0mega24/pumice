//! The run loop: reads and runs one complete command at a time (XCU 2.10).

use std::path::Path;

use psh_syntax::ErrorKind;

use crate::exec::run_list;
use crate::shell::{Flow, Shell, report_line};
use crate::sys;

/// Runs the script `src`. Gives the exit status of the shell. A syntax error stops the script
/// with status 2 after the commands before it have run (XCU 2.8.1).
pub(crate) fn run(sh: &mut Shell, src: &str) -> u8 {
    let mut offset = 0;
    loop {
        let next = psh_syntax::parse_next(src, offset);
        if let Some(err) = next.errors.first() {
            report_line(err.line, format_args!("syntax error: {}", err.message));
            return 2;
        }
        let Some(list) = next.command else {
            return sh.status;
        };
        if let Err(Flow::Exit(status)) = run_list(sh, src, &list) {
            return status;
        }
        offset = next.end;
    }
}

/// Runs the script file `path` in a new shell. Gives 127 when the file is not found, 126 when it
/// can not be read, and 2 when it is not valid UTF-8.
pub(crate) fn run_file(path: &Path) -> u8 {
    let name = path.display();
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) => {
            let status = if err.kind() == std::io::ErrorKind::NotFound {
                127
            } else {
                126
            };
            report_line(0, format_args!("{name}: {}", sys::error_text(&err)));
            return status;
        }
    };
    let Ok(src) = String::from_utf8(bytes) else {
        report_line(0, format_args!("{name}: the script is not valid UTF-8"));
        return 2;
    };
    run(&mut Shell::default(), &src)
}

/// Runs the script on standard input. Reads one line at a time and runs a command as soon as it is
/// complete, so that a command that reads standard input gets the rest of the script (XCU 3 `sh`,
/// INPUT FILES). Gives the exit status of the shell.
pub(crate) fn run_stdin(sh: &mut Shell) -> u8 {
    let mut src = String::new();
    let mut offset = 0;
    let mut eof = false;
    loop {
        let next = psh_syntax::parse_next(&src, offset);
        match (next.errors.first(), next.command) {
            (Some(err), _) if err.kind == ErrorKind::Incomplete && !eof => {}
            (Some(err), _) => {
                report_line(err.line, format_args!("syntax error: {}", err.message));
                return 2;
            }
            (None, Some(list)) => {
                if let Err(Flow::Exit(status)) = run_list(sh, &src, &list) {
                    return status;
                }
                offset = next.end;
                continue;
            }
            (None, None) if eof => return sh.status,
            (None, None) => {}
        }
        match read_line(&mut src) {
            Ok(0) => eof = true,
            Ok(_) => {}
            Err(message) => {
                report_line(src.matches('\n').count() + 1, message);
                return 2;
            }
        }
    }
}

/// Appends the next line of standard input, with its newline, to `src`. Reads one byte at a time:
/// the bytes after the line belong to the commands that run next. Gives the number of bytes added.
fn read_line(src: &mut String) -> Result<usize, String> {
    let mut line = Vec::new();
    let mut byte = [0_u8; 1];
    loop {
        match sys::read_stdin(&mut byte) {
            Ok(0) => break,
            Ok(_) => {
                line.extend_from_slice(&byte);
                if byte == *b"\n" {
                    break;
                }
            }
            Err(err) => return Err(format!("standard input: {}", sys::error_text(&err))),
        }
    }
    let text = String::from_utf8(line)
        .map_err(|_| "standard input: the script is not valid UTF-8".to_owned())?;
    src.push_str(&text);
    Ok(text.len())
}
