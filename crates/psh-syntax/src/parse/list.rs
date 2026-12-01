use crate::error::ErrorKind;
use crate::parse::compound::COMPOUND_STARTS;
use crate::parse::lexer::{Op, PResult, Parser, Stop};
use crate::parse::span_of;
use crate::parse::word::WordMode;
use crate::token::{Span, TokenKind};
use crate::tree::{AndOr, AndOrOp, Command, Join, List, ListItem, Pipeline, Program};

/// The result of one top-level step of the parser.
#[derive(Debug)]
pub(crate) enum Step {
    Command(List),
    Error,
    End,
}

/// Reserved words that end a `compound_list`.
const LIST_ENDS: [&str; 8] = ["then", "else", "elif", "fi", "do", "done", "esac", "}"];

impl Parser<'_> {
    /// All complete commands up to the end of input. A syntax error skips to the next line.
    pub(crate) fn program(&mut self) -> Program {
        let start = self.pos;
        let mut commands = Vec::new();
        loop {
            let before = self.pos;
            match self.step() {
                Step::Command(list) => commands.push(list),
                Step::Error => {}
                Step::End => break,
            }
            if self.progress(before).is_err() {
                break;
            }
        }
        let start = commands.first().map_or(start, |c| c.span.start);
        let end = commands.last().map_or(start, |c| c.span.end);
        Program { span: span_of(start, end), commands }
    }

    /// Parses the next complete command and the newline after it.
    pub(crate) fn step(&mut self) -> Step {
        match self.top_command() {
            Ok(Some(list)) => Step::Command(list),
            Ok(None) => Step::End,
            Err(Stop) if self.alias_hit.is_some() => Step::Error,
            Err(Stop) => {
                self.recover();
                Step::Error
            }
        }
    }

    fn top_command(&mut self) -> PResult<Option<List>> {
        self.linebreak()?;
        if self.at_eof() {
            self.skip_continuations();
            return Ok(None);
        }
        let mut list = self.complete_command(false)?;
        self.fill_here_docs(&mut list);
        Ok(Some(list))
    }

    /// Skips to the next newline at depth 0 and reads the here-document bodies after it. The
    /// skipped text still becomes tokens, but no nodes and no more errors.
    fn recover(&mut self) {
        self.close();
        self.depth = 0;
        let errors = self.errors.len();
        loop {
            self.skip_space();
            let before = self.pos;
            match self.peek_raw() {
                None => break,
                Some('\n') => {
                    let _ = self.newline();
                    break;
                }
                Some(_) => {
                    if let Some(op) = self.peek_operator() {
                        self.eat_operator(op);
                    } else if self.word().is_err() {
                        self.close();
                        self.depth = 0;
                    }
                }
            }
            if self.pos == before {
                self.open(TokenKind::Word);
                self.bump();
                self.close();
            }
            if self.pos == before {
                break;
            }
        }
        self.errors.truncate(errors);
        self.drop_here_docs();
    }

    /// A `complete_command` and the newline after it. In `$(..)` a `)` can also end it.
    pub(crate) fn complete_command(&mut self, nested: bool) -> PResult<List> {
        let mut items = Vec::new();
        loop {
            let before = self.pos;
            let and_or = self.and_or()?;
            let (item, separator) = self.list_item(and_or);
            items.push(item);
            self.progress(before)?;
            self.skip_space();
            let end = self.at_eof()
                || self.peek_raw() == Some('\n')
                || nested && self.peek_operator() == Some(Op::RParen);
            if separator.is_none() || end {
                break;
            }
        }
        let span = list_span(&items);
        self.skip_space();
        if self.peek_raw() == Some('\n') {
            self.newline()?;
        } else if self.at_eof() {
            if nested {
                return Err(self.expected("`)`"));
            }
            self.finish_here_docs()?;
        } else if !(nested && self.peek_operator() == Some(Op::RParen)) {
            return Err(self.expected("a newline or `;`"));
        }
        Ok(List { span, items })
    }

    /// Wraps an and-or list and the `;` or `&` after it. The span ends at the separator, or at the
    /// and-or list when there is none, so that blanks before the next token stay outside.
    fn list_item(&mut self, and_or: AndOr) -> (ListItem, Option<Op>) {
        let separator = self.separator_op();
        let end = if separator.is_some() { self.pos } else { and_or.span.end };
        let item = ListItem {
            span: span_of(and_or.span.start, end),
            asynchronous: separator == Some(Op::Amp),
            and_or,
        };
        (item, separator)
    }

    /// Consumes `;` or `&` after an and-or list.
    fn separator_op(&mut self) -> Option<Op> {
        [Op::Semi, Op::Amp].into_iter().find(|op| self.eat_operator(*op))
    }

    /// True when the next token can not start an and-or list of a `compound_list`.
    fn at_list_end(&mut self) -> bool {
        self.skip_space();
        match self.peek_operator() {
            Some(Op::RParen | Op::DSemi | Op::SemiAnd | Op::DSemiAnd) => true,
            Some(_) => false,
            None => self.at_eof() || self.peek_reserved().is_some_and(|w| LIST_ENDS.contains(&w)),
        }
    }

    /// A `compound_list` with at least one and-or list.
    pub(super) fn compound_list(&mut self) -> PResult<List> {
        match self.list_items()? {
            Some(list) => Ok(list),
            None => Err(self.expected("a command")),
        }
    }

    /// A `compound_list`, or `None` when no command is before its end.
    pub(super) fn list_items(&mut self) -> PResult<Option<List>> {
        self.linebreak()?;
        let mut items = Vec::new();
        while !self.at_list_end() {
            let before = self.pos;
            let and_or = self.and_or()?;
            let (item, separator) = self.list_item(and_or);
            items.push(item);
            self.progress(before)?;
            self.skip_space();
            if separator.is_none() && self.peek_raw() != Some('\n') {
                break;
            }
            self.linebreak()?;
        }
        if items.is_empty() {
            return Ok(None);
        }
        Ok(Some(List { span: list_span(&items), items }))
    }

    fn and_or(&mut self) -> PResult<AndOr> {
        let first = self.pipeline()?;
        let mut rest = Vec::new();
        loop {
            let before = self.pos;
            let op = if self.eat_operator(Op::AndIf) {
                AndOrOp::And
            } else if self.eat_operator(Op::OrIf) {
                AndOrOp::Or
            } else {
                break;
            };
            self.linebreak()?;
            rest.push((op, self.pipeline()?));
            self.progress(before)?;
        }
        let end = rest.last().map_or(first.span.end, |(_, p)| p.span.end);
        Ok(AndOr { span: span_of(first.span.start, end), first, rest })
    }

    fn pipeline(&mut self) -> PResult<Pipeline> {
        self.skip_space();
        let start = self.pos;
        let negated = self.eat_reserved("!");
        let (mut commands, mut joins) = (Vec::new(), Vec::new());
        // One call of `command`: each call site adds to the frame of this recursion.
        loop {
            let before = self.pos;
            commands.push(self.command(joins.last() == Some(&Join::Data))?);
            self.progress(before)?;
            let Some(join) = self.join_operator() else { break };
            joins.push(join);
            self.linebreak()?;
        }
        let end = commands.last().map_or(start, |c| c.span().end);
        Ok(Pipeline { span: span_of(start, end), negated, commands, joins })
    }

    /// Consumes `|` or `|>` between two commands of a pipeline.
    fn join_operator(&mut self) -> Option<Join> {
        if self.eat_operator(Op::Pipe) {
            return Some(Join::Pipe);
        }
        self.eat_operator(Op::PipeData).then_some(Join::Data)
    }

    /// The command after a join; `data` is true after `|>`.
    fn command(&mut self, data: bool) -> PResult<Command> {
        self.skip_space();
        self.enter()?;
        let command = match self.peek_reserved() {
            Some(word) if COMPOUND_STARTS.contains(&word) => {
                self.compound_command().map(Command::Compound)
            }
            Some("function") => {
                let start = self.consume(TokenKind::Reserved, 8).start;
                self.skip_space();
                let name = self.word_in(WordMode::Command)?;
                self.function_definition(name, Some(start)).map(Command::Function)
            }
            Some(word) => Err(self.error(
                ErrorKind::Unexpected,
                self.pos,
                format!("expected a command, found `{word}`"),
            )),
            None if self.peek_operator() == Some(Op::LParen) => {
                self.compound_command().map(Command::Compound)
            }
            None => self.simple_command(data),
        };
        self.leave();
        command
    }
}

fn list_span(items: &[ListItem]) -> Span {
    match (items.first(), items.last()) {
        (Some(first), Some(last)) => span_of(first.span.start, last.span.end),
        _ => Span::default(),
    }
}
