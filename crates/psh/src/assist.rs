//! What the shell gives the line editor: signals, the colors of the line from the tokens of
//! the syntax crate, and the completions of the word before the cursor.

use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::io::{self, Write};
use std::ops::Range;
use std::os::fd::{BorrowedFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::time::Duration;

use psh_editor::{Bound, Found, Host, Prompt, Style, Theme, Woke};
use psh_syntax::{ErrorKind, SyntaxError, Token, TokenKind};

use crate::builtin::compgen::{self, Line};
use crate::builtin::{Builtin, cd, is_command, jobs, trap};
use crate::prompt;
use crate::shell::{Flow, Shell};
use crate::sys;
use crate::{ipc, lua, redir};

/// A completion: the word, its description and the text that the menu shows in its place.
type Match = (String, String, Option<String>);

/// The shell while the editor reads a line. A name that is a command is looked up once for the
/// line, so a key press does not search `PATH` again.
pub(crate) struct Assist<'a> {
    pub(crate) sh: &'a mut Shell,

    /// The result of the trap that a signal ran.
    pub(crate) flow: Result<(), Flow>,

    /// The history while the editor reads the line; a function that can search it has it back in `sh`.
    pub(crate) cmds: Vec<String>,

    /// The commands that a bound function added, which the editor does not see.
    pub(crate) added: Vec<String>,

    known: HashMap<Vec<u8>, bool>,

    prompt: Prompt,

    /// Whether the line continues a command: its `PS2` stays.
    more: bool,

    /// The message of a segment that failed, which `signal` writes.
    message: Option<String>,
}

impl<'a> Assist<'a> {
    pub(crate) fn new(sh: &'a mut Shell, prompt: Prompt, more: bool) -> Self {
        Self {
            cmds: std::mem::take(&mut sh.history.cmds),
            sh,
            flow: Ok(()),
            added: Vec::new(),
            known: HashMap::new(),
            prompt,
            more,
            message: None,
        }
    }

    /// True when a word after `head` is a command name: `x` there is colored as one.
    fn in_command_position(&mut self, head: &str) -> bool {
        let probe = self.highlight(&format!("{head}x"));
        probe.last().is_some_and(|(range, style)| {
            range.end == head.len() + 1 && matches!(style, Style::Command | Style::Unknown)
        })
    }

    fn is_command(&mut self, name: &str) -> bool {
        *self
            .known
            .entry(name.as_bytes().to_vec())
            .or_insert_with_key(|name| is_command(self.sh, name))
    }

    /// What can replace `value`, the word after `words`: what the spec of their command has,
    /// and files unless it excludes them. A command with no such spec can have one of `complete`:
    /// `line` is its text. Also whether they can be sorted.
    fn arguments(
        &mut self,
        words: &[String],
        value: &str,
        line: &Line<'_>,
    ) -> Result<(Vec<Match>, bool), String> {
        let (mut found, mut from) = (Vec::new(), Some(0));
        let mut sort = true;
        if !words.is_empty() {
            // The functions of a spec run in the middle of a command that is typed.
            let saved = (self.sh.status, self.sh.subst_status);
            let pending = std::mem::take(&mut self.sh.history.pending);
            let result = in_editor(self.sh, |sh| {
                let result = lua::complete(sh, words, value)?;
                if !matches!(result, Ok((_, _, false))) {
                    return Ok(result);
                }
                let Some((matches, sorted)) = compgen::menu(sh, value, line)? else {
                    return Ok(result);
                };
                sort = sorted;
                let matches = matches.into_iter().map(|word| [word, String::new(), String::new()]);
                Ok(Ok((matches.collect(), None, true)))
            });
            self.sh.history.pending = pending;
            (self.sh.status, self.sh.subst_status) = saved;
            let (spec, files, _) = match result {
                Ok(result) => result?,
                Err(flow) => {
                    self.flow = Err(flow);
                    psh_editor::wake();
                    return Ok((found, sort));
                }
            };
            found = spec
                .into_iter()
                .map(|[word, desc, shown]| (word, desc, Some(shown).filter(|s| !s.is_empty())))
                .collect();
            from = files;
        }
        if let Some((kept, path)) = from.and_then(|from| value.split_at_checked(from)) {
            // These take a folder: only folders, and for `cd` also those of `CDPATH`.
            let name = words.first().map(String::as_str);
            let folders = matches!(name, Some("cd" | "pushd" | "z"));
            let places = if name == Some("cd") {
                cd::candidates(self.sh, path.as_bytes())
            } else {
                vec![(path.as_bytes().to_vec(), false)]
            };
            for (place, in_path) in places {
                // A folder of `CDPATH` is not part of the word.
                let cut = if in_path { place.len() - path.len() } else { 0 };
                found.extend(
                    files(&place)
                        .into_iter()
                        .filter(|f| !folders || f.ends_with(b"/"))
                        .filter_map(|f| String::from_utf8(f.get(cut..)?.to_vec()).ok())
                        .map(|f| (format!("{kept}{f}"), String::new(), None)),
                );
            }
        }
        Ok((found, sort))
    }
}

