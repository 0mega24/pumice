use std::cell::Cell;
use std::iter::Peekable;

use crate::error::{ErrorKind, RawError};
use crate::parse::heredoc::HereDocs;
use crate::token::{Span, Token, TokenKind};
use crate::{is_name_char, is_name_start};

/// Nesting depth at which the parser stops with [`ErrorKind::TooDeep`]. The recursion uses
/// several stack frames per level, and test threads have 2 MiB of stack.
pub(crate) const MAX_DEPTH: usize = 200;

thread_local! {
    static STACK_LIMIT: Cell<usize> = const { Cell::new(0) };

    /// Set by each check that finds the stack too low, here and in the shell, which clears it.
    pub static STACK_RAN_OUT: Cell<bool> = const { Cell::new(false) };
}

/// Sets the stack address below which the parser of this thread stops with [`ErrorKind::TooDeep`].
pub fn set_stack_limit(address: usize) {
    STACK_LIMIT.set(address);
}

/// The address of the top of the stack: it falls as the calls nest.
#[inline]
#[must_use]
pub fn stack_address() -> usize {
    let mark = 0_u8;
    std::ptr::from_ref(&mark).addr()
}

/// Unwinds the parser to the top level. The error is in [`Parser::errors`] already.
#[derive(Debug)]
pub(crate) struct Stop;

pub(crate) type PResult<T> = Result<T, Stop>;

/// Operators of XCU 2.10.2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Op {
    AndIf,
    OrIf,
    DSemi,
    DSemiAnd,
    SemiAnd,
    DLessDash,
    TLess,
    DLess,
    DGreat,
    LessAnd,
    GreatAnd,
    AmpGreat,
    AmpDGreat,
    LessGreat,
    Clobber,
    PipeData,
    Pipe,
    Amp,
    Semi,
    Less,
    Great,
    LParen,
    RParen,
}

/// Longest operators first, so that the first match is the longest one (XCU 2.3 rule 2).
const OPERATORS: [(&str, Op); 23] = [
    ("<<-", Op::DLessDash),
    ("<<<", Op::TLess),
    (";;&", Op::DSemiAnd),
    ("&>>", Op::AmpDGreat),
    ("&>", Op::AmpGreat),
    ("&&", Op::AndIf),
    ("||", Op::OrIf),
    (";;", Op::DSemi),
    (";&", Op::SemiAnd),
    ("<<", Op::DLess),
    (">>", Op::DGreat),
    ("<&", Op::LessAnd),
    (">&", Op::GreatAnd),
    ("<>", Op::LessGreat),
    (">|", Op::Clobber),
    ("|>", Op::PipeData),
    ("|", Op::Pipe),
    ("&", Op::Amp),
    (";", Op::Semi),
    ("<", Op::Less),
    (">", Op::Great),
    ("(", Op::LParen),
    (")", Op::RParen),
];

pub(super) const RESERVED: [&str; 19] = [
    "!", "{", "}", "[[", "]]", "case", "do", "done", "elif", "else", "esac", "fi", "for",
    "function", "if", "in", "then", "until", "while",
];

/// Characters that end an unquoted word (XCU 2.3 rules 6 and 7).
pub(crate) const fn is_delimiter(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | ';' | '&' | '|' | '<' | '>' | '(' | ')')
}

/// True for a name of XCU 3.216: letters, digits and underscores, not starting with a digit.
pub(crate) fn is_name(s: &str) -> bool {
    let mut chars = s.chars();
    chars.next().is_some_and(is_name_start) && chars.all(is_name_char)
}

/// True when `ahead` has an optional subscript and then `=` or `+=`.
pub(crate) fn is_assignment_end(ahead: impl Iterator<Item = char>) -> bool {
    let mut ahead = ahead.peekable();
    if ahead.next_if_eq(&'[').is_some() && !skip_subscript(&mut ahead) {
        return false;
    }
    ahead.next_if_eq(&'+');
    ahead.next() == Some('=')
}

