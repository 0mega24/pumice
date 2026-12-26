use std::rc::Rc;

use crate::error::RawError;
use crate::parse::lexer::{MAX_DEPTH, Op, PResult, Parser, Stop};
use crate::token::{Span, TokenKind};
use crate::tree::{Backquoted, Program, RedirectOp, WordPart};

/// The parentheses, quotes, substitutions and comments that are open in a text.
#[derive(Debug, Default)]
pub(super) struct Nesting {
    /// The character that closes each of them, and true when a `$` is before the opening one.
    closers: Vec<(char, bool)>,

    /// How many of them have the `$`.
    expansions: usize,
    last: char,
}

impl Nesting {
    /// Takes the next character. True when it is outside all of them, or opens one.
    // shortcut: the `)` of a `case` pattern in `$(..)` closes it; upgrade when a script needs it.
    pub(super) fn outside(&mut self, c: char) -> bool {
        let last = std::mem::replace(&mut self.last, c);
        let top = self.closers.last().map(|&(closer, _)| closer);
        if last == '\\' && !matches!(top, Some('\'' | '\n')) {
            self.last = char::default();
            return false;
        }
        if top == Some(c) {
            let expansion = self.closers.pop().is_some_and(|(_, expansion)| expansion);
            self.expansions -= usize::from(expansion);
            return false;
        }
        let closer = match (top, c) {
            (Some('\'' | '\n'), _) => None,
            (_, '"' | '`') => Some(c),
            (_, '(') if last == '$' || !matches!(top, Some('"' | '}')) => Some(')'),
            (_, '{') if last == '$' => Some('}'),
            (Some('"'), _) => None,
            (_, '\'') => Some(c),
            (None | Some(')'), '#') if last.is_whitespace() => Some('\n'),
            _ => None,
        };
        if let Some(closer) = closer {
            let expansion = last == '$' && matches!(c, '(' | '{');
            self.closers.push((closer, expansion));
            self.expansions += usize::from(expansion);
        }
        top.is_none()
    }
}

