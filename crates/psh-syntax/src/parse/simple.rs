use crate::error::ErrorKind;
use crate::parse::lexer::{Op, PResult, Parser, RESERVED, is_assignment_end};
use crate::parse::span_of;
use crate::parse::word::{WordMode, word_from_parts};
use crate::token::{Span, TokenKind};
use crate::tree::{
    ArrayItem, Assignment, AssignmentValue, Command, Redirect, RedirectKind, RedirectOp,
    SimpleCommand, SimpleItem, Word, WordPart,
};

/// The commands whose operands can be assignments (0008).
const DECLARE: [&str; 5] = ["declare", "typeset", "local", "export", "readonly"];

impl Parser<'_> {
    pub(super) fn simple_command(&mut self) -> PResult<Command> {
        let start = self.pos;
        let mut items = Vec::new();
        let mut command_name = false;
        let mut assignments = true;
        let mut literal = false;
        loop {
            self.skip_space();
            let before = self.pos;
            if let Some(redirect) = self.redirect()? {
                items.push(SimpleItem::Redirect(redirect));
                self.progress(before)?;
                continue;
            }
            if assignments && let Some(assignment) = self.assignment(literal)? {
                items.push(SimpleItem::Assignment(assignment));
                self.progress(before)?;
                continue;
            }
            self.alias_word(!command_name, &RESERVED)?;
            let mode = if items.is_empty() { WordMode::Command } else { WordMode::Unquoted };
            let Some(word) = self.word_in(mode)? else { break };
            if items.is_empty() {
                self.skip_space();
                if self.peek_operator() == Some(Op::LParen) {
                    return self.function_definition(Some(word), None).map(Command::Function);
                }
            }
            let text = match word.parts.as_slice() {
                [WordPart::Literal(_, text)] => text.as_str(),
                _ => "",
            };
            literal |= !command_name && text == "let";
            assignments &= command_name || literal || DECLARE.contains(&text);
            command_name = true;
            items.push(SimpleItem::Word(word));
            self.progress(before)?;
        }
        let Some(last) = items.last() else {
            return Err(self.expected("a command"));
        };
        let end = simple_item_span(last).end;
        Ok(Command::Simple(SimpleCommand { span: span_of(start, end), items }))
    }

    /// An assignment at the position; with `literal` only `name=(items)`, as after `let`.
    fn assignment(&mut self, literal: bool) -> PResult<Option<Assignment>> {
        let Some(name) = self.peek_assignment_name() else {
            return Ok(None);
        };
        let mut ahead = self.cooked().skip(name.len()).skip_while(|&c| c == '+');
        if literal && !(ahead.next() == Some('=') && ahead.next() == Some('(')) {
            return Ok(None);
        }
        self.skip_continuations();
        let start = self.pos;
        let (subscript, append) = self.assignment_target(name.len())?;
        let (value, end) = if subscript.is_none() && self.cooked().next() == Some('(') {
            (AssignmentValue::Array(self.array_literal()?), self.pos)
        } else {
            let value_start = self.pos;
            let parts = self.word_parts(WordMode::Unquoted)?;
            let word = word_from_parts(value_start, parts);
            let end = word.span.end;
            (AssignmentValue::Word(word), end)
        };
        Ok(Some(Assignment { span: span_of(start, end), name, subscript, append, value }))
    }

    /// Consumes a name of `name_len` characters, its subscript and the `=` or `+=`. Gives the
    /// subscript and whether the operator is `+=`.
    fn assignment_target(&mut self, name_len: usize) -> PResult<(Option<Word>, bool)> {
        let (subscript, before) = if self.cooked().nth(name_len) == Some('[') {
            self.consume(TokenKind::AssignmentName, name_len + 1);
            (Some(self.subscript()?), 1)
        } else {
            (None, name_len)
        };
        let ahead: String = self.cooked().skip(before).take(2).collect();
        let append = ahead == "+=";
        if !append && !ahead.starts_with('=') {
            return Err(self.expected("`]=`"));
        }
        self.consume(TokenKind::AssignmentName, before + 1 + usize::from(append));
        Ok((subscript, append))
    }

    /// The items of an array literal, from its `(` to its `)`.
    fn array_literal(&mut self) -> PResult<Vec<ArrayItem>> {
        self.consume(TokenKind::AssignmentName, 1);
        let mut items = Vec::new();
        loop {
            self.linebreak()?;
            let before = self.pos;
            if self.peek_raw() == Some(')') {
                self.consume(TokenKind::AssignmentName, 1);
                return Ok(items);
            }
            let (key, append) = if self.peek_raw() == Some('[') && is_assignment_end(self.cooked())
            {
                self.assignment_target(0)?
            } else {
                (None, false)
            };
            let value_start = self.pos;
            let parts = self.word_parts(WordMode::Unquoted)?;
            if key.is_none() && parts.is_empty() {
                return Err(self.expected("`)`"));
            }
            items.push(ArrayItem { key, append, value: word_from_parts(value_start, parts) });
            self.progress(before)?;
        }
    }

    /// A redirection at the position, or `None` when none starts there (XCU 2.7).
    pub(super) fn redirect(&mut self) -> PResult<Option<Redirect>> {
        if self.at_process_substitution() {
            return Ok(None);
        }
        let start = self.pos;
        let fd = match self.peek_io_number() {
            Some(digits) => {
                self.consume(TokenKind::IoNumber, digits.len());
                let Ok(fd) = digits.parse() else {
                    let message = "file descriptor number too large".to_owned();
                    return Err(self.error(ErrorKind::Unexpected, start, message));
                };
                Some(fd)
            }
            None => None,
        };
        let op = match self.peek_operator() {
            Some(Op::Less) => Some(RedirectOp::Input),
            Some(Op::Great) => Some(RedirectOp::Output),
            Some(Op::DGreat) => Some(RedirectOp::Append),
            Some(Op::Clobber) => Some(RedirectOp::Clobber),
            Some(Op::LessGreat) => Some(RedirectOp::ReadWrite),
            Some(Op::LessAnd) => Some(RedirectOp::DupInput),
            Some(Op::GreatAnd) => Some(RedirectOp::DupOutput),
            Some(Op::AmpGreat) => Some(RedirectOp::Both),
            Some(Op::AmpDGreat) => Some(RedirectOp::AppendBoth),
            Some(Op::DLess | Op::DLessDash | Op::TLess) => None,
            _ => return Ok(None),
        };
        let strip_tabs = self.peek_operator() == Some(Op::DLessDash);
        let here_string = self.peek_operator() == Some(Op::TLess);
        if let Some(operator) = self.peek_operator() {
            self.eat_operator(operator);
        }
        self.alias_word(false, &[])?;
        let Some(target) = self.word()? else {
            let what = match op {
                Some(_) => "a file name",
                None if here_string => "a here-string",
                None => "a here-document delimiter",
            };
            return Err(self.expected(what));
        };
        let span = span_of(start, target.span.end);
        let kind = match op {
            Some(op) => RedirectKind::File(op, target),
            None if here_string => RedirectKind::HereString(target),
            None => RedirectKind::HereDoc(self.here_doc(&target, strip_tabs)),
        };
        Ok(Some(Redirect { span, fd, kind }))
    }
}

const fn simple_item_span(item: &SimpleItem) -> Span {
    match item {
        SimpleItem::Assignment(a) => a.span,
        SimpleItem::Word(w) => w.span,
        SimpleItem::Redirect(r) => r.span,
    }
}
