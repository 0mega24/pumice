//! The stages of a `|>` pipeline: values in memory, text formats in and out, and the table.

mod sources;
#[cfg(test)]
mod tests;

pub(crate) use sources::is_source;

use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::io::{self, Read, Write};
use std::os::fd::AsFd;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use psh_editor::{RESET, Style, Theme, push_fit, size_of, text_width};
use psh_syntax::{Command, Join, Pipeline, SimpleItem, Word, WordPart};
use rusqlite::Error::InvalidColumnType;
use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
use rusqlite::limits::Limit;
use rusqlite::types::{Type, Value as SqlValue, ValueRef};
use rusqlite::{Connection, params_from_iter};
use serde_json::{Map, Number, Value};

use crate::exec::{command_word, push_words, run_children, run_command};
use crate::shell::{Exec, Flow, Shell, report};
use crate::{policy, redir, subst, sys};

/// True for the name of a data command, also one that `psh.data.command` made.
pub(crate) fn is_command(sh: &Shell, name: &[u8]) -> bool {
    is_builtin(name) || sh.data_commands.contains(name)
}

/// True for the name of a data command that psh has.
pub(crate) fn is_builtin(name: &[u8]) -> bool {
    matches!(
        name,
        b"from"
            | b"to"
            | b"where"
            | b"select"
            | b"sort-by"
            | b"find"
            | b"first"
            | b"last"
            | b"get"
            | b"length"
            | b"open"
            | b"sql"
            | b"table"
    )
}

/// The status of a data command that failed, and its message.
type Failure = (u8, String);

/// The data command that the shell runs.
#[derive(Debug)]
pub(crate) struct Stage {
    /// What the stage before gave; `None` when a redirection gives the standard input.
    input: Option<Piped>,

    /// The last stage writes its result to the standard output of the shell.
    last: bool,

    /// What goes to the next stage.
    output: Piped,

    /// The text of the last `find` and whether its case counts: a table marks it in its cells.
    mark: Option<(String, bool)>,
}

/// What a stage gives to the next one.
#[derive(Debug)]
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

    /// The values that a command works on.
    fn into_values(self) -> Result<Value, String> {
        match self {
            Self::Text(_) => Err("the input is not data; read it with `from` first".to_owned()),
            Self::Values(value) => Ok(value),
        }
    }
}

/// The commands of `pipeline`, with the name of each command after `|>` expanded in the shell, so
/// that a data command is found by what its name expands to.
fn named<'a>(
    sh: &mut Shell,
    src: &str,
    pipeline: &'a Pipeline,
) -> Result<Cow<'a, [Command]>, Flow> {
    let mut commands = Cow::Borrowed(pipeline.commands.as_slice());
    for (index, join) in (1..).zip(&pipeline.joins) {
        let Some(Command::Simple(simple)) = pipeline.commands.get(index) else { continue };
        let words = simple.items.iter().enumerate().find_map(|(at, item)| match item {
            SimpleItem::Word(word) => Some((at, word)),
            SimpleItem::Assignment(_) | SimpleItem::Redirect(_) => None,
        });
        let Some((at, word)) = words.filter(|_| *join == Join::Data) else { continue };
        redir::avoid(sh, &simple.items);
        let mut fields = Vec::new();
        push_words(sh, src, word, &mut fields)?;
        if fields == [word.unquoted(src).into_bytes()] {
            continue;
        }
        // A name that is not UTF-8 is no data command: its command expands it again.
        let Ok(fields) = fields.into_iter().map(String::from_utf8).collect::<Result<Vec<_>, _>>()
        else {
            continue;
        };
        // Quoted, so that the command does not expand them a second time.
        let quoted = fields.into_iter().map(|field| {
            let parts = vec![WordPart::SingleQuoted(word.span, field)];
            SimpleItem::Word(Word { span: word.span, parts })
        });
        let mut simple = simple.clone();
        drop(simple.items.splice(at..=at, quoted));
        if let Some(command) = commands.to_mut().get_mut(index) {
            *command = Command::Simple(simple);
        }
    }
    Ok(commands)
}

/// The command at `index`, when it is a data command: its name comes after `|>`, or it is `open` or
/// a row source before the first `|>`.
fn data_command<'a>(
    sh: &Shell,
    src: &str,
    commands: &'a [Command],
    joins: &[Join],
    index: usize,
) -> Option<&'a Command> {
    let command = commands.get(index)?;
    let Command::Simple(simple) = command else { return None };
    let name = command_word(simple)?.unquoted(src);
    let found = match index.checked_sub(1) {
        Some(before) => joins.get(before) == Some(&Join::Data) && is_command(sh, name.as_bytes()),
        None => {
            joins.first() == Some(&Join::Data) && (name == "open" || is_source(name.as_bytes()))
        }
    };
    found.then_some(command)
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
    let commands = match named(sh, src, pipeline) {
        Ok(commands) => commands,
        Err(flow) => return policy::settle(src, pipeline.span.start, Err(flow)),
    };
    let count = commands.len();
    let (mut start, mut status, mut piped, mut mark) = (0, 0, None, None);
    while start < count {
        let data = data_command(sh, src, &commands, &pipeline.joins, start);
        let end = match data {
            Some(_) => start + 1,
            None => (start + 1..count)
                .find(|&next| data_command(sh, src, &commands, &pipeline.joins, next).is_some())
                .unwrap_or(count),
        };
        let part = commands.get(start..end).unwrap_or_default();
        let mut failed = part.last();
        let code = if let Some(command) = data {
            let redirected = matches!(command, Command::Simple(simple)
                if simple.items.iter().any(|item| matches!(item,
                    SimpleItem::Redirect(redirect) if redir::target(redirect) == Ok(0))));
            let input = piped.take().filter(|_| !redirected);
            let output = Piped::Values(Value::Array(Vec::new()));
            sh.stage = Some(Stage { input, last: end == count, output, mark: mark.take() });
            // Only a redirection of the stage itself makes it write.
            let moved = std::mem::take(&mut sh.stdout_moved);
            let result = run_command(sh, src, command);
            sh.stdout_moved = moved;
            (piped, mark) = sh.stage.take().map_or((None, None), |s| (Some(s.output), s.mark));
            result?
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
                    // With more commands, this process waits for all of them: their statuses.
                    sh.exec_last = part.len() == 1;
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
            let at = failed.and_then(|failed| part.iter().position(|c| std::ptr::eq(c, failed)));
            let at = at.map_or(end - 1, |at| start + at);
            (status, *source) = (code, pipeline.commands.get(at));
        }
        start = end;
    }
    Ok(status)
}

/// What restricted mode refuses in the words `argv`: `open` or `ls` of a path that the profile does
/// not list, as for an input redirection, and `ps` and `env`, which read what no profile lists.
pub(crate) fn unlisted(sh: &Shell, argv: &[Vec<u8>]) -> Option<String> {
    let [name, operands @ ..] = argv else { return None };
    if !sh.options.restricted {
        return None;
    }
    let paths = match name.as_slice() {
        b"open" => operands,
        b"ls" => {
            &sources::ls_paths(operands).into_iter().map(<[u8]>::to_vec).collect::<Vec<_>>()[..]
        }
        b"ps" => return Some("a read of the process list".to_owned()),
        b"env" => return Some("a read of the environment".to_owned()),
        _ => return None,
    };
    let path = paths.iter().find(|path| !policy::listed(path, false))?;
    Some(format!("a read of {}", String::from_utf8_lossy(path)))
}