/// Skips a subscript and its `]`. False when it is empty or does not end on the line. It pairs the
/// quotes and brackets of expansions but does not parse them, so that the look ahead stays linear.
fn skip_subscript(ahead: &mut Peekable<impl Iterator<Item = char>>) -> bool {
    // The closers of what is open, the innermost one last.
    let (mut open, mut empty) = (vec![']'], true);
    while let (Some(c), Some(&inner)) = (ahead.next(), open.last()) {
        match c {
            _ if c == inner => drop(open.pop()),
            _ if inner == '\'' => {}
            '\\' => drop(ahead.next()),
            '$' if ahead.next_if_eq(&'(').is_some() => open.push(')'),
            '$' if ahead.next_if_eq(&'{').is_some() => open.push('}'),
            '"' | '`' => open.push(c),
            '\'' if inner != '"' => open.push(c),
            '(' if inner == ')' => open.push(')'),
            '[' if inner == ']' => open.push(']'),
            '\n' if inner == ']' => return false,
            _ => {}
        }
        if open.is_empty() {
            return !empty;
        }
        empty = false;
    }
    false
}

/// The lookup of `parse_next`: word text, start offset, true for the command name.
pub(crate) type AliasLookup<'a> = &'a dyn Fn(&str, usize, bool) -> bool;

/// Recursive-descent parser that also produces the token list.
///
/// The parser keeps at most one open token, the piece. A line continuation in a piece ends it
/// and starts a new piece of the same kind after the continuation.
pub(crate) struct Parser<'a> {
    pub(crate) src: &'a str,
    pub(crate) pos: usize,
    pub(crate) tokens: Vec<Token>,
    piece: Option<(TokenKind, usize)>,
    pub(crate) errors: Vec<RawError>,
    pub(crate) depth: usize,
    pub(crate) eof_incomplete: bool,
    pub(crate) here_docs: HereDocs,
    pub(crate) alias: Option<AliasLookup<'a>>,
    pub(crate) posix: bool,

    /// The word that the lookup took as an alias. The parser stopped there.
    pub(crate) alias_hit: Option<Span>,
}

impl<'a> Parser<'a> {
    pub(crate) fn new(src: &'a str, pos: usize) -> Self {
        Self {
            src,
            pos,
            tokens: Vec::new(),
            piece: None,
            errors: Vec::new(),
            depth: 0,
            eof_incomplete: true,
            here_docs: HereDocs::default(),
            alias: None,
            posix: false,
            alias_hit: None,
        }
    }