impl Host for Assist<'_> {
    fn bound(&mut self, key: &[u8]) -> Option<Bound> {
        lua::bound(self.sh, key)
    }

    fn history(&self) -> &[String] {
        &self.cmds
    }

    fn call(&mut self, key: &[u8], (line, cursor): (&mut String, &mut usize)) -> bool {
        let count = self.cmds.len();
        self.sh.history.cmds = std::mem::take(&mut self.cmds);
        self.flow = lua::edit(self.sh, key, line, cursor);
        self.cmds = std::mem::take(&mut self.sh.history.cmds);
        self.added.extend(self.cmds.drain(count..));
        self.flow.is_ok()
    }

    fn prompt(&self) -> &Prompt {
        // The editor asks for it to draw it.
        self.sh.timings.borrow_mut().drawn();
        &self.prompt
    }

    fn high(&self, fd: OwnedFd) -> io::Result<OwnedFd> {
        redir::high(fd)
    }

    fn theme(&self) -> Theme {
        self.sh.theme.clone()
    }

    fn sources(&self) -> Vec<BorrowedFd<'_>> {
        // A `PS2` stays, so its wait does not read the segments.
        let mut sources = if self.more { Vec::new() } else { self.sh.prompt.sources() };
        sources.extend(self.sh.ipc.sources());
        sources
    }

    fn pause(&self) -> Option<Duration> {
        self.sh.prompt.pause()
    }

    fn woke(&mut self, mut source: Option<usize>) -> Woke {
        let segments = if self.more { 0 } else { self.sh.prompt.sources().len() };
        if let Some(own) = source.and_then(|n| n.checked_sub(segments)) {
            ipc::serve(self.sh, own);
            source = None;
        }
        // They run in `signal`, with the terminal in its old mode. A `PS2` waits for the next `PS1`.
        if !self.more && self.sh.ipc.is_waiting() {
            return Woke::Stop;
        }
        match in_editor(self.sh, |sh| prompt::woke(sh, source, self.more, true)) {
            Ok(None) => return Woke::Same,
            Ok(Some((text, message))) => {
                self.prompt = prompt::shown(text, self.more);
                self.message = message;
            }
            Err(flow) => self.flow = Err(flow),
        }
        if self.message.is_some() || self.flow.is_err() { Woke::Stop } else { Woke::Prompt }
    }

    fn signal(&mut self) -> bool {
        if let Some(message) = self.message.take() {
            // A diagnostic that can not be written has nowhere else to go.
            drop(io::stderr().write_all(message.as_bytes()));
        }
        if self.flow.is_err() {
            return false;
        }
        self.flow = trap::run_pending(self.sh);
        if !self.more && self.flow.is_ok() && self.sh.ipc.is_waiting() {
            self.flow = ipc::apply(self.sh)
                .and_then(|()| prompt::next(self.sh, false))
                .map(|text| self.prompt = prompt::shown(text, false));
        }
        jobs::notify(self.sh);
        self.flow.is_ok()
    }

    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "a token kind with no rule of its own takes its color from `kind_style`"
    )]
    fn highlight(&mut self, line: &str) -> Vec<(Range<usize>, Style)> {
        let parse = psh_syntax::parse(line);
        let mut out = Vec::with_capacity(parse.tokens.len());
        // Whether a command name can come next, and whether the token is the value of an assignment.
        let (mut expect, mut assign) = (true, false);
        let mut inside = false; // in `[[ ]]`
        // The operator before the command name that comes next, and whether the command is a
        // `where` after `|>`, whose operands compare.
        let (mut join, mut compares) = ("", false);
        let data = cfg!(feature = "data") && !self.sh.options.posix;
        // After a redirection operator: whether a command name could come before it. It comes
        // again after the target.
        let mut redirect = None;
        for (n, token) in parse.tokens.iter().enumerate() {
            let target = redirect.take_if(|_| {
                !matches!(
                    token.kind,
                    TokenKind::Blank
                        | TokenKind::LineContinuation
                        | TokenKind::Newline
                        | TokenKind::Operator
                )
            });
            let range = token.span.start..token.span.end;
            let text = line.get(range.clone()).unwrap_or_default();
            let style = match token.kind {
                TokenKind::Blank | TokenKind::LineContinuation => {
                    assign = false;
                    None
                }
                TokenKind::Newline => {
                    (expect, assign, compares) = (true, false, false);
                    join = waiting_join(line, parse.tokens.get(..n).unwrap_or_default());
                    None
                }
                TokenKind::Operator => {
                    // The word after a redirection is a file.
                    if redirects(text) {
                        redirect = Some(expect);
                    } else {
                        (join, compares) = (text, false);
                    }
                    (expect, assign) = (!redirects(text), false);
                    Some(Style::Operator)
                }
                TokenKind::IoNumber => Some(Style::Operator),
                TokenKind::Comment => Some(Style::Comment),
                TokenKind::Reserved => {
                    // No join stays: what a reserved word starts is no data command.
                    (inside, join) = (text == "[[" || inside && text != "]]", "");
                    expect = matches!(
                        text,
                        "if" | "then" | "elif" | "else" | "while" | "until" | "do" | "{" | "!"
                    );
                    Some(Style::Keyword)
                }
                TokenKind::AssignmentName => {
                    assign = true;
                    Some(Style::Variable)
                }
                TokenKind::CommandSubstitution if text == "$(" => {
                    (expect, assign, join) = (true, false, "");
                    Some(Style::Variable)
                }
                kind if assign => kind_style(kind),
                TokenKind::Word
                    if compares && matches!(text, "==" | "!=" | "<" | ">" | "<=" | ">=") =>
                {
                    Some(Style::Operator)
                }
                // A word that is joined to a quote or an expansion is not a plain name.
                TokenKind::Word if expect && !inside => {
                    expect = false;
                    let join = std::mem::take(&mut join);
                    let rest = parse.tokens.get(n + 1..).unwrap_or_default();
                    let command = data && names_data(self.sh, text, join, (line, rest));
                    compares = command && text == "where";
                    let alone = parse.tokens.get(n + 1).is_none_or(|next| {
                        next.span.start != range.end
                            || matches!(
                                next.kind,
                                TokenKind::Blank
                                    | TokenKind::Newline
                                    | TokenKind::Operator
                                    | TokenKind::Comment
                            )
                    });
                    alone.then(|| {
                        let known = command || self.is_command(text);
                        if known { Style::Command } else { Style::Unknown }
                    })
                }
                kind => {
                    expect = false;
                    kind_style(kind)
                }
            };
            if let Some(before) = target {
                expect = before;
            }
            let bad = parse
                .errors
                .iter()
                .any(|e| e.kind == ErrorKind::Unexpected && range.contains(&e.offset));
            if let Some(style) = style.filter(|_| !bad).or(bad.then_some(Style::Error)) {
                out.push((range, style));
            }
        }
        out
    }

    fn abbreviate(&mut self, line: &str, cursor: usize) -> Option<(usize, String)> {
        let head = line.get(..cursor)?;
        let start = word_start(head);
        let (text, anywhere) = self.sh.abbrs.get(head.get(start..)?.as_bytes())?.clone();
        // The syntax of the whole command decides: the word must be a plain word, not text of a
        // quote or a here-document, which an earlier line can open.
        let all = format!("{}{head}", self.sh.history.pending);
        let from = all.len() - (head.len() - start);
        let plain = psh_syntax::parse(&all)
            .tokens
            .last()
            .is_some_and(|t| t.kind == TokenKind::Word && t.span.start == from);
        let command = self.highlight(&all).last().is_some_and(|(range, style)| {
            range.start == from && matches!(style, Style::Command | Style::Unknown)
        });
        (plain && (command || anywhere))
            .then(|| (start, String::from_utf8_lossy(&text).into_owned()))
    }

    fn complete(&mut self, line: &str, cursor: usize) -> Result<Found, String> {
        let count = self.cmds.len();
        self.sh.history.cmds = std::mem::take(&mut self.cmds);
        let found = self.complete_words(line, cursor);
        self.cmds = std::mem::take(&mut self.sh.history.cmds);
        self.cmds.truncate(count);
        found
    }
}