impl Parser<'_> {
    /// True at `<(` or `>(`.
    pub(crate) fn at_process_substitution(&self) -> bool {
        let mut ahead = self.cooked();
        matches!((ahead.next(), ahead.next()), (Some('<' | '>'), Some('(')))
    }

    /// `$(..)` (XCU 2.6.3), `<(..)` or `>(..)`, parsed into a nested program.
    pub(crate) fn command_substitution(&mut self) -> PResult<WordPart> {
        self.skip_continuations();
        let start = self.pos;
        let first = self.peek_raw();
        self.consume(TokenKind::CommandSubstitution, 2);
        self.enter()?;
        let outer = self.enter_substitution();
        // The shell reads the text again when it runs the substitution, with the aliases of that
        // time, so the lookup of the outer text is not used inside.
        let lookup = self.alias.take();
        let program = self.nested_program();
        self.alias = lookup;
        self.leave_substitution(outer);
        let program = Rc::new(program?);
        self.consume(TokenKind::CommandSubstitution, 1);
        self.leave();
        let span = Span::new(start, self.pos);
        Ok(match first {
            Some('<') => WordPart::ProcessSubstitution(span, RedirectOp::Input, program),
            Some('>') => WordPart::ProcessSubstitution(span, RedirectOp::Output, program),
            _ => WordPart::CommandSubstitution(span, program),
        })
    }

    /// Complete commands up to a `)`, which is left unconsumed.
    fn nested_program(&mut self) -> PResult<Program> {
        let mut commands = Vec::new();
        loop {
            self.linebreak()?;
            let before = self.pos;
            if self.peek_operator() == Some(Op::RParen) {
                break;
            }
            if self.at_eof() {
                return Err(self.expected("`)`"));
            }
            commands.push(self.complete_command(true)?);
            self.progress(before)?;
        }
        let span = match (commands.first(), commands.last()) {
            (Some(first), Some(last)) => Span::new(first.span.start, last.span.end),
            _ => Span::new(self.pos, self.pos),
        };
        Ok(Program { span, commands })
    }

    /// `$((..))` is arithmetic when its parentheses close as `))`. Else, as in `$((a) | b)`, it
    /// is a command substitution that starts with a subshell (XCU 2.6.3). A `)` at the end of the
    /// input leaves it arithmetic, so that the missing `)` is a syntax error (XCU 2.6.3 rationale).
    pub(crate) fn arithmetic_or_substitution(&mut self) -> PResult<WordPart> {
        if !self.at_arithmetic(3) {
            return self.command_substitution();
        }
        self.skip_continuations();
        let start = self.pos;
        let text = self.arithmetic(3)?;
        Ok(WordPart::Arithmetic(Span::new(start, self.pos), text))
    }

    /// True when a `((` ends the next `skip` characters, and `))` closes it, or nothing does.
    pub(crate) fn at_arithmetic(&self, skip: usize) -> bool {
        let ahead = || self.cooked().skip(skip - 2);
        if !ahead().take(2).eq("((".chars()) {
            return false;
        }
        let closed = |quotes: bool| {
            let mut nesting = Nesting::default();
            let mut text = ahead().skip(2).peekable();
            while let Some(c) = text.next() {
                let seen = if quotes || matches!(c, '(' | ')') { c } else { ' ' };
                if nesting.outside(seen) && c == ')' {
                    return Some(text.peek().is_none_or(|&next| next == ')'));
                }
                // Too deep in both readings: no look at the rest, which would be one for each level.
                if nesting.expansions > MAX_DEPTH {
                    return Some(true);
                }
            }
            None
        };
        // In a subshell, a lone quote can be text of a here-document, and then hides the end.
        closed(true).or_else(|| closed(false)).unwrap_or(true)
    }

    /// Consumes an opening of `skip` characters, the text of an arithmetic expression and its `))`.
    /// Gives the text.
    pub(crate) fn arithmetic(&mut self, skip: usize) -> PResult<String> {
        let start = self.pos;
        self.open(TokenKind::Arithmetic);
        for _ in 0..skip {
            self.skip_continuations();
            self.bump();
        }
        let mut text = String::new();
        let mut nesting = Nesting::default();
        loop {
            self.skip_continuations();
            let before = self.pos;
            match self.bump() {
                None => return Err(self.unclosed(start, "unterminated arithmetic expansion")),
                Some(c) if nesting.outside(c) && c == ')' => break,
                Some(c) => text.push(c),
            }
            // The text is parsed when it expands, one level at a time.
            self.check_depth(nesting.expansions)?;
            self.progress(before)?;
        }
        self.skip_continuations();
        if self.bump() != Some(')') {
            return Err(self.unclosed(start, "unterminated arithmetic expansion"));
        }
        self.close();
        Ok(text)
    }

    /// `$'..'` (XCU 2.2.4). The escape sequences stay as written.
    pub(crate) fn dollar_single_quoted(&mut self) -> PResult<WordPart> {
        self.skip_continuations();
        let start = self.pos;
        self.open(TokenKind::DollarSingleQuoted);
        self.bump();
        self.skip_continuations();
        self.bump();
        let mut text = String::new();
        loop {
            let before = self.pos;
            match self.bump() {
                Some('\'') => break,
                Some('\\') => {
                    text.push('\\');
                    if let Some(c) = self.bump() {
                        text.push(c);
                    }
                }
                Some(c) => text.push(c),
                None => return Err(self.unclosed(start, "unterminated `$'`")),
            }
            self.progress(before)?;
        }
        self.close();
        Ok(WordPart::DollarSingleQuoted(Span::new(start, self.pos), text))
    }

    /// A backquoted command substitution. Its text after backslash removal is parsed as a
    /// separate program (XCU 2.6.3). Inside double quotes a backslash also quotes `"`, as in yash.
    pub(crate) fn backquoted(&mut self, in_double_quotes: bool) -> PResult<WordPart> {
        let start = self.pos;
        self.open(TokenKind::Backquoted);
        self.bump();
        let mut text = String::new();
        let mut offsets = Vec::new();
        loop {
            let at = self.pos;
            match self.bump() {
                Some('`') => break,
                Some('\\')
                    if self.peek_raw().is_some_and(|c| {
                        matches!(c, '$' | '`' | '\\') || in_double_quotes && c == '"'
                    }) =>
                {
                    let quoted_at = self.pos;
                    if let Some(c) = self.bump() {
                        text.push(c);
                        offsets.push(quoted_at);
                    }
                }
                Some(c) => {
                    text.push(c);
                    offsets.resize(text.len(), at);
                }
                None => return Err(self.unclosed(start, "unterminated backquote")),
            }
            self.progress(at)?;
        }
        self.close();
        offsets.push(self.pos - 1);
        let mut inner = Parser::new(&text, 0);
        inner.eof_incomplete = false;
        inner.depth = self.depth + 1;
        inner.posix = self.posix;
        let program = Rc::new(inner.program());
        if !inner.errors.is_empty() {
            for error in inner.errors {
                let offset = offsets.get(error.offset).copied().unwrap_or(start);
                self.errors.push(RawError { offset, ..error });
            }
            return Err(Stop);
        }
        Ok(WordPart::Backquoted(Backquoted { span: Span::new(start, self.pos), text, program }))
    }
}
