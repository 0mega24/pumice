//! What the shell gives the line editor: signals, the colors of the line from the tokens of
//! the syntax crate, and the completions of the word before the cursor.

use std::collections::HashMap;
use std::ffi::OsStr;
use std::io::{self, Write};
use std::ops::Range;
use std::os::fd::BorrowedFd;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::time::Duration;

use psh_editor::{Bound, Host, Prompt, Style, Theme, Woke};
use psh_syntax::{ErrorKind, TokenKind};

use crate::builtin::{Builtin, is_command, jobs, trap};
use crate::lua;
use crate::prompt;
use crate::shell::{Flow, Shell};
use crate::sys;

/// The shell while the editor reads a line. A name that is a command is looked up once for the
/// line, so a key press does not search `PATH` again.
pub(crate) struct Assist<'a> {
    pub(crate) sh: &'a mut Shell,

    /// The result of the trap that a signal ran.
    pub(crate) flow: Result<(), Flow>,

    /// The commands that a bound function added while the editor held the history.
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

    /// The names that start with `prefix` and run as a command: built-ins, functions, aliases and
    /// programs of `PATH`. Reserved words are not listed.
    fn commands(&self, prefix: &str) -> Vec<String> {
        let names = Builtin::ALL.iter().map(|(name, _)| *name);
        let others =
            self.sh.functions.keys().chain(self.sh.aliases.keys()).chain(&self.sh.commands);
        let names = names.chain(others.map(|n| &n[..]));
        let mut found: Vec<String> = names
            .filter(|name| name.starts_with(prefix.as_bytes()))
            .map(|name| String::from_utf8_lossy(name).into_owned())
            .collect();
        let dirs = self.sh.var(b"PATH").unwrap_or_default();
        for dir in dirs.split(|&b| b == b':').filter(|dir| !dir.is_empty()) {
            let entries = std::fs::read_dir(OsStr::from_bytes(dir)).into_iter().flatten().flatten();
            found.extend(entries.filter_map(|entry| {
                let name = entry.file_name().into_string().ok()?;
                (name.starts_with(prefix) && sys::is_executable(&entry.path())).then_some(name)
            }));
        }
        found
    }
}

impl Host for Assist<'_> {
    fn bound(&mut self, key: &[u8]) -> Option<Bound> {
        lua::bound(self.sh, key)
    }

    fn call(
        &mut self,
        key: &[u8],
        (line, cursor): (&mut String, &mut usize),
        old: &[String],
    ) -> bool {
        // The editor holds the history; the function gets a copy and what it adds is kept.
        self.sh.history.cmds = old.to_vec();
        self.flow = lua::edit(self.sh, key, line, cursor);
        self.added.extend(self.sh.history.cmds.drain(old.len()..));
        self.sh.history.cmds.clear();
        self.flow.is_ok()
    }

    fn prompt(&self) -> &Prompt {
        &self.prompt
    }

    fn theme(&self) -> Theme {
        self.sh.theme.clone()
    }

    fn sources(&self) -> Vec<BorrowedFd<'_>> {
        if self.more {
            return Vec::new();
        }
        self.sh.prompt.sources()
    }

    fn pause(&self) -> Option<Duration> {
        self.sh.prompt.pause()
    }

    fn woke(&mut self, source: Option<usize>) -> Woke {
        match prompt::woke(self.sh, source, self.more) {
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
            drop(writeln!(io::stderr(), "{message}"));
        }
        if self.flow.is_err() {
            return false;
        }
        self.flow = trap::run_pending(self.sh);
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
            let style =
                match token.kind {
                    TokenKind::Blank | TokenKind::LineContinuation => {
                        assign = false;
                        None
                    }
                    TokenKind::Newline => {
                        (expect, assign) = (true, false);
                        None
                    }
                    TokenKind::Operator => {
                        // The word after a redirection is a file.
                        if text.contains(['<', '>']) {
                            redirect = Some(expect);
                        }
                        (expect, assign) = (!text.contains(['<', '>']), false);
                        Some(Style::Operator)
                    }
                    TokenKind::IoNumber => Some(Style::Operator),
                    TokenKind::Comment => Some(Style::Comment),
                    TokenKind::Reserved => {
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
                        (expect, assign) = (true, false);
                        Some(Style::Variable)
                    }
                    kind if assign => kind_style(kind),
                    // A word that is joined to a quote or an expansion is not a plain name.
                    TokenKind::Word if expect => {
                        expect = false;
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
                            if self.is_command(text) { Style::Command } else { Style::Unknown }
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

    fn complete(&mut self, line: &str, cursor: usize) -> (usize, Vec<String>) {
        let head = line.get(..cursor).unwrap_or_default();
        let start = word_start(head);
        let word = head.get(start..).unwrap_or_default();
        let mut found = Vec::new();
        let mut start = start;
        if let Some((before, prefix)) = word.rsplit_once('$')
            && prefix.chars().all(|c| c.is_alphanumeric() || c == '_')
        {
            start += before.len();
            let names = self.sh.vars.keys().filter(|name| name.starts_with(prefix.as_bytes()));
            found.extend(names.map(|name| format!("${}", String::from_utf8_lossy(name))));
        } else {
            let command = self.in_command_position(head);
            let (value, quote) = unquote(word);
            found =
                if command && !value.contains('/') { self.commands(&value) } else { files(&value) };
            for name in &mut found {
                *name = quote.apply(name);
            }
        }
        found.sort_unstable();
        found.dedup();
        (start, found)
    }
}

/// The start of the word that ends `head`.
fn word_start(head: &str) -> usize {
    let separator = |c: char| c.is_whitespace() || ";&|()<>".contains(c);
    head.char_indices().rev().find(|&(_, c)| separator(c)).map_or(0, |(i, c)| i + c.len_utf8())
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
/// that is open at its end (XCU 2.2).
fn unquote(word: &str) -> (String, Quote) {
    let (mut value, mut quote) = (String::new(), Quote::None);
    let mut chars = word.chars();
    while let Some(c) = chars.next() {
        match (quote, c) {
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
            _ => value.push(c),
        }
    }
    (value, quote)
}

/// The files that `word` starts: the folder part of it, then the names in that folder that start
/// with the rest; a folder ends with `/`. `word` is the text after the shell reads it.
fn files(word: &str) -> Vec<String> {
    let prefix = word.rsplit_once('/').map_or(word, |(_, rest)| rest);
    let folder = word.strip_suffix(prefix).unwrap_or_default();
    let entries =
        std::fs::read_dir(if folder.is_empty() { Path::new(".") } else { Path::new(folder) });
    entries
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            (name.starts_with(prefix) && (!name.starts_with('.') || prefix.starts_with('.')))
                .then(|| format!("{folder}{name}{}", if entry.path().is_dir() { "/" } else { "" }))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0017: the colors of a buffer of 1,000 characters take less than 16 ms with the editor's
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
}