/// Runs the data command `argv` of the stage that the shell is in. It writes its result when no
/// stage follows or its standard output is redirected; else the result goes to the next stage.
pub(crate) fn command(sh: &mut Shell, src: &str, offset: usize, argv: &[Vec<u8>]) -> Exec {
    let Some(stage) = &mut sh.stage else { return Ok(2) };
    let writes = stage.last || sh.stdout_moved;
    let terminal = writes && sys::is_tty(1);
    let failed = |err: io::Error| {
        let name = String::from_utf8_lossy(&argv.join(&b' ')).into_owned();
        (1, format!("{name}: {}", sys::error_text(&err)))
    };
    let input = stage.input.take();
    let done = match argv {
        // A source starts the pipeline: it has no input, and no `|>` stage before it.
        [name, operands @ ..] if is_source(name) && input.is_none() => {
            sources::rows(sh, name, operands).map(Piped::Values)
        }
        // `open` reads its file, not the input.
        [name, operands @ ..] if name == b"open" => match operands {
            [path] => open(path).map(Piped::Values).map_err(|message| (1, message)),
            _ => Err(usage("open")),
        },
        [name, flag] if name == b"table" && flag == b"--themes" => Ok(Piped::Text(theme_names(sh))),
        [name, operands @ ..] if name == b"find" => {
            let input = input.map_or_else(read_stdin, Ok);
            input.map_err(failed).and_then(|input| find(sh, operands, input))
        }
        [name, operands @ ..] if name == b"table" => {
            let input = input.map_or_else(read_stdin, Ok);
            let table = |piped| table_command(sh, (src, offset), operands, piped, terminal);
            input.map_err(failed).and_then(table)
        }
        [name, operands @ ..] if sh.data_commands.contains(name) => {
            lua_stage(sh, name, operands, input)?
        }
        _ => {
            let input = input.map_or_else(read_stdin, Ok);
            input.map_err(failed).and_then(|input| apply(argv, input, terminal))
        }
    };
    let Some(out) = &mut sh.stage else { return Ok(2) };
    let done = done.map(|result| {
        if writes {
            return Some(result);
        }
        out.output = result;
        None
    });
    let done = done.and_then(|result| {
        let Some(result) = result else { return Ok(()) };
        let text = match result {
            Piped::Values(value) if terminal => {
                let drawn = draw(sh, (src, offset), &value, terminal_width(), sh.table, terminal);
                drawn.map_or_else(|| for_terminal(&lines(&value)), String::into_bytes)
            }
            other @ (Piped::Text(_) | Piped::Values(_)) => other.into_text(),
        };
        sys::write_stdout(&text).map_err(failed)
    });
    Ok(done.map_or_else(
        |(status, message)| {
            report(src, offset, message);
            status
        },
        |()| 0,
    ))
}

/// The bytes of the standard input, for a stage that a redirection feeds.
fn read_stdin() -> io::Result<Piped> {
    let mut text = Vec::new();
    io::stdin().read_to_end(&mut text).map(|_| Piped::Text(text))
}

/// `table --themes`: `default` and the defined names, one on each line.
fn theme_names(sh: &Shell) -> Vec<u8> {
    let names = sh.table_themes.iter().map(String::as_str);
    ["default"]
        .into_iter()
        .chain(names)
        .flat_map(|name| [name, "\n"])
        .collect::<String>()
        .into_bytes()
}

/// The columns of the terminal.
fn terminal_width() -> usize {
    size_of(io::stdout().as_fd()).0
}

/// `find`: the rows with a string or number cell that holds the text, which the table marks.
fn find(sh: &mut Shell, operands: &[Vec<u8>], input: Piped) -> Result<Piped, Failure> {
    let (exact, text) = match operands {
        [flag, text] if flag == b"-s" || flag == b"--case-sensitive" => (true, text),
        [text] => (false, text),
        _ => return Err(usage("find")),
    };
    let text = String::from_utf8_lossy(text).into_owned();
    if text.is_empty() {
        return Err(usage("find"));
    }
    let value = input.into_values().map_err(|message| (1, format!("find: {message}")))?;
    let holds = |cell: &Value| {
        matches!(cell, Value::String(_) | Value::Number(_))
            && !found_at(&cell_text(cell), &text, exact).is_empty()
    };
    let keeps = |row: &Value| row.as_object().map_or_else(|| holds(row), |o| o.values().any(holds));
    let kept = into_rows(value).into_iter().filter(keeps).collect();
    if let Some(stage) = &mut sh.stage {
        stage.mark = Some((text, exact));
    }
    Ok(Piped::Values(Value::Array(kept)))
}

/// Where `needle` starts in `text`: ASCII case does not count unless `exact`, so a byte offset
/// is the same in the lowered text.
fn found_at(text: &str, needle: &str, exact: bool) -> Vec<usize> {
    if exact {
        return text.match_indices(needle).map(|(at, _)| at).collect();
    }
    let lowered = text.to_ascii_lowercase();
    lowered.match_indices(&needle.to_ascii_lowercase()).map(|(at, _)| at).collect()
}

/// `text` in parts with their styles: a match of `mark` has its own, the rest has `style`.
fn parts<'a>(
    text: &'a str,
    mark: Option<&(String, bool)>,
    style: Option<Style>,
) -> Vec<(&'a str, Option<Style>)> {
    let Some((needle, exact)) = mark else { return vec![(text, style)] };
    let mut parts = Vec::new();
    let mut done = 0;
    for at in found_at(text, needle, *exact) {
        let end = at + needle.len();
        parts.extend([
            (text.get(done..at).unwrap_or_default(), style),
            (text.get(at..end).unwrap_or_default(), Some(Style::TableMatch)),
        ]);
        done = end;
    }
    parts.push((text.get(done..).unwrap_or_default(), style));
    parts
}

/// The result of `table`: `operands` change the options of `psh.table` for this call. The
/// text goes to a terminal in color, else it has none and no limit of width.
fn table_command(
    sh: &mut Shell,
    at: (&str, usize),
    operands: &[Vec<u8>],
    input: Piped,
    terminal: bool,
) -> Result<Piped, Failure> {
    let mut opts = sh.table;
    let mut width = None;
    let mut args = operands.iter().map(|arg| String::from_utf8_lossy(arg));
    while let Some(arg) = args.next() {
        match &*arg {
            "-b" => {
                let border = args.next().and_then(|name| Border::named(&name));
                opts.border = border.ok_or_else(|| usage("table"))?;
            }
            "-i" | "--index" => opts.index = true,
            "-I" | "--no-index" => opts.index = false,
            "-e" | "--expand" => opts.expand = true,
            "-w" => {
                let wide = args.next().and_then(|n| n.parse().ok());
                width = Some(wide.ok_or_else(|| usage("table"))?);
            }
            _ => return Err(usage("table")),
        }
    }
    let value = input.into_values().map_err(|message| (1, format!("table: {message}")))?;
    let width = width.unwrap_or_else(|| if terminal { terminal_width() } else { usize::MAX });
    let text = draw(sh, at, &value, width, opts, terminal);
    let text = text.ok_or_else(|| (1, format!("table: no room for a table in {width} columns")))?;
    Ok(Piped::Text(text.into_bytes()))
}