impl Assist<'_> {
    fn complete_words(&mut self, line: &str, cursor: usize) -> Result<Found, String> {
        let head = line.get(..cursor).unwrap_or_default();
        // The word, or a quote that holds it, can start on a line before (`PS2`).
        let before = self.sh.history.pending.len();
        let text = format!("{}{head}", self.sh.history.pending);
        let Some(Typed { words, mut pieces, command, mut start, backquoted }) = typed(&text) else {
            return Ok(Found::default());
        };
        let word = text.get(start..).unwrap_or_default();
        let variable = word
            .rsplit_once('$')
            .filter(|(_, name)| name.chars().all(|c| c.is_alphanumeric() || c == '_'));
        let (value, quote, breaks) = unquote(word);
        // The text that the matches start with, and the matches before they are quoted.
        let mut sort = true;
        let (value, mut words) = if let Some((kept, prefix)) = variable {
            start += kept.len();
            let names = self.sh.vars.keys().filter(|name| name.starts_with(prefix.as_bytes()));
            let names = names.map(|name| format!("${}", String::from_utf8_lossy(name)));
            (format!("${prefix}"), names.map(|name| (name, String::new(), None)).collect())
        } else {
            let first = self.in_command_position(&text);
            let found = if start < before {
                Vec::new()
            } else if first && !value.contains('/') {
                commands(self.sh, &value)
                    .into_iter()
                    .map(|name| (name, String::new(), None))
                    .collect()
            } else {
                pieces.extend(split(&value, &breaks));
                let from = breaks.last().map_or(0, |at| at + 1);
                let typed = Line { text: text.get(command..).unwrap_or_default(), pieces, from };
                let (found, sorted) = self.arguments(&words, &value, &typed)?;
                sort = sorted;
                found
            };
            (value, found)
        };
        // The text of a line before can not change.
        let Some(start) = start.checked_sub(before) else { return Ok(Found::default()) };
        let apply =
            |name: &str| if variable.is_some() { name.to_owned() } else { quote.apply(name) };
        // Backquotes take these characters out before the shell reads the word (XCU 2.6.3).
        words.retain(|(name, ..)| !backquoted || !apply(name).contains(['\\', '`', '"']));
        // The word of a spec, with its description, is before the same name of a file.
        let mut seen = HashSet::new();
        words.retain(|(name, ..)| seen.insert(name.clone()));
        if sort {
            words.sort_by(|a, b| a.0.cmp(&b.0));
        }
        let first = words.first().map_or("", |(name, ..)| name);
        let shared = words.iter().fold(first, |a, (b, ..)| {
            let same =
                a.chars().zip(b.chars()).take_while(|(x, y)| x == y).map(|(x, _)| x.len_utf8());
            a.get(..same.sum()).unwrap_or_default()
        });
        let shared = if shared.len() > value.len() { apply(shared) } else { String::new() };
        for (name, ..) in &mut words {
            *name = apply(name);
        }
        Ok(Found { start, shared, words })
    }
}

