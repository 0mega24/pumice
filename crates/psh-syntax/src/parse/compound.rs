use crate::error::ErrorKind;
use crate::parse::lexer::{Op, PResult, Parser, is_name};
use crate::parse::span_of;
use crate::token::Span;
use crate::tree::{
    CaseClause, CaseItem, CaseTerminator, CompoundCommand, CompoundKind, ForClause,
    FunctionDefinition, IfClause, List, LoopClause, Word, WordPart,
};

/// Reserved words that start a compound command.
pub(super) const COMPOUND_STARTS: [&str; 6] = ["{", "if", "while", "until", "for", "case"];

fn literal_text(word: &Word) -> Option<&str> {
    match word.parts.as_slice() {
        [WordPart::Literal(_, text)] => Some(text),
        _ => None,
    }
}

impl Parser<'_> {
    /// A compound command at the position and the redirections after it.
    pub(super) fn compound_command(&mut self) -> PResult<CompoundCommand> {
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
        Ok(CompoundCommand { span: span_of(start, end), kind, redirects })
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
        let else_body = if self.eat_reserved("else") { Some(self.compound_list()?) } else { None };
        self.expect_reserved("fi")?;
        Ok(IfClause { condition, then_body, elifs, else_body })
    }

    fn loop_clause(&mut self) -> PResult<LoopClause> {
        let condition = self.compound_list()?;
        let body = self.do_group()?;
        Ok(LoopClause { condition, body })
    }

    fn do_group(&mut self) -> PResult<List> {
        self.alias_word(false, &["do"])?;
        self.expect_reserved("do")?;
        let body = self.compound_list()?;
        self.expect_reserved("done")?;
        Ok(body)
    }

    /// A name for `for` or a function definition (XCU 2.10.2 rules 5 and 8), or with `any` another
    /// text that is not quoted.
    fn name(&mut self, word: Option<Word>, what: &str, any: bool) -> PResult<(String, Span)> {
        let Some(word) = word else {
            return Err(self.expected(what));
        };
        match literal_text(&word) {
            Some(text) if any || is_name(text) => Ok((text.to_owned(), word.span)),
            _ => Err(self.error(ErrorKind::Unexpected, word.span.start, format!("invalid {what}"))),
        }
    }

    fn for_clause(&mut self) -> PResult<ForClause> {
        self.alias_word(false, &[])?;
        let word = self.word()?;
        let (name, name_span) = self.name(word, "loop variable name", false)?;
        let words = if self.eat_operator(Op::Semi) {
            None
        } else {
            self.linebreak()?;
            self.alias_word(false, &["in", "do"])?;
            if self.eat_reserved("in") {
                let mut words = Vec::new();
                loop {
                    self.alias_word(false, &[])?;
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
        Ok(ForClause { name, name_span, words, body })
    }

    fn case_clause(&mut self) -> PResult<CaseClause> {
        self.alias_word(false, &[])?;
        let Some(subject) = self.word()? else {
            return Err(self.expected("a word"));
        };
        self.linebreak()?;
        self.alias_word(false, &["in"])?;
        self.expect_reserved("in")?;
        let mut items = Vec::new();
        loop {
            self.linebreak()?;
            let before = self.pos;
            self.alias_word(false, &["esac"])?;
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
        self.eat_operator(Op::LParen);
        let mut patterns = Vec::new();
        loop {
            self.alias_word(false, &[])?;
            let before = self.pos;
            let Some(word) = self.word()? else {
                return Err(self.expected("a pattern"));
            };
            patterns.push(word);
            self.progress(before)?;
            self.alias_word(false, &[])?;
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
        Ok(CaseItem { span: span_of(start, end), patterns, body, terminator })
    }

    /// The definition of the function `word`, after the `keyword` `function` (0008) or with no
    /// keyword. With it the `()` is optional, and a `(` before other text starts the body.
    pub(super) fn function_definition(
        &mut self,
        start: usize,
        word: Option<Word>,
        keyword: bool,
    ) -> PResult<FunctionDefinition> {
        let (name, name_span) = self.name(word, "function name", keyword)?;
        self.skip_space();
        let mut ahead = self.cooked().filter(|c| !matches!(c, ' ' | '\t'));
        if !keyword || (ahead.next(), ahead.next()) == (Some('('), Some(')')) {
            self.expect_operator(Op::LParen, "`(`")?;
            self.alias_word(false, &[])?;
            self.expect_operator(Op::RParen, "`)`")?;
        }
        self.alias_word(false, &[])?;
        self.linebreak()?;
        let compound = self.peek_reserved().is_some_and(|w| COMPOUND_STARTS.contains(&w))
            || self.peek_operator() == Some(Op::LParen);
        if !compound {
            return Err(self.expected("a compound command"));
        }
        self.enter()?;
        let body = self.compound_command()?;
        self.leave();
        Ok(FunctionDefinition {
            span: span_of(start, body.span.end),
            keyword,
            name,
            name_span,
            body: Box::new(body),
        })
    }
}
