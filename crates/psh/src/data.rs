//! The stages of a `|>` pipeline: values in memory, JSON in and out, and the table.

use std::collections::HashSet;
use std::io::{self, Write};
use std::os::fd::AsFd;

use psh_editor::{push_fit, size_of, text_width};
use psh_syntax::{Command, Join, Pipeline, SimpleCommand, SimpleItem};
use serde_json::Value;

use crate::exec::{command_word, end_line, open_line, push_words, run_children, trace};
use crate::shell::{Exec, Flow, Shell, child_status, report};
use crate::{policy, redir, subst, sys};

const COMMANDS: [&str; 2] = ["from", "to"];

/// What a stage gives to the next one.
enum Piped {
    /// The output of byte commands, or of `to`.
    Text(Vec<u8>),

    /// An array is a list of values, one for each line or row.
    Values(Value),
}

impl Piped {
    /// The bytes that a command reads: JSON lines for values.
    fn into_text(self) -> Vec<u8> {
        match self {
            Self::Text(text) => text,
            Self::Values(value) => lines(&value),
        }
    }
}

/// The command at `index`, when it is a data command: its name comes after `|>`.
fn data_command<'a>(src: &str, pipeline: &'a Pipeline, index: usize) -> Option<&'a SimpleCommand> {
    let join = pipeline.joins.get(index.checked_sub(1)?)?;
    let Command::Simple(simple) = pipeline.commands.get(index)? else { return None };
    let plain = !simple.items.iter().any(|item| matches!(item, SimpleItem::Assignment(_)));
    let name = command_word(simple)?.unquoted(src);
    (*join == Join::Data && plain && COMMANDS.contains(&name.as_str())).then_some(simple)
}

/// Runs a pipeline that has a `|>`, one part after the other: each data command in the shell, and
/// the commands between them as a byte pipeline. Gives the status as [`run_children`] does.
pub(crate) fn run<'a>(
    sh: &mut Shell,
    src: &str,
    pipeline: &'a Pipeline,
    source: &mut Option<&'a Command>,
) -> Exec {
    // No command replaces this process: a later part runs in it.
    sh.exec_last = false;
    let pipefail = sh.options.pipefail;
    let count = pipeline.commands.len();
    let (mut start, mut status, mut piped) = (0, 0, None);
    while start < count {
        let data = data_command(src, pipeline, start);
        let end = match data {
            Some(_) => start + 1,
            None => (start + 1..count)
                .find(|&next| data_command(src, pipeline, next).is_some())
                .unwrap_or(count),
        };
        let part = pipeline.commands.get(start..end).unwrap_or_default();
        let mut failed = part.last();
        let code = if let Some(simple) = data {
            let input = piped.take().unwrap_or(Piped::Text(Vec::new()));
            let (code, output) = command(sh, src, simple, input, end == count)?;
            piped = Some(output);
            code
        } else {
            let offset = part.first().map_or(0, |c| c.span().start);
            let input = piped.take().map(|piped| redir::here_file(&piped.into_text()));
            let input = input.transpose().map_err(|err| {
                report(src, offset, format_args!("pipe: {}", sys::error_text(&err)));
                Flow::Fatal(2)
            })?;
            if end == count {
                run_children(sh, src, part, input, &mut failed)?
            } else {
                // shortcut: these commands are no job, and all of their output is read first.
                // Stream them when a data command can work on part of its input.
                let (text, code) = subst::capture(sh, src, offset, |sh| {
                    sh.exec_last = true;
                    run_children(sh, src, part, input, &mut None)
                })?;
                if sys::is_pending(sys::SIGINT) {
                    return Ok(code);
                }
                piped = Some(Piped::Text(text));
                code
            }
        };
        if code != 0 || !pipefail {
            (status, *source) = (code, failed);
        }
        start = end;
    }
    Ok(status)
}

/// Runs the data command `simple` on `input`. With `last`, or with a redirection of its standard
/// output, it writes its result and gives no values on.
fn command(
    sh: &mut Shell,
    src: &str,
    simple: &SimpleCommand,
    input: Piped,
    last: bool,
) -> Result<(u8, Piped), Flow> {
    let offset = simple.span.start;
    redir::avoid(sh, &simple.items);
    let (mut argv, mut redirects) = (Vec::new(), Vec::new());
    for item in &simple.items {
        match item {
            SimpleItem::Word(word) => push_words(sh, src, word, &mut argv)?,
            SimpleItem::Redirect(redirect) => redirects.push(redirect),
            SimpleItem::Assignment(_) => {}
        }
    }
    open_line(sh, &argv);
    let redirects = redir::expand(sh, src, &redirects)?;
    trace(sh, src, &[], &argv);
    let mut output = Piped::Values(Value::Array(Vec::new()));
    let moved = std::mem::take(&mut sh.stdout_moved);
    let result = redir::with_saved(sh, src, &redirects, false, |sh| {
        let writes = last || sh.stdout_moved;
        let terminal = writes && sys::is_tty(1);
        let done = apply(&argv, input, terminal).and_then(|result| {
            if !writes {
                output = result;
                return Ok(());
            }
            let text = match result {
                Piped::Values(value) if terminal => {
                    table(&value, size_of(io::stdout().as_fd()).0).into_bytes()
                }
                other @ (Piped::Text(_) | Piped::Values(_)) => other.into_text(),
            };
            sys::write_stdout(&text).map_err(|err| {
                let name = String::from_utf8_lossy(&argv.join(&b' ')).into_owned();
                format!("{name}: {}", sys::error_text(&err))
            })
        });
        Ok(done.map_or_else(
            |message| {
                report(src, offset, message);
                1
            },
            |()| 0,
        ))
    });
    sh.stdout_moved = moved;
    end_line(src, offset, Some(child_status(result)));
    Ok((policy::settle(src, offset, result)?, output))
}