/// The table of `value` in `width` columns as `opts` say. A terminal gets the colors of the theme,
/// unless `NO_COLOR` is set or `TERM` is `dumb` (the rule of the editor), and the cells that
/// formatters change; the first problem of a formatter is reported once.
fn draw(
    sh: &mut Shell,
    at: (&str, usize),
    value: &Value,
    width: usize,
    opts: TableOptions,
    terminal: bool,
) -> Option<String> {
    let color = terminal
        && sh.var(b"NO_COLOR").is_none_or(<[u8]>::is_empty)
        && sh.var(b"TERM").is_some_and(|term| term != b"dumb");
    let formats = if terminal { formats(sh, at, value) } else { Formats::new() };
    let mark = sh.stage.as_ref().and_then(|stage| stage.mark.as_ref());
    table(value, width, color.then_some(&sh.theme), opts, &formats, mark)
}

/// The cells that `psh.table.format` changes, for each column and row.
fn formats(sh: &mut Shell, (src, offset): (&str, usize), value: &Value) -> Formats {
    let (cells, mut problem) = crate::lua::format_cells(sh, value, rows(value).len())
        .unwrap_or_else(|message| (Value::Null, Some(message)));
    let mut formats = Formats::new();
    for cell in cells.as_array().into_iter().flatten() {
        let Some([row, column, text, style @ ..]) = cell.as_array().map(Vec::as_slice) else {
            continue;
        };
        let (Some(row), Some(column), Some(text)) = (row.as_u64(), column.as_str(), text.as_str())
        else {
            continue;
        };
        let style = style.first().and_then(Value::as_str);
        let style = style.map(|name| Style::named(name).ok_or(name));
        if let Some(Err(name)) = style {
            problem.get_or_insert(format!("{column}: {name}: no such color"));
            continue;
        }
        let row = usize::try_from(row.saturating_sub(1)).unwrap_or_default();
        let found = (text.to_owned(), style.and_then(Result::ok));
        drop(formats.entry(column.to_owned()).or_default().insert(row, found));
    }
    if let Some(message) = problem {
        report(src, offset, format_args!("table: format of {message}"));
    }
    formats
}

/// The result of the Lua data command `name` for `input`. No input is an empty list. The
/// keys of each record are in the order of the columns of the input, then the others by name.
fn lua_stage(
    sh: &mut Shell,
    name: &[u8],
    operands: &[Vec<u8>],
    input: Option<Piped>,
) -> Result<Result<Piped, Failure>, Flow> {
    let label = String::from_utf8_lossy(name).into_owned();
    let input = match input.map(Piped::into_values).transpose() {
        Ok(values) => values.unwrap_or_else(|| Value::Array(Vec::new())),
        Err(message) => return Ok(Err((1, format!("{label}: {message}")))),
    };
    let first: Vec<String> =
        columns(rows(&input)).into_iter().flatten().map(str::to_owned).collect();
    // A pipeline that the function runs ends its own stage, not this one.
    let stage = sh.stage.take();
    let result = crate::lua::data(sh, name, &input, operands);
    sh.stage = stage;
    let result = result?;
    Ok(result
        .and_then(|value| match value {
            Value::Null => Ok(Value::Array(Vec::new())),
            Value::Array(records) => Ok(Value::Array(
                records.into_iter().map(|record| in_order(record, &first)).collect(),
            )),
            Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Object(_) => {
                Err("a list expected".to_owned())
            }
        })
        .map(Piped::Values)
        .map_err(|message| (1, format!("{label}: {message}"))))
}

/// The record `value` with the keys of `first` that it has, in that order, then the others by name.
fn in_order(value: Value, first: &[String]) -> Value {
    let Value::Object(mut object) = value else { return value };
    let mut ordered = Map::new();
    for key in first {
        if let Some(item) = object.remove(key) {
            drop(ordered.insert(key.clone(), item));
        }
    }
    let mut rest: Vec<_> = object.into_iter().collect();
    rest.sort_by(|a, b| a.0.cmp(&b.0));
    ordered.extend(rest);
    Value::Object(ordered)
}

/// The result of the data command `argv` for `input`.
fn apply(argv: &[Vec<u8>], input: Piped, terminal: bool) -> Result<Piped, Failure> {
    let words: Vec<_> = argv.iter().map(|word| String::from_utf8_lossy(word)).collect();
    let words: Vec<&str> = words.iter().map(AsRef::as_ref).collect();
    match words.split_first() {
        Some((&"from", ["ssv", operands @ ..])) => {
            let options = ssv_options(operands).ok_or_else(|| usage("from ssv"))?;
            let values = from_ssv(&input.into_text(), &options);
            values.map(Piped::Values).map_err(|message| (1, format!("from ssv: {message}")))
        }
        Some((&name, operands)) if !matches!(name, "from" | "to") => {
            query(name, operands, input).map(Piped::Values)
        }
        _ => convert(&words, input, terminal).map_err(|message| (1, message)),
    }
}

/// The result of `from` or `to` with its format in `words`.
fn convert(words: &[&str], input: Piped, terminal: bool) -> Result<Piped, String> {
    let done = match words {
        ["from", "json"] => from_json(&input.into_text()).map(Piped::Values),
        ["from", "jsonl"] => from_lines(&input.into_text()).map(Piped::Values),
        ["from", "csv"] => from_csv(&input.into_text()).map(Piped::Values),
        ["from", "tsv"] => from_tsv(&input.into_text()).map(Piped::Values),
        ["to", format @ ("json" | "jsonl" | "csv" | "tsv")] => {
            input.into_values().and_then(|value| {
                let text = match *format {
                    "jsonl" => lines(&value),
                    "csv" => to_csv(&value, terminal)?,
                    "tsv" => to_tsv(&value, terminal),
                    _ if terminal => format!("{value:#}\n").into_bytes(),
                    _ => format!("{value}\n").into_bytes(),
                };
                let json = matches!(*format, "json" | "jsonl");
                Ok(Piped::Text(if terminal && json { for_terminal(&text) } else { text }))
            })
        }
        ["to", "md"] => input.into_values().map(|value| {
            let md =
                TableOptions { border: Border::Markdown, index: false, ..TableOptions::default() };
            let text = table(&value, usize::MAX, None, md, &Formats::new(), None);
            Piped::Text(text.unwrap_or_default().into_bytes())
        }),
        [name, _] => Err(format!("unknown format; use {}", format_names(name))),
        _ => {
            let name = words.first().copied().unwrap_or_default();
            return Err(format!("{name}: needs one format: {}", format_names(name)));
        }
    };
    done.map_err(|message| format!("{}: {message}", words.join(" ")))
}

