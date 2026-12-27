use std::rc::Rc;

use crate::parse::lexer::{PResult, Parser, Stop};
use crate::parse::word::Literal;
use crate::token::{Span, TokenKind};
use crate::tree::{
    Assignment, AssignmentValue, CaseClause, Command, CompoundCommand, CompoundKind, ForClause,
    HereDoc, IfClause, List, LoopClause, Modifier, Pipeline, Redirect, RedirectKind, SimpleItem,
    Subscript, Test, Word, WordPart,
};

/// A here-document whose body has not been read yet.
#[derive(Debug)]
struct Pending {
    order: usize,
    delimiter: String,
    quoted: bool,
    strip_tabs: bool,
}

type Bodies = std::vec::IntoIter<(usize, Span, Vec<WordPart>)>;

/// Here-documents between their operator and the end of their body.
#[derive(Debug, Default)]
pub(crate) struct HereDocs {
    pending: Vec<Pending>,
    bodies: Vec<(usize, Span, Vec<WordPart>)>,
    count: usize,
}

/// The here-documents that wait outside a command substitution while it is parsed.
#[derive(Debug)]
pub(crate) struct Outer(Vec<Pending>);

impl Word {
    /// The text after quote removal. An expansion stays as written in `src`, the source of the
    /// word (XCU 2.7.4).
    #[must_use]
    pub fn unquoted(&self, src: &str) -> String {
        let mut text = String::new();
        delimiter_text(src, &self.parts, &mut text);
        text
    }
}

fn delimiter_text(src: &str, parts: &[WordPart], out: &mut String) {
    for part in parts {
        match part {
            WordPart::Literal(_, text)
            | WordPart::SingleQuoted(_, text)
            | WordPart::DollarSingleQuoted(_, text) => out.push_str(text),
            WordPart::Escaped(_, c) => out.push(*c),
            WordPart::DoubleQuoted(_, inner) => delimiter_text(src, inner, out),
            other @ (WordPart::Parameter(_)
            | WordPart::CommandSubstitution(..)
            | WordPart::ProcessSubstitution(..)
            | WordPart::Backquoted(_)
            | WordPart::Arithmetic(..)) => {
                let span = other.span();
                out.push_str(src.get(span.start..span.end).unwrap_or(""));
            }
        }
    }
}

/// True when the line continues on the next line: it ends in an odd number of backslashes.
fn continues(line: &str) -> bool {
    line.bytes().rev().take_while(|b| *b == b'\\').count() % 2 == 1
}

/// Joins literal parts that are next to each other, for example the lines around removed tabs.
fn merge_literals(parts: Vec<WordPart>) -> Vec<WordPart> {
    let mut merged: Vec<WordPart> = Vec::new();
    for part in parts {
        if let (Some(WordPart::Literal(span, text)), WordPart::Literal(next, more)) =
            (merged.last_mut(), &part)
        {
            span.end = next.end;
            text.push_str(more);
        } else {
            merged.push(part);
        }
    }
    merged
}