/// The names that start with `prefix` and run as a command: built-ins, functions, aliases and
/// programs of `PATH`. Reserved words are not listed.
pub(crate) fn commands(sh: &Shell, prefix: &str) -> Vec<String> {
    let names = Builtin::ALL.iter().map(|(name, _)| *name);
    let others = sh.functions.keys().chain(sh.aliases.keys()).chain(&sh.commands);
    let names = names.chain(others.map(|n| &n[..]));
    let mut found: Vec<String> = names
        .filter(|name| name.starts_with(prefix.as_bytes()))
        .map(|name| String::from_utf8_lossy(name).into_owned())
        .collect();
    let dirs = sh.var(b"PATH").unwrap_or_default();
    for dir in dirs.split(|&b| b == b':').filter(|dir| !dir.is_empty()) {
        let entries = std::fs::read_dir(OsStr::from_bytes(dir)).into_iter().flatten().flatten();
        found.extend(entries.filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            (name.starts_with(prefix) && sys::is_executable(&entry.path())).then_some(name)
        }));
    }
    found
}

/// The closest name of `names` to the mistyped `name`, within the distance that its length allows:
/// 1 up to 4 bytes, else 2. Of the names at the smallest distance: the same first byte, the
/// shortest, the first in byte order. A name with `/` is a path and gets none.
pub(crate) fn closest<'a>(names: &'a [String], name: &str) -> Option<&'a str> {
    if name.contains('/') {
        return None;
    }
    let limit = if name.len() <= 4 { 1 } else { 2 };
    let ranked = names.iter().filter_map(|candidate| {
        let steps = distance(name.as_bytes(), candidate.as_bytes(), limit)?;
        let other_start = candidate.as_bytes().first() != name.as_bytes().first();
        Some((steps, other_start, candidate.len(), candidate.as_str()))
    });
    ranked.min().map(|(.., candidate)| candidate)
}

/// The optimal string alignment distance of `a` and `b` (a swap of neighbors is one step), or
/// `None` when it is above `limit`.
fn distance(a: &[u8], b: &[u8], limit: usize) -> Option<usize> {
    if a.len().abs_diff(b.len()) > limit {
        return None;
    }
    let at = |row: &[usize], k: usize| row.get(k).copied().unwrap_or(0);
    // The rows before the last one and the last one, over the prefixes of `b`.
    let mut before: Vec<usize> = vec![0; b.len() + 1];
    let mut last: Vec<usize> = (0..=b.len()).collect();
    for (i, &x) in a.iter().enumerate() {
        let mut row = vec![i + 1];
        for (j, &y) in b.iter().enumerate() {
            let mut best =
                (at(&last, j) + usize::from(x != y)).min(at(&last, j + 1) + 1).min(at(&row, j) + 1);
            let swapped = i > 0 && j > 0 && a.get(i - 1) == Some(&y) && b.get(j - 1) == Some(&x);
            if swapped {
                best = best.min(at(&before, j - 1) + 1);
            }
            row.push(best);
        }
        if row.iter().all(|&steps| steps > limit) {
            return None;
        }
        before = std::mem::replace(&mut last, row);
    }
    Some(at(&last, b.len())).filter(|&steps| steps <= limit)
}