/// The result of the command `name`, which works on the values of `input`.
fn query(name: &str, operands: &[&str], input: Piped) -> Result<Value, Failure> {
    let values = || input.into_values().map_err(|message| (1, format!("{name}: {message}")));
    let failed = |message| (1, format!("{name}: {message}"));
    match (name, operands) {
        ("where", &[column, operator, value]) => {
            let holds: fn(Ordering) -> bool = match operator {
                "==" => Ordering::is_eq,
                "!=" => Ordering::is_ne,
                "<" => Ordering::is_lt,
                ">" => Ordering::is_gt,
                "<=" => Ordering::is_le,
                ">=" => Ordering::is_ge,
                _ => return Err(usage(name)),
            };
            filter(into_rows(values()?), column, operator == "!=", holds, value).map_err(failed)
        }
        ("select", [_, ..]) => {
            let rows = (1..).zip(into_rows(values()?)).map(|(number, row)| {
                let object = object(&row, number)?;
                let pick =
                    |&key: &&str| (key.to_owned(), object.get(key).cloned().unwrap_or(Value::Null));
                Ok(Value::Object(operands.iter().map(pick).collect()))
            });
            rows.collect::<Result<_, _>>().map(Value::Array).map_err(failed)
        }
        ("sort-by", &[column] | &[column, "-r"]) => {
            let mut rows = into_rows(values()?);
            sort(&mut rows, column, operands.len() == 2);
            Ok(Value::Array(rows))
        }
        ("first" | "last", &[] | &[_]) => {
            let count = operands.first().map_or(Ok(1), |count| count.parse::<usize>());
            let count = count.map_err(|_| usage(name))?;
            let mut rows = into_rows(values()?);
            if name == "first" {
                rows.truncate(count);
            } else {
                drop(rows.drain(..rows.len().saturating_sub(count)));
            }
            Ok(Value::Array(rows))
        }
        ("get", &[column]) => {
            let value = values()?;
            let cells = (1..).zip(rows(&value)).map(|(number, row)| {
                Ok(object(row, number)?.get(column).cloned().unwrap_or(Value::Null))
            });
            let mut cells = cells.collect::<Result<Vec<_>, _>>().map_err(failed)?;
            // A list gives a list, and another value its one cell.
            let list = value.is_array();
            Ok(if list { Value::Array(cells) } else { cells.pop().unwrap_or_default() })
        }
        ("length", []) => Ok(Value::from(rows(&values()?).len())),
        ("sql", &[statement]) => {
            let value = values()?;
            let rows = rows(&value);
            distinct(&columns(rows)).map_err(failed)?;
            sql(statement, rows).map_err(|err| failed(err.to_string()))
        }
        _ => Err(usage(name)),
    }
}

/// An error for two columns whose names SQLite takes as one: they differ only in ASCII case. The
/// column `value` of the cells that are not objects and a key `value` are the same name.
fn distinct(columns: &[Option<&str>]) -> Result<(), String> {
    let mut seen = HashMap::new();
    for name in columns.iter().map(|key| key.unwrap_or("value")) {
        if let Some(first) = seen.insert(name.to_ascii_lowercase(), name) {
            return Err(format!("columns \"{first}\" and \"{name}\" differ only in case"));
        }
    }
    Ok(())
}

/// The result of the read-only `statement` on the table `it` that holds `rows`.
fn sql(statement: &str, rows: &[Value]) -> rusqlite::Result<Value> {
    let mut db = Connection::open_in_memory()?;
    // `ATTACH` counts as read-only, but it opens a file.
    db.set_limit(Limit::SQLITE_LIMIT_ATTACHED, 0)?;
    // A big sort must not write a temp file.
    db.pragma_update(None, "temp_store", "MEMORY")?;
    let columns = columns(rows);
    if !columns.is_empty() {
        let names: Vec<_> =
            columns.iter().map(|key| key.unwrap_or("value").replace('"', "\"\"")).collect();
        let list = format!("\"{}\"", names.join("\",\""));
        let marks = vec!["?"; names.len()].join(",");
        let tx = db.transaction()?;
        tx.execute(&format!("create table it ({list})"), [])?;
        let mut insert = tx.prepare(&format!("insert into it values ({marks})"))?;
        for row in rows {
            insert
                .execute(params_from_iter(columns.iter().map(|&key| sql_cell(cell(row, key)))))?;
        }
        drop(insert);
        tx.commit()?;
    }
    // A pragma runs while SQLite prepares it, and some change the state of the process.
    db.authorizer(Some(|ctx: AuthContext<'_>| {
        let allowed = matches!(
            ctx.action,
            AuthAction::Select
                | AuthAction::Read { .. }
                | AuthAction::Function { .. }
                | AuthAction::Recursive
        );
        if allowed { Authorization::Allow } else { Authorization::Deny }
    }))?;
    let mut query = db.prepare(statement)?;
    if !query.readonly() {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let names: Vec<String> = query.column_names().map(str::to_owned).collect();
    let mut result = Vec::new();
    let mut found = query.query([])?;
    while let Some(row) = found.next()? {
        let mut record = Map::new();
        for (index, name) in names.iter().enumerate() {
            let value = match row.get_ref(index)? {
                ValueRef::Null => Value::Null,
                ValueRef::Integer(number) => number.into(),
                ValueRef::Real(number) => {
                    Number::from_f64(number).map_or(Value::Null, Value::Number)
                }
                ValueRef::Text(text) => Value::String(String::from_utf8_lossy(text).into_owned()),
                ValueRef::Blob(_) => {
                    return Err(InvalidColumnType(index, name.clone(), Type::Blob));
                }
            };
            record.insert(name.clone(), value);
        }
        result.push(Value::Object(record));
    }
    Ok(Value::Array(result))
}

/// The SQLite value of a cell: a list or a record becomes its JSON text.
fn sql_cell(cell: Option<&Value>) -> SqlValue {
    match cell {
        None | Some(Value::Null) => SqlValue::Null,
        Some(Value::Bool(flag)) => SqlValue::Integer(i64::from(*flag)),
        // A number that is not an i64 is a REAL, as SQLite reads such a literal.
        Some(Value::Number(number)) => number.as_i64().map_or_else(
            || number.as_f64().map_or(SqlValue::Null, SqlValue::Real),
            SqlValue::Integer,
        ),
        Some(Value::String(text)) => SqlValue::Text(text.clone()),
        Some(other) => SqlValue::Text(other.to_string()),
    }
}

/// The failure of the command `name` for operands that it does not take.
fn usage(name: &str) -> Failure {
    let operands = match name {
        "where" => " column ==|!=|<|>|<=|>= value",
        "select" => " column...",
        "sort-by" => " column [-r]",
        "first" | "last" => " [count]",
        "get" => " column",
        "sql" => " statement",
        "open" => " file",
        "ls" => " [-a] [path...]",
        "from ssv" => " [-m count] [-a] [-n]",
        "table" => " [-b border] [-i|-I] [-w width] [-e] | --themes",
        _ => "",
    };
    (2, format!("{name}: usage: {name}{operands}"))
}

/// The values of the file `path`, which its extension says how to read.
fn open(path: &[u8]) -> Result<Value, String> {
    let path = Path::new(OsStr::from_bytes(path));
    let shown = path.display();
    let read = match path.extension().and_then(OsStr::to_str) {
        Some("json") => from_json,
        Some("jsonl" | "ndjson") => from_lines,
        Some("csv") => from_csv,
        Some("tsv") => from_tsv,
        _ => {
            let known = ".json, .jsonl, .ndjson, .csv or .tsv";
            return Err(format!("open: {shown}: unknown extension; use {known}"));
        }
    };
    let text = std::fs::read(path).map_err(|err| sys::error_text(&err));
    text.and_then(|text| read(&text)).map_err(|message| format!("open: {shown}: {message}"))
}

/// The object of the row `number`, counted from 1.
fn object(row: &Value, number: usize) -> Result<&Map<String, Value>, String> {
    row.as_object().ok_or_else(|| format!("row {number} is not an object"))
}