    pub(crate) fn rest(&self) -> &'a str {
        self.src.get(self.pos..).unwrap_or("")
    }

    /// The next character, line continuations not removed.
    pub(crate) fn peek_raw(&self) -> Option<char> {
        self.rest().chars().next()
    }

    /// The characters from the position on, with line continuations removed.
    pub(crate) fn cooked(&self) -> impl Iterator<Item = char> + 'a {
        let mut rest = self.rest();
        std::iter::from_fn(move || {
            while let Some(after) = rest.strip_prefix("\\\n") {
                rest = after;
            }
            let c = rest.chars().next()?;
            rest = rest.get(c.len_utf8()..).unwrap_or("");
            Some(c)
        })
    }

    pub(crate) fn at_eof(&self) -> bool {
        self.cooked().next().is_none()
    }

    pub(crate) fn bump(&mut self) -> Option<char> {
        let c = self.peek_raw()?;
        self.pos += c.len_utf8();
        Some(c)
    }

    pub(crate) fn push_token(&mut self, kind: TokenKind, start: usize, end: usize) {
        if end > start {
            self.tokens.push(Token { kind, span: Span::new(start, end) });
        }
    }

    /// Ends the open piece and starts a piece of `kind` at the position.
    pub(crate) fn open(&mut self, kind: TokenKind) {
        self.close();
        self.piece = Some((kind, self.pos));
    }

    /// Ends the open piece and gives its kind.
    pub(crate) fn close(&mut self) -> Option<TokenKind> {
        let (kind, start) = self.piece.take()?;
        self.push_token(kind, start, self.pos);
        Some(kind)
    }

    /// Consumes line continuations at the position (XCU 2.2.1).
    pub(crate) fn skip_continuations(&mut self) {
        while self.rest().starts_with("\\\n") {
            let kind = self.close();
            self.push_token(TokenKind::LineContinuation, self.pos, self.pos + 2);
            self.pos += 2;
            if let Some(kind) = kind {
                self.piece = Some((kind, self.pos));
            }
        }
    }

    /// Consumes `count` characters as one token of `kind`, line continuations between them.
    pub(crate) fn consume(&mut self, kind: TokenKind, count: usize) -> Span {
        self.skip_continuations();
        let start = self.pos;
        self.open(kind);
        for _ in 0..count {
            self.skip_continuations();
            self.bump();
        }
        self.close();
        Span::new(start, self.pos)
    }

    /// Consumes blanks, line continuations and a comment.
    pub(crate) fn skip_space(&mut self) {
        loop {
            self.skip_continuations();
            match self.peek_raw() {
                Some(' ' | '\t') => {
                    self.open(TokenKind::Blank);
                    while {
                        self.skip_continuations();
                        matches!(self.peek_raw(), Some(' ' | '\t'))
                    } {
                        self.bump();
                    }
                    self.close();
                }
                Some('#') => {
                    self.open(TokenKind::Comment);
                    while self.peek_raw().is_some_and(|c| c != '\n') {
                        self.bump();
                    }
                    self.close();
                }
                _ => break,
            }
        }
    }

    /// Consumes a newline token, then the here-document bodies that wait for it.
    pub(crate) fn newline(&mut self) -> PResult<()> {
        self.push_token(TokenKind::Newline, self.pos, self.pos + 1);
        self.pos += 1;
        self.read_here_doc_bodies()
    }

    /// Consumes blanks, comments and newlines (XCU 2.10.2 `linebreak`).
    pub(crate) fn linebreak(&mut self) -> PResult<()> {
        loop {
            self.skip_space();
            if self.peek_raw() != Some('\n') {
                return Ok(());
            }
            self.newline()?;
        }
    }

    pub(crate) fn peek_operator(&self) -> Option<Op> {
        // Most positions have none of the characters that start an operator: no search there.
        self.cooked().next().filter(|c| matches!(c, ';' | '&' | '|' | '<' | '>' | '(' | ')'))?;
        // On the stack, as this runs several times for each command.
        let mut ahead = ['\0'; 3];
        for (slot, c) in ahead.iter_mut().zip(self.cooked()) {
            *slot = c;
        }
        // Compared character by character: a `memcmp` call for each operator costs more.
        let found = OPERATORS.iter().find(|(text, _)| text.chars().zip(ahead).all(|(a, b)| a == b));
        let found = found.map(|&(_, op)| op);
        // `&>` is POSIX `&` and then `>`; `;;&` is `;;` and then `&`; `|>` is `|`
        // and then `>`.
        match found {
            Some(Op::AmpGreat | Op::AmpDGreat) if self.posix => Some(Op::Amp),
            Some(Op::DSemiAnd) if self.posix => Some(Op::DSemi),
            Some(Op::PipeData) if self.posix => Some(Op::Pipe),
            other => other,
        }
    }

    pub(crate) fn eat_operator(&mut self, op: Op) -> bool {
        self.skip_space();
        if self.peek_operator() != Some(op) {
            return false;
        }
        let count = OPERATORS.iter().find(|(_, o)| *o == op).map_or(1, |(text, _)| text.len());
        self.consume(TokenKind::Operator, count);
        true
    }

    pub(crate) fn expect_operator(&mut self, op: Op, what: &str) -> PResult<()> {
        if self.eat_operator(op) { Ok(()) } else { Err(self.expected(what)) }
    }

    /// The word at the position when it is unquoted literal text that fits in `buffer`, which has
    /// the length of the longest reserved word. The caller owns it, so that nothing is allocated.
    pub(super) fn peek_short_literal<'b>(&self, buffer: &'b mut [u8; 8]) -> Option<&'b str> {
        let mut len = 0;
        for c in self.cooked() {
            if is_delimiter(c) {
                break;
            }
            if matches!(c, '\'' | '"' | '\\' | '$' | '`') {
                return None;
            }
            c.encode_utf8(buffer.get_mut(len..len + c.len_utf8())?);
            len += c.len_utf8();
        }
        std::str::from_utf8(buffer.get(..len)?).ok()
    }

    /// Gives the word at the position to the alias lookup when it is unquoted literal text and not
    /// one of the reserved words `skip`. Skips blanks first. Stops the parser when the lookup takes it. At
    /// `command` position the lookup also takes a word that starts a command.
    pub(crate) fn alias_word(&mut self, command: bool, skip: &[&str]) -> PResult<()> {
        self.skip_space();
        let Some(lookup) = self.alias else { return Ok(()) };
        let mut text = String::new();
        let mut rest = self.rest();
        while !rest.is_empty() {
            if let Some(after) = rest.strip_prefix("\\\n") {
                rest = after;
                continue;
            }
            let Some(c) = rest.chars().next() else { break };
            if is_delimiter(c) {
                break;
            }
            if matches!(c, '\'' | '"' | '\\' | '$' | '`') {
                return Ok(());
            }
            text.push(c);
            rest = rest.get(c.len_utf8()..).unwrap_or("");
        }
        if text.is_empty() || skip.contains(&text.as_str()) || !lookup(&text, self.pos, command) {
            return Ok(());
        }
        self.close();
        self.alias_hit = Some(Span::new(self.pos, self.src.len() - rest.len()));
        Err(Stop)
    }

    /// The reserved word at the position, if the word there is one (XCU 2.4).
    pub(crate) fn peek_reserved(&self) -> Option<&'static str> {
        let mut buffer = [0; 8];
        let text = self.peek_short_literal(&mut buffer)?;
        RESERVED.iter().copied().find(|r| *r == text)
    }

    pub(crate) fn eat_reserved(&mut self, word: &str) -> bool {
        self.skip_space();
        if self.peek_reserved() != Some(word) {
            return false;
        }
        self.consume(TokenKind::Reserved, word.len());
        true
    }

    pub(crate) fn expect_reserved(&mut self, word: &str) -> PResult<()> {
        if self.eat_reserved(word) { Ok(()) } else { Err(self.expected(&format!("`{word}`"))) }
    }

    /// The name of an assignment word at the position (XCU 2.10.2 rule 7, plus the subscript
    /// and `+=`).
    pub(crate) fn peek_assignment_name(&self) -> Option<String> {
        let name: String = self.cooked().take_while(|c| is_name_char(*c)).collect();
        (is_name(&name) && is_assignment_end(self.cooked().skip(name.len()))).then_some(name)
    }

    /// The digits of an `IO_NUMBER` at the position (XCU 2.10.1 rule 2).
    pub(crate) fn peek_io_number(&self) -> Option<String> {
        let mut digits = String::new();
        let mut ahead = self.cooked();
        while let Some(c) = ahead.next() {
            if c.is_ascii_digit() {
                digits.push(c);
            } else {
                let number = matches!(c, '<' | '>') && ahead.next() != Some('(');
                return (number && !digits.is_empty()).then_some(digits);
            }
        }
        None
    }

    /// A short description of the token at the position, for error messages.
    pub(crate) fn found(&self) -> String {
        if let Some(op) = self.peek_operator() {
            let text = OPERATORS.iter().find(|(_, o)| *o == op).map_or("", |(text, _)| text);
            return format!("`{text}`");
        }
        let word: String = self.cooked().take_while(|c| !is_delimiter(*c)).take(20).collect();
        match self.cooked().next() {
            None => "end of input".to_owned(),
            Some('\n') => "newline".to_owned(),
            Some(_) => format!("`{word}`"),
        }
    }

    pub(crate) fn error(&mut self, kind: ErrorKind, offset: usize, message: String) -> Stop {
        self.close();
        self.errors.push(RawError { kind, offset, message });
        Stop
    }

    /// An error for input that ended before the construct at `offset` was closed.
    pub(crate) fn unclosed(&mut self, offset: usize, message: &str) -> Stop {
        let kind = if self.eof_incomplete { ErrorKind::Incomplete } else { ErrorKind::Unexpected };
        self.error(kind, offset, message.to_owned())
    }

    /// An error at the position: `Incomplete` at the end of input, else `Unexpected`.
    pub(crate) fn expected(&mut self, what: &str) -> Stop {
        self.skip_space();
        let message = format!("expected {what}, found {}", self.found());
        if self.at_eof() {
            return self.unclosed(self.pos, &message);
        }
        self.error(ErrorKind::Unexpected, self.pos, message)
    }

    pub(crate) fn enter(&mut self) -> PResult<()> {
        self.depth += 1;
        self.check_depth(0)
    }

    /// The error of a construct that has `inner` levels in it at the position, when they are too many.
    pub(crate) fn check_depth(&mut self, inner: usize) -> PResult<()> {
        let low = stack_address() < STACK_LIMIT.get();
        if low {
            STACK_RAN_OUT.set(true);
        }
        if low || self.depth + inner > MAX_DEPTH {
            return Err(self.error(ErrorKind::TooDeep, self.pos, "nesting too deep".to_owned()));
        }
        Ok(())
    }

    pub(crate) fn leave(&mut self) {
        self.depth -= 1;
    }

    /// Stops the parser when a loop step consumed no input since `before`. Each loop that
    /// collects items calls it once per step, so that a step that consumes nothing can not make
    /// the loop run, and its memory grow, with no end.
    pub(crate) fn progress(&mut self, before: usize) -> PResult<()> {
        if self.pos > before {
            return Ok(());
        }
        let message = "the parser consumed no input".to_owned();
        Err(self.error(ErrorKind::Unexpected, self.pos, message))
    }
}

#[cfg(test)]
mod tests;