impl Parser<'_> {
    /// The here-document for `<<` or `<<-` and its delimiter word. The body is read after the
    /// next newline token (XCU 2.7.4).
    pub(crate) fn here_doc(&mut self, word: &Word, strip_tabs: bool) -> HereDoc {
        let delimiter = word.unquoted(self.src);
        let quoted = word.parts.iter().any(|part| {
            matches!(
                part,
                WordPart::Escaped(..)
                    | WordPart::SingleQuoted(..)
                    | WordPart::DollarSingleQuoted(..)
                    | WordPart::DoubleQuoted(..)
            )
        });
        self.here_docs.count += 1;
        self.here_docs.pending.push(Pending {
            order: self.here_docs.count,
            delimiter: delimiter.clone(),
            quoted,
            strip_tabs,
        });
        HereDoc {
            delimiter_span: word.span,
            delimiter,
            quoted,
            strip_tabs,
            body_span: Span::default(),
            body: Vec::new(),
        }
    }

    /// Reads the bodies of the pending here-documents. The position is after a newline token.
    pub(crate) fn read_here_doc_bodies(&mut self) -> PResult<()> {
        while !self.here_docs.pending.is_empty() {
            let pending = self.here_docs.pending.remove(0);
            self.read_here_doc_body(&pending)?;
        }
        Ok(())
    }

    fn read_here_doc_body(&mut self, pending: &Pending) -> PResult<()> {
        let start = self.pos;
        let mut continued = false;
        loop {
            let line_start = self.pos;
            let line = self.rest().split_inclusive('\n').next().unwrap_or("");
            if line.is_empty() {
                self.push_token(TokenKind::HereDocBody, start, self.pos);
                return Err(self.unclosed(start, "here-document has no end line"));
            }
            for _ in line.chars() {
                self.bump();
            }
            self.progress(line_start)?;
            let text = line.strip_suffix('\n').unwrap_or(line);
            let text =
                if pending.strip_tabs && !continued { text.trim_start_matches('\t') } else { text };
            if !continued && text == pending.delimiter {
                return self.finish_here_doc_body(pending, start, line_start);
            }
            continued = !pending.quoted && line.ends_with('\n') && continues(text);
        }
    }

    /// The body lines are `start..end`; the end line is from `end` to the position.
    fn finish_here_doc_body(&mut self, pending: &Pending, start: usize, end: usize) -> PResult<()> {
        let end_line = self.pos;
        let parts = if pending.quoted {
            Ok(self.quoted_body(start, end, pending.strip_tabs))
        } else {
            self.unquoted_body(start, end, pending.strip_tabs)
        };
        let Ok(parts) = parts else {
            // The newline of the end line is left to the error recovery, which reads the bodies
            // that still wait for it.
            let ends_in_newline = self.src.get(..end_line).is_some_and(|s| s.ends_with('\n'));
            let newline = end_line - usize::from(ends_in_newline);
            self.push_token(TokenKind::HereDocEnd, end, newline);
            self.pos = newline;
            return Err(Stop);
        };
        self.push_token(TokenKind::HereDocEnd, end, end_line);
        self.here_docs.bodies.push((pending.order, Span::new(start, end_line), parts));
        Ok(())
    }

    /// A quoted body is one literal (XCU 2.7.4).
    fn quoted_body(&mut self, start: usize, end: usize, strip_tabs: bool) -> Vec<WordPart> {
        self.push_token(TokenKind::HereDocBody, start, end);
        let raw = self.src.get(start..end).unwrap_or("");
        if raw.is_empty() {
            return Vec::new();
        }
        let text = if strip_tabs {
            raw.split_inclusive('\n').map(|line| line.trim_start_matches('\t')).collect()
        } else {
            raw.to_owned()
        };
        vec![WordPart::Literal(Span::new(start, end), text)]
    }

    /// An unquoted body is like a double-quoted text, but `"` is literal (XCU 2.7.4). A second
    /// parser over the body lines reads it, so that its spans are offsets into the source.
    fn unquoted_body(
        &mut self,
        start: usize,
        end: usize,
        strip_tabs: bool,
    ) -> PResult<Vec<WordPart>> {
        let mut body = Parser::new(self.src.get(..end).unwrap_or(""), start);
        body.eof_incomplete = false;
        body.depth = self.depth;
        body.posix = self.posix;
        let result = body.body_parts(strip_tabs);
        self.tokens.append(&mut body.tokens);
        self.errors.append(&mut body.errors);
        result
    }

    /// The parts of body text up to the end of the source.
    pub(crate) fn body_parts(&mut self, strip_tabs: bool) -> PResult<Vec<WordPart>> {
        let mut parts = Vec::new();
        let mut literal = Literal::default();
        let mut line_start = true;
        loop {
            if line_start && strip_tabs {
                literal.flush(self, &mut parts);
                let tabs_start = self.pos;
                while matches!(self.peek_raw(), Some('\t')) {
                    self.bump();
                }
                self.push_token(TokenKind::HereDocBody, tabs_start, self.pos);
            }
            line_start = false;
            self.skip_continuations();
            let before = self.pos;
            let Some(c) = self.peek_raw() else { break };
            let special = match c {
                '\\' => self.rest().chars().nth(1).is_some_and(|n| matches!(n, '$' | '`' | '\\')),
                '$' => self.peek_dollar(true).is_some(),
                '`' => true,
                _ => false,
            };
            if !special {
                line_start = c == '\n';
                literal.push(self, TokenKind::HereDocBody);
                self.progress(before)?;
                continue;
            }
            literal.flush(self, &mut parts);
            parts.push(match c {
                '\\' => self.escape(),
                '`' => self.backquoted(true)?,
                _ => self.dollar(true)?,
            });
            self.progress(before)?;
        }
        literal.flush(self, &mut parts);
        let mut parts = merge_literals(parts);
        self.fill_parts(&mut parts)?;
        Ok(parts)
    }

    /// Fails when a here-document still waits for its body at the end of input.
    pub(crate) fn finish_here_docs(&mut self) -> PResult<()> {
        if self.here_docs.pending.is_empty() {
            return Ok(());
        }
        Err(self.unclosed(self.pos, "here-document has no body"))
    }

    /// Moves the bodies that were read into the here-documents of `list`, in source order.
    pub(crate) fn fill_here_docs(&mut self, list: &mut List) {
        let mut bodies = self.take_bodies();
        fill_list(list, &mut bodies);
    }

    /// Fills the here-documents of command substitutions in body parts, which are read by a
    /// parser of their own.
    fn fill_parts(&mut self, parts: &mut [WordPart]) -> PResult<()> {
        self.finish_here_docs()?;
        let mut bodies = self.take_bodies();
        fill_word_parts(parts, &mut bodies);
        Ok(())
    }

    /// The bodies in the source order of their operators. A body in `$(..)` can be read before
    /// the body of an earlier operator outside it.
    fn take_bodies(&mut self) -> Bodies {
        let mut bodies = std::mem::take(&mut self.here_docs.bodies);
        bodies.sort_by_key(|(order, ..)| *order);
        bodies.into_iter()
    }

    /// Takes the here-documents that wait outside a command substitution: a newline inside it
    /// reads only the bodies of its own operators.
    pub(crate) fn enter_substitution(&mut self) -> Outer {
        Outer(std::mem::take(&mut self.here_docs.pending))
    }

    /// Puts back the here-documents of [`Self::enter_substitution`], before those that still
    /// wait from inside the substitution.
    pub(crate) fn leave_substitution(&mut self, outer: Outer) {
        let inner = std::mem::replace(&mut self.here_docs.pending, outer.0);
        self.here_docs.pending.extend(inner);
    }

    /// Forgets the here-documents of a command that had a syntax error.
    pub(crate) fn drop_here_docs(&mut self) {
        self.here_docs.pending.clear();
        self.here_docs.bodies.clear();
    }
}