/// The rows for which the cell of `column` compares to `value` as `holds` says. A row with no
/// cell, or with `null`, gives `missing`.
fn filter(
    rows: Vec<Value>,
    column: &str,
    missing: bool,
    holds: fn(Ordering) -> bool,
    value: &str,
) -> Result<Value, String> {
    let number = Some(field(value)).filter(Value::is_number);
    let mut kept = Vec::new();
    for (index, row) in (1..).zip(rows) {
        let keep = match object(&row, index)?.get(column) {
            None | Some(Value::Null) => missing,
            Some(cell) => holds(match &number {
                Some(number) if cell.is_number() => compare(cell, number),
                _ => cell_text(cell).as_ref().cmp(value),
            }),
        };
        if keep {
            kept.push(row);
        }
    }
    Ok(Value::Array(kept))
}

/// Sorts `rows` by the cells of `column`, in `reverse` order or not. Rows with no cell or with
/// `null` come last.
fn sort(rows: &mut [Value], column: &str, reverse: bool) {
    rows.sort_by(|left, right| {
        let cells = [left, right].map(|row| row.get(column).filter(|cell| !cell.is_null()));
        match cells.into() {
            (Some(a), Some(b)) if reverse => compare(b, a),
            (Some(a), Some(b)) => compare(a, b),
            (a, b) => b.is_some().cmp(&a.is_some()),
        }
    });
}

/// The order of two cells: numbers by value and before all others, which go by the bytes of
/// their text.
fn compare(a: &Value, b: &Value) -> Ordering {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => {
            let float = |n: &Number| n.as_f64().unwrap_or_default();
            #[expect(
                clippy::as_conversions,
                clippy::cast_possible_truncation,
                reason = "floats that tie are equal, and one that ties an integer is whole"
            )]
            let integer = |n: &Number| n.as_i128().unwrap_or_else(|| float(n) as i128);
            // Rounding to a float keeps the order, so the integers decide a tie only.
            let rough = float(a).partial_cmp(&float(b)).unwrap_or(Ordering::Equal);
            rough.then_with(|| integer(a).cmp(&integer(b)))
        }
        (Value::Number(_), _) => Ordering::Less,
        (_, Value::Number(_)) => Ordering::Greater,
        _ => cell_text(a).cmp(&cell_text(b)),
    }
}

/// A string as it is, another value as its JSON text.
fn cell_text(value: &Value) -> Cow<'_, str> {
    value.as_str().map_or_else(|| Cow::Owned(value.to_string()), Cow::Borrowed)
}

/// The formats of the data command `name`.
fn format_names(name: &str) -> &'static str {
    if name == "from" { "json, jsonl, csv, ssv or tsv" } else { "json, jsonl, csv, tsv or md" }
}

/// One object for each record of `text` after the first, which names the keys.
fn from_csv(text: &[u8]) -> Result<Value, String> {
    let mut reader = csv::ReaderBuilder::new();
    reader.has_headers(false).flexible(true);
    // A last record of its own: a quote that never closes takes it into its field.
    let mut reader = reader.from_reader(text.chain(&b"\n\x01"[..]));
    let mut records = reader.byte_records().peekable();
    let (mut names, mut values) = (None, Vec::new());
    while let Some(record) = records.next().transpose().map_err(|err| err.to_string())? {
        // The position of a record is before the line ends that the reader skips to find it.
        let line = || {
            let from = record.position().and_then(|at| usize::try_from(at.byte()).ok());
            let from = from.unwrap_or_default();
            let skipped = text.iter().skip(from).take_while(|&&b| matches!(b, b'\r' | b'\n'));
            1 + text.iter().take(from + skipped.count()).filter(|&&b| b == b'\n').count()
        };
        if records.peek().is_none() {
            if record.iter().eq([b"\x01"]) {
                break;
            }
            return Err(format!("line {}: unclosed quote", line()));
        }
        let fields: Result<Vec<_>, _> = record.iter().map(str::from_utf8).collect();
        let fields = fields.map_err(|_| not_utf8(line()))?;
        add_record(&mut names, &mut values, &fields, line)?;
    }
    Ok(Value::Array(values))
}

/// One object for each line of `text` after the first, which names the keys. A tab ends a field,
/// no field is quoted, and the escapes are those of [`to_tsv`].
fn from_tsv(text: &[u8]) -> Result<Value, String> {
    // A byte order mark, which some programs write first.
    let text = text.strip_prefix(b"\xef\xbb\xbf").unwrap_or(text);
    let (mut names, mut values) = (None, Vec::new());
    for (number, line) in (1..).zip(text.split_inclusive(|&b| b == b'\n')) {
        let end = line.strip_suffix(b"\r\n").or_else(|| line.strip_suffix(b"\n"));
        let line = str::from_utf8(end.unwrap_or(line)).map_err(|_| not_utf8(number))?;
        let fields: Vec<_> = line.split('\t').map(unescaped).collect();
        add_record(&mut names, &mut values, &fields, || number)?;
    }
    Ok(Value::Array(values))
}

/// `field` with the escapes of [`to_tsv`] undone. Another backslash stays.
fn unescaped(field: &str) -> String {
    // Between the pairs, no backslash follows another one.
    let parts = field.split(r"\\");
    let parts = parts.map(|p| p.replace(r"\t", "\t").replace(r"\n", "\n").replace(r"\r", "\r"));
    parts.collect::<Vec<_>>().join("\\")
}

/// Adds a record of a text table: the first one gives the `names`, each other one is an object
/// with `null` for each name that has no field.
fn add_record(
    names: &mut Option<Vec<String>>,
    values: &mut Vec<Value>,
    fields: &[impl AsRef<str>],
    line: impl FnOnce() -> usize,
) -> Result<(), String> {
    let Some(known) = names else {
        *names = Some(header(fields));
        return Ok(());
    };
    if fields.len() > known.len() {
        let (line, found, known) = (line(), fields.len(), known.len());
        return Err(format!("line {line}: {found} fields, but the header has {known}"));
    }
    let fields = fields.iter().map(|text| field(text.as_ref()));
    let fields = fields.chain(std::iter::repeat(Value::Null));
    values.push(Value::Object(known.iter().cloned().zip(fields).collect()));
    Ok(())
}

fn not_utf8(line: usize) -> String {
    format!("line {line}: invalid UTF-8")
}

/// What can part two columns of `from ssv`.
const BLANKS: [char; 2] = [' ', '\t'];

/// The options of `from ssv`.
struct Ssv {
    least: usize,
    aligned: bool,
    headerless: bool,
}

/// The options in `operands`; `None` when one is not known or has no good value.
fn ssv_options(operands: &[&str]) -> Option<Ssv> {
    let mut options = Ssv { least: 2, aligned: false, headerless: false };
    let mut operands = operands.iter();
    while let Some(&operand) = operands.next() {
        match operand {
            "-m" | "--minimum-spaces" => {
                options.least = operands.next()?.parse().ok().filter(|&least| least > 0)?;
            }
            "-a" | "--aligned-columns" => options.aligned = true,
            "-n" | "--noheaders" => options.headerless = true,
            _ => return None,
        }
    }
    Some(options)
}