/// The start of the word that ends `head`.
fn word_start(head: &str) -> usize {
    let separator = |c: char| c.is_whitespace() || ";&|()<>".contains(c);
    head.char_indices().rev().find(|&(_, c)| separator(c)).map_or(0, |(i, c)| i + c.len_utf8())
}

/// Is `name` that of a data command? A build with no data commands has none.
fn is_data_command(sh: &Shell, name: &str) -> bool {
    #[cfg(feature = "data")]
    return crate::data::is_command(sh, name.as_bytes());
    #[cfg(not(feature = "data"))]
    {
        let _ = (sh, name);
        false
    }
}

/// Is `name` that of a row source: `ls` before `|>` is one? A build with no data commands has none.
pub(crate) fn is_source(name: &str) -> bool {
    #[cfg(feature = "data")]
    return crate::data::is_source(name.as_bytes());
    #[cfg(not(feature = "data"))]
    {
        let _ = name;
        false
    }
}

/// Does the command name `name` run a data command? One does when its name comes after `|>`, the
/// operator `join` before it, and `open` and the row sources also when one starts a pipeline whose first join is `|>`:
/// the operator that ends its command, in the tokens `rest` of `line`.
fn names_data(sh: &Shell, name: &str, join: &str, (line, rest): (&str, &[Token])) -> bool {
    // The substitutions of its words that are open: what they hold ends no command of this level.
    // Below zero, the substitution that holds the command ends it.
    let mut depth = 0_i32;
    let ends = |token: &&Token| {
        let text = token_text(line, token);
        if token.kind == TokenKind::CommandSubstitution {
            depth += i32::from(text.ends_with('(')) - i32::from(text == ")");
        }
        let newline = token.kind == TokenKind::Newline;
        let operator = token.kind == TokenKind::Operator && !redirects(text);
        depth < 0 || depth == 0 && (newline || operator)
    };
    match join {
        "|>" => is_data_command(sh, name),
        "|" | "|&" => false,
        _ if name != "open" && !is_source(name) => false,
        _ => rest.iter().find(ends).is_some_and(|end| token_text(line, end) == "|>"),
    }
}

/// The join that still waits for its command where a newline follows `tokens` of `line`: the last
/// of them that says something. Else none, as the newline ends the pipeline.
fn waiting_join<'a>(line: &'a str, tokens: &[Token]) -> &'a str {
    use TokenKind::{Blank, Comment, LineContinuation, Newline};

    let says = |t: &&Token| !matches!(t.kind, Blank | Newline | Comment | LineContinuation);
    let last = tokens.iter().rev().find(says).map_or("", |token| token_text(line, token));
    if matches!(last, "|" | "|&" | "|>") { last } else { "" }
}

fn token_text<'a>(line: &'a str, token: &Token) -> &'a str {
    line.get(token.span.start..token.span.end).unwrap_or_default()
}

/// The color of a token that is not a name, an operator or a keyword.
const fn kind_style(kind: TokenKind) -> Option<Style> {
    match kind {
        TokenKind::SingleQuoted
        | TokenKind::DollarSingleQuoted
        | TokenKind::DoubleQuote
        | TokenKind::QuotedText => Some(Style::String),
        TokenKind::Parameter
        | TokenKind::CommandSubstitution
        | TokenKind::Backquoted
        | TokenKind::Arithmetic => Some(Style::Variable),
        TokenKind::Blank
        | TokenKind::Newline
        | TokenKind::Comment
        | TokenKind::LineContinuation
        | TokenKind::Operator
        | TokenKind::Reserved
        | TokenKind::IoNumber
        | TokenKind::AssignmentName
        | TokenKind::Word
        | TokenKind::Escape
        | TokenKind::HereDocBody
        | TokenKind::HereDocEnd => None,
    }
}

/// How the end of a word is quoted.
#[derive(Clone, Copy)]
enum Quote {
    None,
    Single,
    Double,
}

impl Quote {
    /// `name` as text that goes back in the word, so that the shell reads it as the name: in a quote
    /// that is still open it starts with that quote (the word is written again as one quote), and
    /// each character that is special there is escaped. A newline outside a quote goes in single
    /// quotes, because a backslash before it is a line continuation (XCU 2.2.1).
    fn apply(self, name: &str) -> String {
        let mut out = String::from(match self {
            Self::None => "",
            Self::Single => "'",
            Self::Double => "\"",
        });
        for c in name.chars() {
            match (self, c) {
                (Self::None, '\n') => out.push_str("'\n'"),
                // `#` starts a comment only at the start of a word (XCU 2.3).
                (Self::None, '#') if !out.is_empty() => out.push(c),
                (Self::None, c) if c.is_whitespace() || "\\'\"`$;&|()<>*?[]{}#~!".contains(c) => {
                    out.extend(['\\', c]);
                }
                (Self::Single, '\'') => out.push_str("'\\''"),
                (Self::Double, '$' | '`' | '"' | '\\') => out.extend(['\\', c]),
                _ => out.push(c),
            }
        }
        out
    }
}