fn fill_list(list: &mut List, bodies: &mut Bodies) {
    for item in &mut list.items {
        fill_pipeline(&mut item.and_or.first, bodies);
        for (_, pipeline) in &mut item.and_or.rest {
            fill_pipeline(pipeline, bodies);
        }
    }
}

fn fill_pipeline(pipeline: &mut Pipeline, bodies: &mut Bodies) {
    for command in &mut pipeline.commands {
        match command {
            Command::Simple(simple) => {
                for item in &mut simple.items {
                    match item {
                        SimpleItem::Assignment(a) => fill_assignment(a, bodies),
                        SimpleItem::Word(w) => fill_word(w, bodies),
                        SimpleItem::Redirect(r) => fill_redirect(r, bodies),
                    }
                }
            }
            Command::Compound(compound) => fill_compound(compound, bodies),
            Command::Function(function) => fill_compound(Rc::make_mut(&mut function.body), bodies),
        }
    }
}

fn fill_compound(compound: &mut CompoundCommand, bodies: &mut Bodies) {
    match &mut compound.kind {
        CompoundKind::BraceGroup(list) | CompoundKind::Subshell(list) => fill_list(list, bodies),
        CompoundKind::Always { body, always } => {
            fill_list(body, bodies);
            fill_list(always, bodies);
        }
        CompoundKind::For(ForClause { words, body, .. }) => {
            for word in words.iter_mut().flatten() {
                fill_word(word, bodies);
            }
            fill_list(body, bodies);
        }
        CompoundKind::Case(CaseClause { subject, items }) => {
            fill_word(subject, bodies);
            for item in items {
                for pattern in &mut item.patterns {
                    fill_word(pattern, bodies);
                }
                if let Some(body) = &mut item.body {
                    fill_list(body, bodies);
                }
            }
        }
        CompoundKind::If(IfClause { condition, then_body, elifs, else_body }) => {
            fill_list(condition, bodies);
            fill_list(then_body, bodies);
            for (elif_condition, elif_body) in elifs {
                fill_list(elif_condition, bodies);
                fill_list(elif_body, bodies);
            }
            if let Some(body) = else_body {
                fill_list(body, bodies);
            }
        }
        CompoundKind::While(LoopClause { condition, body })
        | CompoundKind::Until(LoopClause { condition, body }) => {
            fill_list(condition, bodies);
            fill_list(body, bodies);
        }
        CompoundKind::Arithmetic(_) => {}
        CompoundKind::ArithmeticFor(clause) => fill_list(&mut clause.body, bodies),
        CompoundKind::Test(test) => fill_test(test, bodies),
    }
    for redirect in &mut compound.redirects {
        fill_redirect(redirect, bodies);
    }
}

