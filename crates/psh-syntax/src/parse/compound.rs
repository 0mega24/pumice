use std::rc::Rc;

use crate::error::ErrorKind;
use crate::parse::lexer::{Op, PResult, Parser, is_name};
use crate::parse::span_of;
use crate::parse::subst::Nesting;
use crate::parse::word::{WordMode, word_from_parts};
use crate::token::{Span, TokenKind};
use crate::tree::{
    ArithmeticFor, CaseClause, CaseItem, CaseTerminator, CompoundCommand, CompoundKind, ForClause,
    FunctionDefinition, IfClause, List, LoopClause, Redirect, Test, Word, WordPart,
};

/// Reserved words that start a compound command.
pub(super) const COMPOUND_STARTS: [&str; 7] = ["{", "[[", "if", "while", "until", "for", "case"];

/// The operators of `[[ ]]` that are words and have two operands.
const BINARY_TESTS: [&str; 13] =
    ["==", "=", "!=", "=~", "-eq", "-ne", "-lt", "-le", "-gt", "-ge", "-nt", "-ot", "-ef"];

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
        let kind = if !self.posix && self.at_arithmetic(2) {
            CompoundKind::Arithmetic(self.arithmetic(2)?)
        } else if self.eat_operator(Op::LParen) {
            let list = self.compound_list()?;
            self.expect_operator(Op::RParen, "`)`")?;
            CompoundKind::Subshell(list)
        } else if self.eat_reserved("{") {
            let list = self.compound_list()?;
            self.expect_reserved("}")?;
            match self.always_list()? {
                Some(always) => CompoundKind::Always { body: list, always },
                None => CompoundKind::BraceGroup(list),
            }
        } else if self.eat_reserved("if") {
            CompoundKind::If(self.if_clause()?)
        } else if self.eat_reserved("while") {
            CompoundKind::While(self.loop_clause()?)
        } else if self.eat_reserved("until") {
            CompoundKind::Until(self.loop_clause()?)
        } else if self.eat_reserved("for") {
            self.skip_space();
            if !self.posix && self.at_arithmetic(2) {
                CompoundKind::ArithmeticFor(self.arithmetic_for()?)
            } else {
                CompoundKind::For(self.for_clause()?)
            }
        } else if self.eat_reserved("case") {
            CompoundKind::Case(self.case_clause()?)
        } else if self.eat_reserved("[[") {
            let test = self.test_list()?;
            self.expect_reserved("]]")?;
            CompoundKind::Test(test)
        } else {
            return Err(self.expected("a compound command"));
        };
        let (redirects, end) = self.compound_redirects()?;
        Ok(CompoundCommand { span: span_of(start, end), kind, redirects })
    }

    /// The redirections after a compound command and the end of the command. Apart from
    /// `compound_command` so that its frame stays small for deep nesting.
    #[inline(never)]
    fn compound_redirects(&mut self) -> PResult<(Vec<Redirect>, usize)> {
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
        Ok((redirects, end))
    }

    /// The list of zsh's `always { list }` after the `}` of a brace group, if there is one. Boxed
    /// and apart from `compound_command` so that its frame stays small for deep nesting.
    #[inline(never)]
    fn always_list(&mut self) -> PResult<Option<Box<List>>> {
        let mut buffer = [0; 8];
        self.skip_space();
        if self.posix || self.peek_short_literal(&mut buffer) != Some("always") {
            return Ok(None);
        }
        self.consume(TokenKind::Reserved, 6);
        self.expect_reserved("{")?;
        let always = self.compound_list()?;
        self.expect_reserved("}")?;
        Ok(Some(Box::new(always)))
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

    /// The part of `for ((init; condition; step)) do list; done` after `for`. As in bash, the body
    /// can also be a brace group.
    fn arithmetic_for(&mut self) -> PResult<ArithmeticFor> {
        let start = self.pos;
        let text = self.arithmetic(2)?;
        let mut nesting = Nesting::default();
        let mut parts = text.split(|c| nesting.outside(c) && c == ';').map(str::to_owned);
        let (Some(init), Some(condition), Some(step), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            let message = "expected `((init; condition; step))`".to_owned();
            return Err(self.error(ErrorKind::Unexpected, start, message));
        };
        self.eat_operator(Op::Semi);
        self.linebreak()?;
        let body = if self.eat_reserved("{") {
            let body = self.compound_list()?;
            self.expect_reserved("}")?;
            body
        } else {
            self.do_group()?
        };
        Ok(ArithmeticFor { init, condition, step, body })
    }

    /// Tests with `&&` and `||` between them.
    fn test_list(&mut self) -> PResult<Test> {
        let (mut groups, mut group) = (Vec::new(), Vec::new());
        loop {
            let before = self.pos;
            group.push(self.test_term()?);
            if self.eat_operator(Op::OrIf) {
                groups.push(std::mem::take(&mut group));
            } else if !self.eat_operator(Op::AndIf) {
                groups.push(group);
                return Ok(Test::List(groups));
            }
            self.progress(before)?;
        }
    }

    /// A `! test`, a `( test )` or a test of words, and the newlines around it.
    fn test_term(&mut self) -> PResult<Test> {
        self.linebreak()?;
        self.enter()?;
        let test = if self.eat_reserved("!") {
            Test::Not(Box::new(self.test_term()?))
        } else if self.eat_operator(Op::LParen) {
            let test = self.test_list()?;
            self.expect_operator(Op::RParen, "`)`")?;
            test
        } else {
            self.test_words()?
        };
        self.leave();
        self.linebreak()?;
        Ok(test)
    }

    fn test_words(&mut self) -> PResult<Test> {
        let mut buffer = [0; 8];
        let unary = self.peek_short_literal(&mut buffer).and_then(|text| {
            let letter = text.strip_prefix('-')?.parse().ok()?;
            "bcdefghkLnoOGprsStuvwxz".contains(letter).then_some(letter)
        });
        if let Some(letter) = unary {
            self.consume(TokenKind::Word, 2);
            return Ok(Test::Unary(letter, self.test_operand(WordMode::Unquoted)?));
        }
        let left = self.test_operand(WordMode::Unquoted)?;
        self.skip_space();
        let text = self.peek_short_literal(&mut buffer);
        let op = match self.peek_operator() {
            Some(Op::Less) => Some("<"),
            Some(Op::Great) => Some(">"),
            _ => BINARY_TESTS.into_iter().find(|op| text == Some(*op)),
        };
        let Some(op) = op else { return Ok(Test::Word(left)) };
        self.consume(if op.len() > 1 { TokenKind::Word } else { TokenKind::Operator }, op.len());
        let mode = if op == "=~" { WordMode::Regex } else { WordMode::Unquoted };
        Ok(Test::Binary(left, op, self.test_operand(mode)?))
    }

    fn test_operand(&mut self, mode: WordMode) -> PResult<Word> {
        self.skip_space();
        let start = self.pos;
        if self.peek_reserved() != Some("]]") {
            let parts = self.word_parts(mode)?;
            if !parts.is_empty() {
                return Ok(word_from_parts(start, parts));
            }
        }
        Err(self.expected("an operand"))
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
        } else if self.eat_operator(Op::DSemiAnd) {
            Some(CaseTerminator::Continue)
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

    /// The definition of the function `word`, after the `function` that starts at `keyword` or
    /// with no keyword. With it the `()` is optional, and a `(` before other text starts the body.
    pub(super) fn function_definition(
        &mut self,
        word: Option<Word>,
        keyword: Option<usize>,
    ) -> PResult<FunctionDefinition> {
        let (name, name_span) = self.name(word, "function name", true)?;
        self.skip_space();
        let mut ahead = self.cooked().filter(|c| !matches!(c, ' ' | '\t'));
        if keyword.is_none() || (ahead.next(), ahead.next()) == (Some('('), Some(')')) {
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
            span: span_of(keyword.unwrap_or(name_span.start), body.span.end),
            keyword: keyword.is_some(),
            name,
            name_span,
            body: Rc::new(body),
        })
    }
}