/// One object for each line of `text` that is not blank, after the first, which names the keys; with
/// no header, for the first one too.
fn from_ssv(text: &[u8], options: &Ssv) -> Result<Value, String> {
    // The lines that are not blank, with their numbers.
    let mut lines = Vec::new();
    for (number, line) in (1..).zip(text.split(|&b| b == b'\n')) {
        let line = str::from_utf8(line).map_err(|_| not_utf8(number))?;
        let line = line.strip_suffix('\r').unwrap_or(line);
        if !line.trim_ascii().is_empty() {
            lines.push((number, line));
        }
    }
    let starts = lines.first().filter(|_| options.aligned).map(|&(_, header)| {
        // With no header, the first line is data too.
        let data = lines.get(usize::from(!options.headerless)..).unwrap_or_default();
        aligned_starts(header, data)
    });
    let (mut names, mut values) = (None::<Vec<String>>, Vec::new());
    if options.headerless
        && let Some(&(_, first)) = lines.first()
    {
        let words = || split_columns(first, options.least, usize::MAX).len();
        let count = starts.as_ref().map_or_else(words, Vec::len);
        names = Some((0..count).map(|column| format!("column{column}")).collect());
    }
    for &(number, line) in &lines {
        // The header has no limit: it gives the one of the other lines.
        let most = names.as_ref().map_or(usize::MAX, Vec::len);
        let fields = match &starts {
            Some(starts) => cut_columns(line, starts),
            None => split_columns(line, options.least, most),
        };
        add_record(&mut names, &mut values, &fields, || number)?;
    }
    Ok(Value::Array(values))
}

/// Where each aligned column of `header` and its `data` lines starts, in characters; the first one
/// at the start of the line. A later word of the header starts a column at the nearest position at
/// or left of it, over the blanks before it, where no data line has a character just before: a value
/// can be wider than its name. After one blank, the column also needs a character of a data line,
/// or else the word is one more of the name before it, as in `Mounted on`; after two or more it is a
/// name of its own, also when no line has a value for it.
fn aligned_starts(header: &str, data: &[(usize, &str)]) -> Vec<usize> {
    // Whether a data line has a character at each position.
    let mut filled = Vec::new();
    for (_, line) in data {
        filled.resize(filled.len().max(line.chars().count()), false);
        for (slot, c) in filled.iter_mut().zip(line.chars()) {
            *slot |= !BLANKS.contains(&c);
        }
    }
    // Where each word of the header starts, and the number of blanks before it.
    let (mut words, mut gap) = (Vec::new(), 0);
    for (at, c) in header.chars().enumerate() {
        if BLANKS.contains(&c) {
            gap += 1;
        } else {
            if gap > 0 || at == 0 {
                words.push((at, gap));
            }
            gap = 0;
        }
    }
    // From the right: a column ends where the next one starts.
    let mut next = usize::MAX;
    let later = words.iter().skip(1).rev().filter_map(|&(word, blanks)| {
        let before = (word - blanks..word).rev().find(|&at| filled.get(at) != Some(&true))?;
        let start = before + 1;
        // A column can start after the end of each data line.
        let column = filled.get(start..next.min(filled.len())).unwrap_or_default();
        if blanks < 2 && !column.contains(&true) {
            return None;
        }
        next = start;
        Some(start)
    });
    let mut starts: Vec<_> = later.chain([0]).collect();
    starts.reverse();
    starts
}

/// The columns of `line`, at most `most` of them: a run of `least` blanks or more, or one with a
/// tab, ends a column, and the last one keeps the rest.
fn split_columns(line: &str, least: usize, most: usize) -> Vec<&str> {
    let mut rest = line.trim_ascii();
    // `seen`: the start of `rest` that has no end of a column.
    let (mut fields, mut seen) = (Vec::new(), 0);
    while fields.len() + 1 < most {
        let Some(at) = rest.get(seen..).and_then(|text| text.find(BLANKS)) else { break };
        let (field, after) = rest.split_at(seen + at);
        let tail = after.trim_start_matches(BLANKS);
        let run = after.len() - tail.len();
        if run >= least || after.get(..run).is_some_and(|run| run.contains('\t')) {
            fields.push(field);
            (rest, seen) = (tail, 0);
        } else {
            seen = rest.len() - tail.len();
        }
    }
    fields.push(rest);
    fields
}

/// The cells of `line` cut at the characters `starts`, which go up; none for a column that starts
/// after the end of the line.
fn cut_columns<'a>(line: &'a str, starts: &[usize]) -> Vec<&'a str> {
    let mut chars = line.char_indices();
    let mut next = 0;
    let offsets = starts.iter().map_while(|&start| {
        let (offset, _) = chars.nth(start - next)?;
        next = start + 1;
        Some(offset)
    });
    let offsets: Vec<_> = offsets.collect();
    let ends = offsets.iter().copied().skip(1).chain([line.len()]);
    let cells = offsets.iter().zip(ends);
    cells.map(|(&from, to)| line.get(from..to).unwrap_or_default().trim_ascii()).collect()
}

/// The keys that the header `fields` give: no key is empty, and no two are the same.
fn header(fields: &[impl AsRef<str>]) -> Vec<String> {
    let mut seen = HashSet::new();
    let names = (1..).zip(fields).map(|(column, field)| {
        let field = field.as_ref();
        let mut name = if field.is_empty() { format!("column{column}") } else { field.to_owned() };
        while !seen.insert(name.clone()) {
            name = format!("{name}_{column}");
        }
        name
    });
    names.collect()
}

/// The value of a field of a text table: a number when all of it is one in decimal form. An
/// integer stays text when a number would lose its leading zero or some of its digits.
fn field(text: &str) -> Value {
    let digits = text.strip_prefix('-').unwrap_or(text);
    let number = if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
        let plain = digits == "0" || !digits.starts_with('0');
        text.parse::<i64>().ok().filter(|_| plain).map(Number::from)
    } else {
        // The bytes leave out `inf` and `NaN`, which Rust reads as floats.
        let decimal = !text.starts_with('+')
            && text.bytes().all(|b| b.is_ascii_digit() || b"+-.eE".contains(&b));
        decimal.then(|| text.parse().ok().and_then(Number::from_f64)).flatten()
    };
    number.map_or_else(|| Value::String(text.to_owned()), Value::Number)
}

/// `value` as CSV, with a header.
fn to_csv(value: &Value, terminal: bool) -> Result<Vec<u8>, String> {
    let mut writer = csv::Writer::from_writer(Vec::new());
    for record in records(value) {
        let fields: Vec<_> = record.iter().map(|text| safe(text, terminal)).collect();
        writer
            .write_record(fields.iter().map(|text| text.as_bytes()))
            .map_err(|e| e.to_string())?;
    }
    writer.into_inner().map_err(|err| err.to_string())
}

/// `value` as tab-separated lines, with a header.
fn to_tsv(value: &Value, terminal: bool) -> Vec<u8> {
    let mut out = String::new();
    for record in records(value) {
        for (index, text) in record.iter().enumerate() {
            out.push_str(if index == 0 { "" } else { "\t" });
            // The backslash first: the other escapes add one.
            let text = text.replace('\\', r"\\").replace('\t', r"\t");
            out.push_str(&safe(&text.replace('\n', r"\n").replace('\r', r"\r"), terminal));
        }
        out.push('\n');
    }
    out.into_bytes()
}

/// The header and the rows of `value` as text fields; nothing when it has no column.
fn records(value: &Value) -> impl Iterator<Item = Vec<Cow<'_, str>>> {
    let rows = rows(value);
    let columns = columns(rows);
    let header: Vec<_> = columns.iter().map(|key| Cow::Borrowed(key.unwrap_or("value"))).collect();
    let header = (!columns.is_empty()).then_some(header);
    let rows = if columns.is_empty() { &[] } else { rows };
    let body = rows.iter().map(move |row| {
        let text = |key: Option<&str>| match cell(row, key) {
            None | Some(Value::Null) => Cow::Borrowed(""),
            Some(other) => cell_text(other),
        };
        columns.iter().copied().map(text).collect()
    });
    header.into_iter().chain(body)
}