/// The text that the shell reads from `word` (the quotes and backslashes taken out), and the quote
/// that is open at its end (XCU 2.2). Also where `=` and `:` are in that text with no quote.
fn unquote(word: &str) -> (String, Quote, Vec<usize>) {
    let (mut value, mut quote, mut breaks) = (String::new(), Quote::None, Vec::new());
    let mut chars = word.chars();
    while let Some(c) = chars.next() {
        match (quote, c) {
            // A line continuation (XCU 2.2.1).
            (Quote::None | Quote::Double, '\\') if chars.as_str().starts_with('\n') => {
                let _ = chars.next();
            }
            (Quote::None, '\\') => value.extend(chars.next()),
            (Quote::None | Quote::Single, '\'') | (Quote::Double, '"') => {
                quote = if matches!(quote, Quote::None) { Quote::Single } else { Quote::None };
            }
            (Quote::None, '"') => quote = Quote::Double,
            (Quote::Double, '\\') => match chars.clone().next() {
                Some(next @ ('$' | '`' | '"' | '\\')) => {
                    value.push(next);
                    let _ = chars.next();
                }
                _ => value.push(c),
            },
            (Quote::None, '=' | ':') => {
                breaks.push(value.len());
                value.push(c);
            }
            _ => value.push(c),
        }
    }
    (value, quote, breaks)
}

/// `value` at each change between the separators at `breaks` and other text.
fn split(value: &str, breaks: &[usize]) -> Vec<String> {
    let (mut pieces, mut before) = (vec![String::new()], breaks.first() == Some(&0));
    for (at, c) in value.char_indices() {
        let separator = breaks.contains(&at);
        if std::mem::replace(&mut before, separator) != separator {
            pieces.push(String::new());
        }
        pieces.last_mut().into_iter().for_each(|piece| piece.push(c));
    }
    pieces
}

/// Runs `body` while the terminal has the mode of the editor, which a job in it must not give to
/// the shell.
fn in_editor<T>(sh: &mut Shell, body: impl FnOnce(&mut Shell) -> T) -> T {
    let mode = sh.terminal.as_mut().and_then(|terminal| terminal.mode.take());
    let result = body(sh);
    if let Some(terminal) = &mut sh.terminal {
        terminal.mode = mode;
    }
    result
}

/// What is typed before the cursor.
struct Typed {
    /// The words of the command before the word at the cursor, as the shell reads them, with no
    /// assignments and redirections; none when that word is the file of a redirection.
    words: Vec<String>,

    /// The `words`, split for `COMP_WORDS`.
    pieces: Vec<String>,

    /// Where the first of `words` starts.
    command: usize,

    /// Where the word at the cursor starts: no quote is open there.
    start: usize,

    /// The word is in backquotes that are not closed.
    backquoted: bool,
}

/// True when the operator `text` is a redirection.
fn redirects(text: &str) -> bool {
    text.contains(['<', '>']) && text != "|>"
}

/// Finds the word at the end of `text`; `None` when nothing can be completed there.
fn typed(text: &str) -> Option<Typed> {
    let parse = psh_syntax::parse(text);
    if let Some(token) = parse.tokens.last() {
        let at = token.span.start;
        let open = |e: &SyntaxError| e.kind == ErrorKind::Incomplete && e.offset == at;
        if matches!(token.kind, TokenKind::Comment | TokenKind::HereDocBody) {
            return None;
        }
        if token.kind == TokenKind::Backquoted && parse.errors.iter().any(open) {
            // A backslash in it can quote for the backquotes or for the command.
            let inner = text.get(at + 1..).filter(|inner| !inner.contains('\\'))?;
            let typed = typed(inner)?;
            return Some(Typed {
                command: at + 1 + typed.command,
                start: at + 1 + typed.start,
                backquoted: true,
                ..typed
            });
        }
    }
    // The words of the command, and of each command around its `$(`.
    let (mut words, mut outer) = (Vec::<String>::new(), Vec::new());
    // Whether a word is open, whether it is not part of the words, and whether the next one is not.
    let (mut open, mut skip, mut target) = (false, false, false);
    let (mut start, mut command) = (text.len(), text.len());
    for token in parse.tokens {
        let part = text.get(token.span.start..token.span.end).unwrap_or_default();
        match token.kind {
            TokenKind::Blank => open = false,
            TokenKind::Operator if redirects(part) => (open, target) = (false, true),
            TokenKind::Operator | TokenKind::Newline | TokenKind::Reserved => {
                words.clear();
                (open, target) = (false, false);
            }
            TokenKind::IoNumber | TokenKind::Comment | TokenKind::LineContinuation => {}
            TokenKind::AssignmentName
            | TokenKind::CommandSubstitution
            | TokenKind::Word
            | TokenKind::Escape
            | TokenKind::SingleQuoted
            | TokenKind::DollarSingleQuoted
            | TokenKind::DoubleQuote
            | TokenKind::QuotedText
            | TokenKind::Parameter
            | TokenKind::Backquoted
            | TokenKind::Arithmetic
            | TokenKind::HereDocBody
            | TokenKind::HereDocEnd => {
                if token.kind == TokenKind::CommandSubstitution
                    && part == ")"
                    && let Some(level) = outer.pop()
                {
                    (words, skip, start, command) = level;
                    open = true;
                }
                if !open {
                    skip = target || token.kind == TokenKind::AssignmentName;
                    (open, target, start) = (true, false, token.span.start);
                    if !skip {
                        if words.is_empty() {
                            command = start;
                        }
                        words.push(String::new());
                    }
                }
                if let Some(word) = words.last_mut().filter(|_| !skip) {
                    word.push_str(part);
                }
                if part == "$(" && token.kind == TokenKind::CommandSubstitution {
                    outer.push((std::mem::take(&mut words), skip, start, command));
                    open = false;
                }
            }
        }
    }
    if !open {
        start = text.len();
    } else if !skip {
        drop(words.pop());
    }
    if target || open && skip {
        words.clear();
    }
    let mut pieces = Vec::new();
    for word in &mut words {
        let (value, _, breaks) = unquote(word);
        // The name of the command is one word.
        pieces.extend(split(&value, if pieces.is_empty() { &[] } else { &breaks }));
        *word = value;
    }
    Some(Typed { words, pieces, command, start, backquoted: false })
}

