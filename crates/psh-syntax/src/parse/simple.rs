use crate::error::ErrorKind;
use crate::parse::lexer::{Op, PResult, Parser, RESERVED};
use crate::parse::span_of;
use crate::parse::word::{WordMode, word_from_parts};
use crate::token::{Span, TokenKind};
use crate::tree::{
    Assignment, Command, Redirect, RedirectKind, RedirectOp, SimpleCommand, SimpleItem,
};

impl Parser<'_> {
    pub(super) fn simple_command(&mut self) -> PResult<Command> {
        let start = self.pos;
        let mut items = Vec::new();
        let mut command_name = false;
        loop {
            self.skip_space();
            let before = self.pos;
            if let Some(redirect) = self.redirect()? {
                items.push(SimpleItem::Redirect(redirect));
                self.progress(before)?;
                continue;
            }
            if !command_name && let Some(assignment) = self.assignment()? {
                items.push(SimpleItem::Assignment(assignment));
                self.progress(before)?;
                continue;
            }
            self.alias_word(!command_name, &RESERVED)?;
            let Some(word) = self.word()? else { break };
            if items.is_empty() {
                self.skip_space();
                if self.peek_operator() == Some(Op::LParen) {
                    return self.function_definition(word).map(Command::Function);
                }
            }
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

    fn assignment(&mut self) -> PResult<Option<Assignment>> {
        let Some(name) = self.peek_assignment_name() else {
            return Ok(None);
        };
        let span = self.consume(TokenKind::AssignmentName, name.len() + 1);
        let value_start = self.pos;
        let parts = self.word_parts(WordMode::Unquoted)?;
        let value = word_from_parts(value_start, parts);
        Ok(Some(Assignment { span: span_of(span.start, value.span.end), name, value }))
    }

    /// A redirection at the position, or `None` when none starts there (XCU 2.7).
    pub(super) fn redirect(&mut self) -> PResult<Option<Redirect>> {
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
            Some(Op::DLess | Op::DLessDash) => None,
            _ => return Ok(None),
        };
        let strip_tabs = self.peek_operator() == Some(Op::DLessDash);
        if let Some(operator) = self.peek_operator() {
            self.eat_operator(operator);
        }
        self.alias_word(false, &[])?;
        let Some(target) = self.word()? else {
            let what = if op.is_some() { "a file name" } else { "a here-document delimiter" };
            return Err(self.expected(what));
        };
        let span = span_of(start, target.span.end);
        let kind = match op {
            Some(op) => RedirectKind::File(op, target),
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