/// `field`, with its controls as escapes on a terminal.
fn safe(field: &str, terminal: bool) -> Cow<'_, str> {
    if terminal && field.chars().any(char::is_control) {
        Cow::Owned(shown(field))
    } else {
        Cow::Borrowed(field)
    }
}

/// The columns of `rows`: each key in the order of its first appearance. `None` is the column of
/// the values that are not objects.
fn columns(rows: &[Value]) -> Vec<Option<&str>> {
    let mut columns = Vec::new();
    let mut seen = HashSet::new();
    for row in rows {
        let keys = row.as_object().into_iter().flat_map(|object| object.keys());
        let keys = keys.map(|key| Some(key.as_str())).chain((!row.is_object()).then_some(None));
        columns.extend(keys.filter(|&key| seen.insert(key)));
    }
    columns
}

/// What `row` has in the column `key`.
fn cell<'a>(row: &'a Value, key: Option<&str>) -> Option<&'a Value> {
    match key {
        Some(key) => row.get(key),
        None => (!row.is_object()).then_some(row),
    }
}

/// The value of the JSON document `text`.
fn from_json(text: &[u8]) -> Result<Value, String> {
    serde_json::from_slice(text).map_err(|err| err.to_string())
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

/// The rows of `value`, as [`rows`] gives them.
fn into_rows(value: Value) -> Vec<Value> {
    let Value::Array(rows) = value else { return vec![value] };
    rows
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

/// The narrowest that a column of a table is cut to, so that short cells, as most numbers, stay
/// whole.
const NARROWEST: usize = 8;

/// The border of a table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Border {
    #[default]
    Rounded,
    Light,
    Heavy,
    Ascii,
    Markdown,
    None,
}

impl Border {
    /// The border that `psh.table` calls `name`.
    pub(crate) fn named(name: &str) -> Option<Self> {
        Some(match name {
            "rounded" => Self::Rounded,
            "light" => Self::Light,
            "heavy" => Self::Heavy,
            "ascii" => Self::Ascii,
            "markdown" => Self::Markdown,
            "none" => Self::None,
            _ => return None,
        })
    }

    /// The characters of the border: the side and the line of a rule, and the left, middle and right
    /// of the top rule, the header rule and the bottom rule. A border with no rule has `None`.
    fn parts(self) -> (&'static str, &'static str, [Option<[&'static str; 3]>; 3]) {
        let rules = |top, mid, bottom| [Some(top), Some(mid), Some(bottom)];
        match self {
            Self::Rounded => ("│", "─", rules(["╭", "┬", "╮"], ["├", "┼", "┤"], ["╰", "┴", "╯"])),
            Self::Light => ("│", "─", rules(["┌", "┬", "┐"], ["├", "┼", "┤"], ["└", "┴", "┘"])),
            Self::Heavy => ("┃", "━", rules(["┏", "┳", "┓"], ["┣", "╋", "┫"], ["┗", "┻", "┛"])),
            Self::Ascii => ("|", "-", rules(["+"; 3], ["+"; 3], ["+"; 3])),
            Self::Markdown => ("|", "-", [None, Some(["|"; 3]), None]),
            Self::None => ("", "", [None; 3]),
        }
    }
}

/// How a table looks, as `psh.table` sets it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct TableOptions {
    pub(crate) border: Border,
    pub(crate) index: bool,
    pub(crate) header_rule: bool,

    /// The spaces on each side of a cell.
    pub(crate) padding: usize,

    /// Nested values as JSON text, for one `table` call (`psh.table` does not set it).
    pub(crate) expand: bool,
}

impl Default for TableOptions {
    fn default() -> Self {
        Self {
            border: Border::default(),
            index: true,
            header_rule: true,
            padding: 1,
            expand: false,
        }
    }
}

/// The style of the border and the rules of a table.
const BORDER: Option<Style> = Some(Style::TableBorder);

/// The text and the style that formatters give: for each column, the rows that have one.
type Formats = HashMap<String, HashMap<usize, (String, Option<Style>)>>;

/// A cell of a table, and how it shows.
struct Cell {
    text: String,
    style: Option<Style>,
    right: bool,

    /// A `find` marks its match in this cell: a string, a number, or a formatter's text.
    found: bool,
}

/// The columns whose whole numbers are Unix seconds; a table shows them as an age.
const TIME_COLUMNS: [&str; 2] = ["modified", "when"];

/// The time now in Unix seconds, for a time column.
fn clock(key: Option<&str>) -> Option<i64> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?;
    key.is_some_and(|k| TIME_COLUMNS.contains(&k)).then(|| i64::try_from(now.as_secs()).ok())?
}

/// `secs` as an age at `now`: `now`, `N min ago`, `N h ago`, `N days ago`, else the UTC date. A time
/// in the future is a date too.
fn age(secs: i64, now: i64) -> String {
    let past = now.saturating_sub(secs);
    match past {
        0..60 => "now".to_owned(),
        60..3_600 => format!("{} min ago", past / 60),
        3_600..86_400 => format!("{} h ago", past / 3_600),
        86_400..2_592_000 => format!("{} days ago", past / 86_400),
        _ => {
            // Days to a civil date (Hinnant's algorithm), with years starting in March.
            let z = secs.div_euclid(86_400) + 719_468;
            let era = z.div_euclid(146_097);
            let doe = z.rem_euclid(146_097);
            let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let day = doy - (153 * mp + 2) / 5 + 1;
            let month = if mp < 10 { mp + 3 } else { mp - 9 };
            let year = yoe + era * 400 + i64::from(month <= 2);
            format!("{year:04}-{month:02}-{day:02}")
        }
    }
}

/// The cell of a row that has `value` in its column. `now` is set for a time column.
fn table_cell(
    now: Option<i64>,
    value: Option<&Value>,
    opts: TableOptions,
    changed: Option<&(String, Option<Style>)>,
) -> Cell {
    let (text, style) = match value {
        None | Some(Value::Null) => (String::new(), Style::TableString),
        Some(nested @ (Value::Array(_) | Value::Object(_))) if opts.expand => {
            (shown(&nested.to_string()), Style::TableNested)
        }
        Some(Value::Array(items)) => (format!("[list {} items]", items.len()), Style::TableNested),
        Some(Value::Object(object)) => {
            (format!("{{record {} fields}}", object.len()), Style::TableNested)
        }
        Some(other) => {
            let style = match other {
                Value::Number(_) => Style::TableNumber,
                Value::Bool(_) => Style::TableBool,
                Value::Null | Value::String(_) | Value::Array(_) | Value::Object(_) => {
                    Style::TableString
                }
            };
            let aged = now.zip(other.as_i64()).map(|(now, secs)| age(secs, now));
            let text = aged.unwrap_or_else(|| cell_text(other).into_owned());
            (cell_shown(&text, opts.border), style)
        }
    };
    let right = value.is_some_and(Value::is_number);
    // A formatter gives the text, and the style when it names one.
    match changed {
        Some((found, named)) => Cell {
            text: cell_shown(found, opts.border),
            style: named.or(Some(style)),
            right,
            found: true,
        },
        None => Cell {
            text,
            style: Some(style),
            right,
            found: matches!(value, Some(Value::String(_) | Value::Number(_))),
        },
    }
}

/// `text` for a cell, with its controls as escapes. In markdown a newline is `<br>`: it would end the row.
fn cell_shown(text: &str, border: Border) -> String {
    if border == Border::Markdown { shown(&text.replace('\n', "<br>")) } else { shown(text) }
}

/// True for a column of numbers: its cells are numbers, and the cells with no value do not count.
fn numbers(cells: &[Cell]) -> bool {
    let body = cells.get(1..).unwrap_or_default();
    body.iter().any(|c| c.right) && body.iter().all(|c| c.right || c.text.is_empty())
}

/// The column of the row numbers, with its header.
fn index_column(count: usize) -> Vec<Cell> {
    let cell = |text: String, style| Cell { text, style: Some(style), right: true, found: false };
    let numbers = (0..count).map(|number| cell(number.to_string(), Style::TableIndex));
    std::iter::once(cell("#".to_owned(), Style::TableHeader)).chain(numbers).collect()
}

/// The column `…` that says that columns are missing.
fn more_column(count: usize) -> Vec<Cell> {
    let mark = |row| Cell {
        text: "…".to_owned(),
        style: (row == 0).then_some(Style::TableHeader),
        right: false,
        found: false,
    };
    (0..=count).map(mark).collect()
}

/// The line over a column of `dashes`; for a column of numbers in markdown it ends in a colon.
fn rule_part(line: &str, dashes: usize, right: bool) -> String {
    if right && dashes > 1 { format!("{}:", line.repeat(dashes - 1)) } else { line.repeat(dashes) }
}

/// The `|` of the cells as `\|`: in markdown it would start a cell.
fn escape_bars(cells: &mut [Cell]) {
    for cell in cells {
        cell.text = cell.text.replace('|', "\\|");
    }
}

/// `text`, cut to `wide` columns with a `…` when it is wider.
fn cut_to(text: &str, wide: usize) -> Cow<'_, str> {
    if text_width(text) <= wide {
        return Cow::Borrowed(text);
    }
    let mut cut = String::new();
    let _columns = push_fit(&mut cut, text, wide.saturating_sub(1));
    cut.push('…');
    Cow::Owned(cut)
}