/// The result of the data command `argv` for `input`, or the message of its error.
fn apply(argv: &[Vec<u8>], input: Piped, terminal: bool) -> Result<Piped, String> {
    let words: Vec<_> = argv.iter().map(|word| String::from_utf8_lossy(word)).collect();
    let words: Vec<&str> = words.iter().map(AsRef::as_ref).collect();
    let done = match words.as_slice() {
        ["from", "json"] => serde_json::from_slice(&input.into_text())
            .map(Piped::Values)
            .map_err(|err| err.to_string()),
        ["from", "jsonl"] => from_lines(&input.into_text()).map(Piped::Values),
        ["to", format @ ("json" | "jsonl")] => match input {
            Piped::Text(_) => Err("the input is not data; read it with `from` first".to_owned()),
            Piped::Values(value) if *format == "jsonl" => Ok(Piped::Text(lines(&value))),
            Piped::Values(value) if terminal => {
                Ok(Piped::Text(format!("{value:#}\n").into_bytes()))
            }
            Piped::Values(value) => Ok(Piped::Text(format!("{value}\n").into_bytes())),
        },
        [_, _] => Err("unknown format; use json or jsonl".to_owned()),
        _ => {
            let name = words.first().copied().unwrap_or_default();
            return Err(format!("{name}: needs one format: json or jsonl"));
        }
    };
    done.map_err(|message| format!("{}: {message}", words.join(" ")))
}

/// One value for each line of `text` that is not blank.
fn from_lines(text: &[u8]) -> Result<Value, String> {
    let lines = text.split(|&b| b == b'\n').enumerate();
    let values = lines.filter(|(_, line)| !line.trim_ascii().is_empty()).map(|(index, line)| {
        serde_json::from_slice(line).map_err(|err| {
            // The line of the error is always 1: the line of the input replaces it.
            let message = err.to_string().replace(" at line 1 ", " at ");
            format!("line {}: {message}", index + 1)
        })
    });
    values.collect::<Result<_, _>>().map(Value::Array)
}

/// The rows of `value`: the elements of an array, else the value.
fn rows(value: &Value) -> &[Value] {
    value.as_array().map_or(std::slice::from_ref(value), Vec::as_slice)
}

/// `value` as JSON lines.
fn lines(value: &Value) -> Vec<u8> {
    let mut out = Vec::new();
    for row in rows(value) {
        // A write to a vector does not fail.
        drop(writeln!(out, "{row}"));
    }
    out
}

/// The table of `value`, cut to `width` columns: a column for each key in the order of its first
/// appearance, and the column `value` for what is not an object.
fn table(value: &Value, width: usize) -> String {
    let rows = rows(value);
    // `None` is the column of the values that are not objects.
    let mut columns = Vec::new();
    let mut seen = HashSet::new();
    for row in rows {
        let keys = row.as_object().into_iter().flat_map(|object| object.keys());
        let keys = keys.map(|key| Some(key.as_str())).chain((!row.is_object()).then_some(None));
        columns.extend(keys.filter(|&key| seen.insert(key)));
    }
    if rows.is_empty() {
        return String::new();
    }
    // Each column takes two or more: the others can not show, and their cells would fill the
    // memory when each row has keys of its own.
    columns.truncate(width / 2 + 1);
    let header = columns.iter().map(|key| shown(key.unwrap_or("value"))).collect();
    let body = rows.iter().map(|row| {
        let cell = |key: Option<&str>| match key {
            Some(key) => row.get(key),
            None => (!row.is_object()).then_some(row),
        };
        let text = |found: &Value| found.as_str().map_or_else(|| shown(&found.to_string()), shown);
        columns.iter().map(|&key| cell(key).map_or_else(String::new, text)).collect()
    });
    let cells: Vec<Vec<String>> = std::iter::once(header).chain(body).collect();
    let mut widths = vec![0; columns.len()];
    for row in &cells {
        for (widest, cell) in widths.iter_mut().zip(row) {
            *widest = text_width(cell).max(*widest).min(width);
        }
    }
    let mut out = String::new();
    let mut line = String::new();
    for row in &cells {
        line.clear();
        for (index, (cell, &widest)) in row.iter().zip(&widths).enumerate() {
            line.push_str(if index == 0 { "" } else { "  " });
            line.push_str(cell);
            line.extend(std::iter::repeat_n(' ', widest.saturating_sub(text_width(cell))));
        }
        let _columns = push_fit(&mut out, &line, width);
        out.truncate(out.trim_end_matches(' ').len());
        out.push('\n');
    }
    out
}

/// `text` with its control characters as escapes, so that data can not drive the terminal.
fn shown(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_control() {
            out.extend(c.escape_default());
        } else {
            out.push(c);
        }
    }
    out
}
