use crate::error::ErrorKind;
use crate::lexer::{Op, PResult, Parser, Stop, is_name};
use crate::token::{Span, TokenKind};
use crate::tree::{
    AndOr, AndOrOp, Assignment, CaseClause, CaseItem, CaseTerminator, Command, CompoundCommand,
    CompoundKind, ForClause, FunctionDefinition, IfClause, List, ListItem, LoopClause, Pipeline,
    Program, Redirect, RedirectKind, RedirectOp, SimpleCommand, SimpleItem, Word, WordPart,
};
use crate::word::{WordMode, word_from_parts};

/// The result of one top-level step of the parser.
#[derive(Debug)]
pub(crate) enum Step {
    Command(List),
    Error,
    End,
}

/// Reserved words that start a compound command.
const COMPOUND_STARTS: [&str; 6] = ["{", "if", "while", "until", "for", "case"];

/// Reserved words that end a `compound_list`.
const LIST_ENDS: [&str; 8] = ["then", "else", "elif", "fi", "do", "done", "esac", "}"];

fn span_of(start: usize, end: usize) -> Span {
    Span::new(start, end.max(start))
}

/// The text of a word that is only unquoted literal text.
fn literal_text(word: &Word) -> Option<&str> {
    match word.parts.as_slice() {
        [WordPart::Literal(_, text)] => Some(text),
        _ => None,
    }
}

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
        Program {
            span: span_of(start, end),
            commands,
        }
    }

    /// Parses the next complete command and the newline after it.
    pub(crate) fn step(&mut self) -> Step {
        match self.top_command() {
            Ok(Some(list)) => Step::Command(list),
            Ok(None) => Step::End,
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
        let _ = self.close();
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
                        let _ = self.eat_operator(op);
                    } else if self.word().is_err() {
                        let _ = self.close();
                        self.depth = 0;
                    }
                }
            }
            if self.pos == before {
                self.open(TokenKind::Word);
                let _ = self.bump();
                let _ = self.close();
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
        let end = if separator.is_some() {
            self.pos
        } else {
            and_or.span.end
        };
        let item = ListItem {
            span: span_of(and_or.span.start, end),
            asynchronous: separator == Some(Op::Amp),
            and_or,
        };
        (item, separator)
    }

    /// Consumes `;` or `&` after an and-or list.
    fn separator_op(&mut self) -> Option<Op> {
        [Op::Semi, Op::Amp]
            .into_iter()
            .find(|op| self.eat_operator(*op))
    }

    /// True when the next token can not start an and-or list of a `compound_list`.
    fn at_list_end(&mut self) -> bool {
        self.skip_space();
        match self.peek_operator() {
            Some(Op::RParen | Op::DSemi | Op::SemiAnd) => true,
            Some(_) => false,
            None => self.at_eof() || self.peek_reserved().is_some_and(|w| LIST_ENDS.contains(&w)),
        }
    }

    /// A `compound_list` with at least one and-or list.
    fn compound_list(&mut self) -> PResult<List> {
        match self.list_items()? {
            Some(list) => Ok(list),
            None => Err(self.expected("a command")),
        }
    }

    /// A `compound_list`, or `None` when no command is before its end.
    fn list_items(&mut self) -> PResult<Option<List>> {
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
        Ok(Some(List {
            span: list_span(&items),
            items,
        }))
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
        Ok(AndOr {
            span: span_of(first.span.start, end),
            first,
            rest,
        })
    }

    fn pipeline(&mut self) -> PResult<Pipeline> {
        self.skip_space();
        let start = self.pos;
        let negated = self.eat_reserved("!");
        let mut commands = vec![self.command()?];
        loop {
            let before = self.pos;
            if !self.eat_operator(Op::Pipe) {
                break;
            }
            self.linebreak()?;
            commands.push(self.command()?);
            self.progress(before)?;
        }
        let end = commands.last().map_or(start, |c| command_span(c).end);
        Ok(Pipeline {
            span: span_of(start, end),
            negated,
            commands,
        })
    }

    fn command(&mut self) -> PResult<Command> {
        self.skip_space();
        self.enter()?;
        let command = match self.peek_reserved() {
            Some(word) if COMPOUND_STARTS.contains(&word) => {
                self.compound_command().map(Command::Compound)
            }
            Some(word) => Err(self.error(
                ErrorKind::Unexpected,
                self.pos,
                format!("expected a command, found `{word}`"),
            )),
            None if self.peek_operator() == Some(Op::LParen) => {
                self.compound_command().map(Command::Compound)
            }
            None => self.simple_command(),
        };
        self.leave();
        command
    }

    /// A compound command at the position and the redirections after it.
    fn compound_command(&mut self) -> PResult<CompoundCommand> {
        let start = self.pos;
        let kind = if self.eat_operator(Op::LParen) {
            let list = self.compound_list()?;
            self.expect_operator(Op::RParen, "`)`")?;
            CompoundKind::Subshell(list)
        } else if self.eat_reserved("{") {
            let list = self.compound_list()?;
            self.expect_reserved("}")?;
            CompoundKind::BraceGroup(list)
        } else if self.eat_reserved("if") {
            CompoundKind::If(self.if_clause()?)
        } else if self.eat_reserved("while") {
            CompoundKind::While(self.loop_clause()?)
        } else if self.eat_reserved("until") {
            CompoundKind::Until(self.loop_clause()?)
        } else if self.eat_reserved("for") {
            CompoundKind::For(self.for_clause()?)
        } else if self.eat_reserved("case") {
            CompoundKind::Case(self.case_clause()?)
        } else {
            return Err(self.expected("a compound command"));
        };
        let mut end = self.pos;
        let mut redirects = Vec::new();
        loop {
            self.skip_space();
            let before = self.pos;
            let Some(redirect) = self.redirect()? else {
                break;
            };
            end = redirect.span.end;
            redirects.push(redirect);
            self.progress(before)?;
        }
        Ok(CompoundCommand {
            span: span_of(start, end),
            kind,
            redirects,
        })
    }

    fn if_clause(&mut self) -> PResult<IfClause> {
        let condition = self.compound_list()?;
        self.expect_reserved("then")?;
        let then_body = self.compound_list()?;
        let mut elifs = Vec::new();
        loop {
            let before = self.pos;
            if !self.eat_reserved("elif") {
                break;
            }
            let elif_condition = self.compound_list()?;
            self.expect_reserved("then")?;
            elifs.push((elif_condition, self.compound_list()?));
            self.progress(before)?;
        }
        let else_body = if self.eat_reserved("else") {
            Some(self.compound_list()?)
        } else {
            None
        };
        self.expect_reserved("fi")?;
        Ok(IfClause {
            condition,
            then_body,
            elifs,
            else_body,
        })
    }

    fn loop_clause(&mut self) -> PResult<LoopClause> {
        let condition = self.compound_list()?;
        let body = self.do_group()?;
        Ok(LoopClause { condition, body })
    }

    fn do_group(&mut self) -> PResult<List> {
        self.expect_reserved("do")?;
        let body = self.compound_list()?;
        self.expect_reserved("done")?;
        Ok(body)
    }

    /// A name for `for` or a function definition (XCU 2.10.2 rules 5 and 8).
    fn name(&mut self, word: Option<Word>, what: &str) -> PResult<(String, Span)> {
        let Some(word) = word else {
            return Err(self.expected(what));
        };
        match literal_text(&word) {
            Some(text) if is_name(text) => Ok((text.to_owned(), word.span)),
            _ => Err(self.error(
                ErrorKind::Unexpected,
                word.span.start,
                format!("invalid {what}"),
            )),
        }
    }

    fn for_clause(&mut self) -> PResult<ForClause> {
        self.skip_space();
        let word = self.word()?;
        let (name, name_span) = self.name(word, "loop variable name")?;
        let words = if self.eat_operator(Op::Semi) {
            None
        } else {
            self.linebreak()?;
            if self.eat_reserved("in") {
                let mut words = Vec::new();
                loop {
                    self.skip_space();
                    let before = self.pos;
                    let Some(item) = self.word()? else { break };
                    words.push(item);
                    self.progress(before)?;
                }
                if !self.eat_operator(Op::Semi) && self.peek_raw() != Some('\n') {
                    return Err(self.expected("`;` or a newline"));
                }
                Some(words)
            } else {
                None
            }
        };
        self.linebreak()?;
        let body = self.do_group()?;
        Ok(ForClause {
            name,
            name_span,
            words,
            body,
        })
    }

    fn case_clause(&mut self) -> PResult<CaseClause> {
        self.skip_space();
        let Some(subject) = self.word()? else {
            return Err(self.expected("a word"));
        };
        self.linebreak()?;
        self.expect_reserved("in")?;
        let mut items = Vec::new();
        loop {
            self.linebreak()?;
            let before = self.pos;
            if self.eat_reserved("esac") {
                break;
            }
            let item = self.case_item()?;
            let last = item.terminator.is_none();
            items.push(item);
            self.progress(before)?;
            if last {
                self.linebreak()?;
                self.expect_reserved("esac")?;
                break;
            }
        }
        Ok(CaseClause { subject, items })
    }

    fn case_item(&mut self) -> PResult<CaseItem> {
        let start = self.pos;
        let _ = self.eat_operator(Op::LParen);
        let mut patterns = Vec::new();
        loop {
            self.skip_space();
            let before = self.pos;
            let Some(word) = self.word()? else {
                return Err(self.expected("a pattern"));
            };
            patterns.push(word);
            self.progress(before)?;
            if !self.eat_operator(Op::Pipe) {
                break;
            }
        }
        self.expect_operator(Op::RParen, "`)`")?;
        let body = self.list_items()?;
        let terminator = if self.eat_operator(Op::DSemi) {
            Some(CaseTerminator::Break)
        } else if self.eat_operator(Op::SemiAnd) {
            Some(CaseTerminator::FallThrough)
        } else {
            None
        };
        let end = match (&terminator, &body) {
            (None, Some(body)) => body.span.end,
            (None, None) => patterns.last().map_or(start, |p| p.span.end),
            (Some(_), _) => self.pos,
        };
        Ok(CaseItem {
            span: span_of(start, end),
            patterns,
            body,
            terminator,
        })
    }

    fn simple_command(&mut self) -> PResult<Command> {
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
        Ok(Command::Simple(SimpleCommand {
            span: span_of(start, end),
            items,
        }))
    }

    fn function_definition(&mut self, word: Word) -> PResult<FunctionDefinition> {
        let (name, name_span) = self.name(Some(word), "function name")?;
        self.expect_operator(Op::LParen, "`(`")?;
        self.expect_operator(Op::RParen, "`)`")?;
        self.linebreak()?;
        let compound = self
            .peek_reserved()
            .is_some_and(|w| COMPOUND_STARTS.contains(&w))
            || self.peek_operator() == Some(Op::LParen);
        if !compound {
            return Err(self.expected("a compound command"));
        }
        self.enter()?;
        let body = self.compound_command()?;
        self.leave();
        Ok(FunctionDefinition {
            span: span_of(name_span.start, body.span.end),
            name,
            name_span,
            body: Box::new(body),
        })
    }

    fn assignment(&mut self) -> PResult<Option<Assignment>> {
        let Some(name) = self.peek_assignment_name() else {
            return Ok(None);
        };
        let span = self.consume(TokenKind::AssignmentName, name.len() + 1);
        let value_start = self.pos;
        let parts = self.word_parts(WordMode::Unquoted)?;
        let value = word_from_parts(value_start, parts);
        Ok(Some(Assignment {
            span: span_of(span.start, value.span.end),
            name,
            value,
        }))
    }

    /// A redirection at the position, or `None` when none starts there (XCU 2.7).
    fn redirect(&mut self) -> PResult<Option<Redirect>> {
        let start = self.pos;
        let fd = match self.peek_io_number() {
            Some(digits) => {
                let _ = self.consume(TokenKind::IoNumber, digits.len());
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
            let _ = self.eat_operator(operator);
        }
        self.skip_space();
        let Some(target) = self.word()? else {
            let what = if op.is_some() {
                "a file name"
            } else {
                "a here-document delimiter"
            };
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

fn list_span(items: &[ListItem]) -> Span {
    match (items.first(), items.last()) {
        (Some(first), Some(last)) => span_of(first.span.start, last.span.end),
        _ => Span::default(),
    }
}

pub(crate) const fn command_span(command: &Command) -> Span {
    match command {
        Command::Simple(c) => c.span,
        Command::Compound(c) => c.span,
        Command::Function(f) => f.span,
    }
}

const fn simple_item_span(item: &SimpleItem) -> Span {
    match item {
        SimpleItem::Assignment(a) => a.span,
        SimpleItem::Word(w) => w.span,
        SimpleItem::Redirect(r) => r.span,
    }
}