fn fill_test(test: &mut Test, bodies: &mut Bodies) {
    match test {
        Test::List(groups) => groups.iter_mut().flatten().for_each(|t| fill_test(t, bodies)),
        Test::Not(inner) => fill_test(inner, bodies),
        Test::Word(word) | Test::Unary(_, word) => fill_word(word, bodies),
        Test::Binary(left, _, right) => {
            fill_word(left, bodies);
            fill_word(right, bodies);
        }
    }
}

fn fill_redirect(redirect: &mut Redirect, bodies: &mut Bodies) {
    match &mut redirect.kind {
        RedirectKind::File(_, target) | RedirectKind::HereString(target) => {
            fill_word(target, bodies);
        }
        RedirectKind::HereDoc(here_doc) => {
            if let Some((_, span, parts)) = bodies.next() {
                here_doc.body_span = span;
                here_doc.body = parts;
            }
        }
    }
}

fn fill_word(word: &mut Word, bodies: &mut Bodies) {
    fill_word_parts(&mut word.parts, bodies);
}

fn fill_assignment(assignment: &mut Assignment, bodies: &mut Bodies) {
    if let Some(word) = &mut assignment.subscript {
        fill_word(word, bodies);
    }
    match &mut assignment.value {
        AssignmentValue::Word(word) => fill_word(word, bodies),
        AssignmentValue::Array(items) => {
            for item in items {
                for word in item.key.iter_mut().chain([&mut item.value]) {
                    fill_word(word, bodies);
                }
            }
        }
    }
}

/// Walks into `$(..)` programs, double quotes and `${..}` words. A backquote program is a
/// separate parse and has its bodies already.
fn fill_word_parts(parts: &mut [WordPart], bodies: &mut Bodies) {
    for part in parts {
        match part {
            WordPart::CommandSubstitution(_, program)
            | WordPart::ProcessSubstitution(_, _, program) => {
                for list in &mut Rc::make_mut(program).commands {
                    fill_list(list, bodies);
                }
            }
            WordPart::DoubleQuoted(_, inner) => fill_word_parts(inner, bodies),
            WordPart::Parameter(parameter) => {
                let parameter = Rc::make_mut(parameter);
                if let Some(Subscript::Word(word)) = &mut parameter.subscript {
                    fill_word(word, bodies);
                }
                let words = match &mut parameter.modifier {
                    Modifier::Op { word, .. } | Modifier::Case { pattern: word, .. } => {
                        [Some(word), None]
                    }
                    Modifier::Replace { pattern, text, .. } => [Some(pattern), Some(text)],
                    Modifier::Slice { offset, length } => [Some(offset), length.as_mut()],
                    Modifier::Plain
                    | Modifier::Length
                    | Modifier::Keys
                    | Modifier::IsSet
                    | Modifier::Transform(_) => [None, None],
                };
                words.into_iter().flatten().for_each(|word| fill_word(word, bodies));
            }
            WordPart::Literal(..)
            | WordPart::Escaped(..)
            | WordPart::SingleQuoted(..)
            | WordPart::DollarSingleQuoted(..)
            | WordPart::Backquoted(_)
            | WordPart::Arithmetic(..) => {}
        }
    }
}
