//! The run loop: reads and runs one complete command at a time (XCU 2.10).

use std::borrow::Cow;
use std::io::{self, Write};
use std::path::Path;

use psh_syntax::{ErrorKind, Span, TokenKind};

use crate::builtin::trap;
use crate::exec::run_list;
use crate::shell::{Exec, Flow, Shell, report_line};
use crate::sys;

/// Runs the script `src`. Gives the exit status of the shell. A syntax error stops the script
/// with status 2 after the commands before it have run (XCU 2.8.1).
pub(crate) fn run(sh: &mut Shell, src: &str) -> u8 {
    let result = run_loop(sh, &mut Cow::Borrowed(src), true, true);
    trap::exit(sh, result)
}

/// Runs the text of `-c`, like [`run`]. `set -v` does not show it: dash shows only text that it
/// reads from a file or from standard input.
pub(crate) fn run_command_string(sh: &mut Shell, src: &str) -> u8 {
    let result = run_loop(sh, &mut Cow::Borrowed(src), true, false);
    trap::exit(sh, result)
}

/// Runs the text of `eval` in the shell `sh`. Gives the status of the last command, or 0
/// when there is none. A syntax error is an error of the built-in (XCU 2.8.1).
pub(crate) fn run_text(sh: &mut Shell, text: String) -> Exec {
    run_loop(sh, &mut Cow::Owned(text), true, false)
}

/// Runs the text of the file of `.`, like [`run_text`], but `set -v` shows it.
pub(crate) fn run_sourced(sh: &mut Shell, text: String) -> Exec {
    run_loop(sh, &mut Cow::Owned(text), true, true)
}

/// Runs the script file `path` in the new shell `sh`. Gives 127 when the file is not found, 126 when it
/// can not be read, and 2 when it is not valid UTF-8.
pub(crate) fn run_file(sh: &mut Shell, path: &Path) -> u8 {
    let name = path.display();
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) => {
            let status = if err.kind() == io::ErrorKind::NotFound { 127 } else { 126 };
            report_line(0, format_args!("{name}: {}", sys::error_text(&err)));
            return status;
        }
    };
    let Ok(src) = String::from_utf8(bytes) else {
        report_line(0, format_args!("{name}: the script is not valid UTF-8"));
        return 2;
    };
    run(sh, &src)
}

/// Runs the script on standard input. Reads one line at a time and runs a command as soon as it is
/// complete, so that a command that reads standard input gets the rest of the script (XCU 3 `sh`,
/// INPUT FILES). Gives the exit status of the shell.
pub(crate) fn run_stdin(sh: &mut Shell) -> u8 {
    let result = run_loop(sh, &mut Cow::Owned(String::new()), false, true);
    trap::exit(sh, result)
}

/// The text of an alias value that replaced a word of the command that is read (0026).
struct Substituted {
    name: String,
    start: usize,
    end: usize,

    /// True when the value ends with a blank, so that the next word is checked too.
    blank: bool,
}

/// True when the lookup of `parse_next` takes the word `name` at `at` as an alias: it is an alias,
/// no substitution of the same name contains `at`, and the word is the command name, follows only
/// blanks after a substitution whose value ends with a blank, or starts a substituted value.
fn is_alias(
    sh: &Shell,
    src: &str,
    done: &[Substituted],
    name: &str,
    at: usize,
    command: bool,
) -> bool {
    sh.aliases.contains_key(name.as_bytes())
        && !done.iter().any(|d| d.name == name && (d.start..d.end).contains(&at))
        && (command
            || done.iter().any(|d| {
                // After a value that ends with a blank, or as the first word of a value that
                // replaced a word that was checked.
                let after = if d.blank { src.get(d.end..at) } else { None };
                let lead =
                    if (d.start..d.end).contains(&at) { src.get(d.start..at) } else { after };
                lead.is_some_and(|text| {
                    text.replace("\\\n", "").bytes().all(|b| b == b' ' || b == b'\t')
                })
            }))
}

/// Replaces the word at `span` with the value of its alias, and updates `done` (0026).
fn substitute(sh: &Shell, src: &mut String, done: &mut Vec<Substituted>, span: Span) {
    let name = src.get(span.start..span.end).unwrap_or("").replace("\\\n", "");
    let value =
        String::from_utf8_lossy(sh.aliases.get(name.as_bytes()).map_or(&[][..], Vec::as_slice))
            .into_owned();
    src.replace_range(span.start..span.end, &value);
    // Every earlier substitution is left of the span or holds it: the parser reads left to right.
    for d in done.iter_mut().filter(|d| d.end >= span.end) {
        d.end = d.end - (span.end - span.start) + value.len();
    }
    let end = span.start + value.len();
    let blank = value.ends_with([' ', '\t']);
    done.push(Substituted { name, start: span.start, end, blank });
}

/// Parses and runs the commands of `src` one at a time. `eof` is true when `src` is already the
/// whole script; otherwise an incomplete command makes the loop read one more line. With `show`,
/// `set -v` writes the lines before the command that ends in them runs.
fn run_loop(sh: &mut Shell, src: &mut Cow<'_, str>, mut eof: bool, show: bool) -> Exec {
    let mut offset = 0;
    let mut shown = 0;
    let mut status = 0;
    let mut done = Vec::new();
    loop {
        let next = psh_syntax::parse_next(src, offset, &|name, at, command| {
            is_alias(sh, src, &done, name, at, command)
        });
        if let Some(span) = next.alias {
            substitute(sh, src.to_mut(), &mut done, span);
            continue;
        }
        // The parser ends a word at a final `\<newline>`, but the next line may continue it.
        let continued =
            next.tokens.last().is_some_and(|token| token.kind == TokenKind::LineContinuation);
        match (next.errors.first(), next.command) {
            _ if continued && !eof => {}
            (Some(err), _) if err.kind == ErrorKind::Incomplete && !eof => {}
            (Some(err), _) => {
                report_line(err.line, format_args!("syntax error: {}", err.message));
                return Err(Flow::Error(2));
            }
            (None, Some(list)) => {
                if show {
                    show_lines(sh, src, &mut shown, next.end);
                }
                if !sh.options.noexec {
                    status = run_list(sh, src, &list)?;
                }
                offset = next.end;
                done.clear();
                continue;
            }
            (None, None) if eof => {
                if show {
                    show_lines(sh, src, &mut shown, src.len());
                }
                return Ok(status);
            }
            (None, None) => {}
        }
        match read_line(src.to_mut()) {
            Ok(0) => eof = true,
            Ok(_) => {}
            Err(message) => {
                report_line(src.matches('\n').count() + 1, message);
                return Err(Flow::Exit(2));
            }
        }
    }
}

/// With `set -v`, writes the text of `src` from `shown` to `end` to standard error. Moves `shown`
/// to `end` also when the option is off, so that `set -v` shows the lines after it.
fn show_lines(sh: &Shell, src: &str, shown: &mut usize, end: usize) {
    if sh.options.verbose
        && let Some(text) = src.get(*shown..end)
    {
        // A line that can not be written has nowhere else to go.
        drop(io::stderr().write_all(text.as_bytes()));
    }
    *shown = (*shown).max(end);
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