/// The table of `value` in `width` columns of the terminal, in the colors of `theme` or with none:
/// the index of each row, a column for each key in the order of its first appearance, and the column
/// `value` for what is not an object, drawn as `opts` say. `None` when no table is
/// that narrow.
#[expect(clippy::too_many_lines, reason = "one table from its cells to its text")]
fn table(
    value: &Value,
    width: usize,
    theme: Option<&Theme>,
    opts: TableOptions,
    formats: &Formats,
    mark: Option<&(String, bool)>,
) -> Option<String> {
    let rows = rows(value);
    if rows.is_empty() {
        return Some(String::new());
    }
    let (side, line, [top, mid, bottom]) = opts.border.parts();
    // The header rule of a markdown table is part of the format.
    let mid = mid.filter(|_| opts.header_rule || opts.border == Border::Markdown);
    let side_width = usize::from(!side.is_empty());
    // The columns that a column takes beside its text: its padding and its right border.
    let gap = 2 * opts.padding + side_width;
    let header = |text, right| Cell { text, style: Some(Style::TableHeader), right, found: false };
    let widest = |cells: &[Cell]| cells.iter().map(|c| text_width(&c.text)).max().unwrap_or(0);
    // The columns of the terminal that the table takes at least: its left border, and for each
    // column its narrowest cells, its padding and a border.
    let mut least = side_width;
    let mut table = Vec::new();
    if opts.index {
        let index = index_column(rows.len());
        least += widest(&index) + gap;
        table.push((widest(&index), index));
    }
    let fixed = table.len(); // the index column is never cut
    let mut missing = false;
    // Only the columns up to the first one that does not fit get cells: data with keys of its own
    // in each row stays small.
    for key in columns(rows) {
        let now = clock(key);
        let changed = key.and_then(|key| formats.get(key));
        let body = rows.iter().enumerate().map(|(number, row)| {
            table_cell(now, cell(row, key), opts, changed.and_then(|found| found.get(&number)))
        });
        let head = header(cell_shown(key.unwrap_or("value"), opts.border), false);
        let mut cells: Vec<_> = std::iter::once(head).chain(body).collect();
        if opts.border == Border::Markdown {
            escape_bars(&mut cells);
        }
        let natural = widest(&cells);
        if least + natural.min(NARROWEST) + gap > width {
            missing = true;
            break;
        }
        least += natural.min(NARROWEST) + gap;
        // Not wider than the terminal, so that the cut below stays short.
        table.push((natural.min(width), cells));
    }
    // No index and no keys: no column to show.
    if table.is_empty() && !missing {
        return Some(String::new());
    }
    if missing {
        // Room for the column that says so.
        while least + 1 + gap > width && table.len() > fixed {
            least -= table.pop().map_or(0, |(natural, _)| natural.min(NARROWEST) + gap);
        }
        table.push((1, more_column(rows.len())));
    }
    let mut total = side_width + table.iter().map(|(wide, _)| wide + gap).sum::<usize>();
    while total > width {
        let cut = table.iter_mut().skip(fixed).map(|(wide, _)| wide).filter(|w| **w > NARROWEST);
        let Some(wide) = cut.max_by_key(|w| **w) else { break };
        *wide -= 1;
        total -= 1;
    }
    // Not even the index and the column that says that others are missing fit.
    if total > width {
        return None;
    }
    let paint = |out: &mut String, text: &str, style: Option<Style>| {
        if text.is_empty() {
            return;
        }
        let sgr = style.zip(theme).map_or("", |(style, theme)| style.sgr(theme));
        out.extend([sgr, text, if sgr.is_empty() { "" } else { RESET }]);
    };
    let rule = |out: &mut String, rule: Option<[&str; 3]>| {
        let Some([left, middle, right]) = rule else { return };
        let parts: Vec<_> = table
            .iter()
            .map(|(wide, cells)| {
                let aligned = opts.border == Border::Markdown && numbers(cells);
                rule_part(line, wide + 2 * opts.padding, aligned)
            })
            .collect();
        paint(out, &format!("{left}{}{right}", parts.join(middle)), BORDER);
        out.push('\n');
    };
    let pad = " ".repeat(opts.padding);
    let mut out = String::new();
    rule(&mut out, top);
    for row in 0..=rows.len() {
        for (wide, cells) in &table {
            let Some(cell) = cells.get(row) else { continue };
            let text = cut_to(&cell.text, *wide);
            let fill = " ".repeat(wide.saturating_sub(text_width(&text)));
            let (before, after) =
                if cell.right { (fill.as_str(), "") } else { ("", fill.as_str()) };
            paint(&mut out, side, BORDER);
            out.extend([pad.as_str(), before]);
            for (part, style) in parts(&text, mark.filter(|_| cell.found), cell.style) {
                paint(&mut out, part, style);
            }
            out.extend([after, pad.as_str()]);
        }
        paint(&mut out, side, BORDER);
        out.push('\n');
        if row == 0 {
            rule(&mut out, mid);
        }
    }
    rule(&mut out, bottom);
    Some(out)
}

/// The JSON `text` for a terminal: DEL and the C1 controls, which a JSON string can hold as they
/// are, as its escapes, so that data can not drive the terminal. The other controls are escapes in
/// each JSON string.
fn for_terminal(text: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    for c in String::from_utf8_lossy(text).chars() {
        // A write to a vector does not fail.
        drop(match c {
            '\u{7f}'..='\u{9f}' => write!(out, "\\u{:04x}", u32::from(c)),
            _ => write!(out, "{c}"),
        });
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