/// The files that `word` starts: the folder part of it, then the names in that folder that start
/// with the rest; a folder ends with `/`. `word` is the text after the shell reads it.
pub(crate) fn files(word: &[u8]) -> Vec<Vec<u8>> {
    let split = word.iter().rposition(|&b| b == b'/').map_or(0, |at| at + 1);
    let (folder, prefix) = word.split_at(split);
    let entries = std::fs::read_dir(if folder.is_empty() {
        Path::new(".")
    } else {
        Path::new(OsStr::from_bytes(folder))
    });
    let mut names: Vec<Vec<u8>> = entries
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().as_bytes().to_vec();
            let shown = name.starts_with(prefix)
                && (name.first() != Some(&b'.') || prefix.first() == Some(&b'.'));
            shown.then(|| {
                let slash: &[u8] = if entry.path().is_dir() { b"/" } else { b"" };
                [folder, &name, slash].concat()
            })
        })
        .collect();
    // `read_dir` has no order.
    names.sort_unstable();
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A typo is one step from its command, or two for a long name; a far name gets none.
    #[test]
    fn the_distance_of_a_typo() {
        let rows: &[(&str, &str, Option<usize>)] = &[
            ("cluade", "claude", Some(1)),
            ("nmtiu", "nmtui", Some(1)),
            ("bto", "btop", Some(1)),
            ("lsblj", "lsblk", Some(1)),
            ("clocl", "cloc", Some(1)),
            ("nmtuji", "nmtui", Some(1)),
            ("claide", "claude", Some(1)),
            ("abc", "abc", Some(0)),
            ("abc", "xyz", None),
            ("abcdef", "abxyef", Some(2)),
            ("abcdef", "abxyzf", None),
        ];
        for &(a, b, want) in rows {
            assert_eq!(distance(a.as_bytes(), b.as_bytes(), 2), want, "{a} {b}");
        }
    }

    #[test]
    fn the_closest_command() {
        let list = |names: &[&str]| names.iter().map(ToString::to_string).collect::<Vec<_>>();
        let rows: &[(&[&str], &str, Option<&str>)] = &[
            (&["clause", "claude"], "cluade", Some("claude")),
            (&["btop", "bto2"], "bto", Some("bto2")),
            (&["xbto", "bton"], "bto", Some("bton")),
            (&["abcd"], "abxx", None),
            (&["abcdef"], "abcdxy", Some("abcdef")),
            (&["a/b"], "a/c", None),
            (&["ab"], "zzzzqqq", None),
        ];
        for &(names, name, want) in rows {
            assert_eq!(closest(&list(names), name), want, "{names:?} {name}");
        }
    }

    /// Tab and a bound key lend the history to the shell and get the same buffer back, not a copy.
    #[test]
    fn tab_and_a_bound_key_do_not_copy_the_history() {
        let mut sh = Shell::default();
        sh.history.cmds = vec!["echo a".to_owned(), "ls".to_owned()];
        let place = sh.history.cmds.as_ptr();
        let mut assist = Assist::new(&mut sh, Prompt::default(), false);
        let (mut line, mut cursor) = ("echo /etc/host".to_owned(), 14);
        assert!(assist.complete(&line, cursor).is_ok());
        assert_eq!((assist.history().as_ptr(), assist.history().len()), (place, 2));
        assert!(assist.call(b"\x07", (&mut line, &mut cursor)));
        assert_eq!((assist.history().as_ptr(), assist.history().len()), (place, 2));
    }

    /// The colors of a buffer of 1,000 characters take less than 16 ms with the editor's
    /// redraw; the lookups of names are cached, so each key press parses the line again.
    #[test]
    fn highlighting_a_long_buffer_stays_within_the_budget() {
        let mut sh = Shell::default();
        let line = "echo 'a b' $HOME | zzqq # note\n".repeat(32);
        let start = std::time::Instant::now();
        let mut assist = Assist::new(&mut sh, Prompt::default(), false);
        for _ in 0..100 {
            assert!(assist.highlight(&line).len() > 100);
        }
        let each = start.elapsed() / 100;
        eprintln!("highlight of a key press, {} characters: {each:?}", line.len());
        assert!(each < Duration::from_millis(8), "{each:?}");
    }

    /// After `|>`, a data command is a command and a comparison of `where` an operator, also for
    /// `open` before the first `|>`. Posix mode has no `|>`.
    #[cfg(feature = "data")]
    #[test]
    fn highlighting_the_data_commands() {
        use Style::{Command as C, Operator as O, Unknown as U};
        use Style::{Comment, Keyword as K, String as S, Variable as V};

        let mut sh = Shell::default();
        // Some hosts have a program `open`.
        assert!(sh.set_var(b"PATH", b"/nonexistent".to_vec()).is_ok());
        // A name that `psh.data.command` made, after `|>` only.
        sh.data_commands.insert(b"tally".to_vec());
        for (posix, line, want) in [
            (
                false,
                "x |> tally | tally",
                &[("x", U), ("|>", O), ("tally", C), ("|", O), ("tally", U)][..],
            ),
            (
                false,
                "x |> where a > 1 |> from",
                &[("x", U), ("|>", O), ("where", C), (">", O), ("|>", O), ("from", C)][..],
            ),
            (false, "x |> where a != b", &[("x", U), ("|>", O), ("where", C), ("!=", O)]),
            (
                false,
                "x |> select == |> zz == 1",
                &[("x", U), ("|>", O), ("select", C), ("|>", O), ("zz", U)],
            ),
            (false, "open f |> length", &[("open", C), ("|>", O), ("length", C)]),
            (false, "ls -a |> length", &[("ls", C), ("|>", O), ("length", C)]),
            (false, "x |> table -b ascii", &[("x", U), ("|>", O), ("table", C)]),
            (false, "x | table", &[("x", U), ("|", O), ("table", U)]),
            (false, "open f; where", &[("open", U), (";", O), ("where", U)]),
            (false, "open f | x |> y", &[("open", U), ("|", O), ("x", U), ("|>", O), ("y", U)]),
            (false, "x | open |> y", &[("x", U), ("|", O), ("open", U), ("|>", O), ("y", U)]),
            (false, "x | where == 1", &[("x", U), ("|", O), ("where", U)]),
            (true, "x |> where", &[("x", U), ("|>", O), ("where", U)]),
            // A join ends with its pipeline, also after a quoted name or a lone redirection.
            (false, "x |> 'y'\nfrom", &[("x", U), ("|>", O), ("'y'", S), ("from", U)]),
            (false, "x |> >f\nfrom", &[("x", U), ("|>", O), (">", O), ("from", U)]),
            (false, "x |> #\n\nfrom", &[("x", U), ("|>", O), ("#", Comment), ("from", C)]),
            (false, "x |> if from", &[("x", U), ("|>", O), ("if", K), ("from", U)]),
            (
                false,
                "x |> 'y' $(from )",
                &[("x", U), ("|>", O), ("'y'", S), ("$(", V), ("from", U), (")", V)],
            ),
            // The command of `open` goes past the substitutions of its words, and ends with its own.
            (
                false,
                "open \"$(echo | y )\" <(y;y) |> length",
                &[
                    ("open", C),
                    ("\"", S),
                    ("$(", V),
                    ("echo", C),
                    ("|", O),
                    ("y", U),
                    (")", V),
                    ("\"", S),
                    ("<(", V),
                    (";", O),
                    (")", V),
                    ("|>", O),
                    ("length", C),
                ],
            ),
            (
                false,
                "echo $(open f) |> y",
                &[("echo", C), ("$(", V), ("open", U), (")", V), ("|>", O), ("y", U)],
            ),
        ] {
            sh.options.posix = posix;
            let mut assist = Assist::new(&mut sh, Prompt::default(), false);
            let spans = assist.highlight(line).into_iter();
            let got: Vec<_> =
                spans.map(|(range, style)| (line.get(range).unwrap_or_default(), style)).collect();
            assert_eq!(got, want, "{line}");
        }
    }
}
