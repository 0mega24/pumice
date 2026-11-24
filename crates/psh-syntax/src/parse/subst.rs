use crate::error::RawError;
use crate::parse::lexer::{Op, PResult, Parser, Stop};
use crate::token::{Span, TokenKind};
use crate::tree::{Backquoted, Program, WordPart};

impl Parser<'_> {
    /// `$(..)`, parsed into a nested program (XCU 2.6.3).
    pub(crate) fn command_substitution(&mut self) -> PResult<WordPart> {
        self.skip_continuations();
        let start = self.pos;
        self.consume(TokenKind::CommandSubstitution, 2);
        self.enter()?;
        let outer = self.enter_substitution();
        // The shell reads the text again when it runs the substitution, with the aliases of that
        // time (0026), so the lookup of the outer text is not used inside.
        let lookup = self.alias.take();
        let program = self.nested_program();
        self.alias = lookup;
        self.leave_substitution(outer);
        let program = program?;
        self.consume(TokenKind::CommandSubstitution, 1);
        self.leave();
        Ok(WordPart::CommandSubstitution(Span::new(start, self.pos), program))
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
        let mut depth = 0_usize;
        let mut ahead = self.cooked().skip(skip - 2).peekable();
        if !ahead.by_ref().take(2).eq("((".chars()) {
            return false;
        }
        loop {
            match ahead.next() {
                None => return true,
                Some('(') => depth += 1,
                Some(')') if depth == 0 => return ahead.peek().is_none_or(|&next| next == ')'),
                Some(')') => depth -= 1,
                Some(_) => {}
            }
        }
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
        let mut open = 0_usize;
        loop {
            self.skip_continuations();
            let before = self.pos;
            match self.bump() {
                None => return Err(self.unclosed(start, "unterminated arithmetic expansion")),
                Some(')') if open == 0 => break,
                Some(c) => {
                    match c {
                        '(' => open += 1,
                        ')' => open -= 1,
                        _ => {}
                    }
                    text.push(c);
                }
            }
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
        let program = inner.program();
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
