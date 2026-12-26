use std::rc::Rc;

use crate::error::ErrorKind;
use crate::parse::lexer::{PResult, Parser, is_name};
use crate::parse::word::{WordMode, word_from_parts};
use crate::token::{Span, TokenKind};
use crate::tree::{
    Modifier, ParamFlag, ParamOp, Parameter, ReplacePlace, Subscript, Word, WordPart,
};
use crate::{is_name_char, is_name_start};

impl Parser<'_> {
    /// `$name`, `$1` or a special parameter such as `$@` (XCU 2.6.2). A digit after `$` is one
    /// positional parameter: `$10` is `$1` and then `0`.
    pub(crate) fn simple_parameter(&mut self) -> WordPart {
        self.skip_continuations();
        let start = self.pos;
        self.open(TokenKind::Parameter);
        self.bump();
        self.skip_continuations();
        let mut name = String::new();
        if let Some(c) = self.bump() {
            name.push(c);
            if is_name_start(c) {
                let rest = self.cooked().take_while(|n| is_name_char(*n)).count();
                for _ in 0..rest {
                    self.skip_continuations();
                    if let Some(n) = self.bump() {
                        name.push(n);
                    }
                }
            }
        }
        self.close();
        WordPart::Parameter(Rc::new(Parameter {
            span: Span::new(start, self.pos),
            name,
            subscript: None,
            indirect: false,
            modifier: Modifier::Plain,
            flags: None,
        }))
    }

    /// `${..}` in all its forms (XCU 2.6.2).
    pub(crate) fn braced_parameter(&mut self, in_double_quotes: bool) -> PResult<WordPart> {
        self.skip_continuations();
        let start = self.pos;
        self.consume(TokenKind::Parameter, 2);
        self.enter()?;
        let flags = self.param_flags()?;
        let is_set =
            self.cooked().next() == Some('+') && self.cooked().nth(1).is_some_and(is_name_start);
        if is_set {
            self.consume(TokenKind::Parameter, 1);
        }
        let length = self.is_length_form();
        let keys = self.is_keys_form();
        let indirect = !keys && self.is_indirect_form();
        if length || keys || indirect {
            self.consume(TokenKind::Parameter, 1);
        }
        let name = self.parameter_name();
        // zsh: `${(flags):-text}` has flags and no name.
        if name.is_empty() && flags.is_none() {
            return Err(self.expected("a parameter name"));
        }
        let subscript = if is_name(&name) { self.parameter_subscript()? } else { None };
        let modifier = match (length, keys) {
            _ if is_set => Modifier::IsSet,
            (true, _) => Modifier::Length,
            (_, true) => Modifier::Keys,
            _ => self.modifier(in_double_quotes)?,
        };
        if self.cooked().next() != Some('}') {
            return Err(self.expected("`}`"));
        }
        self.consume(TokenKind::Parameter, 1);
        self.leave();
        let span = Span::new(start, self.pos);
        let part = Parameter { span, name, subscript, indirect, modifier, flags };
        Ok(WordPart::Parameter(Rc::new(part)))
    }

    /// The `(flags)` after `${` (zsh); none when there is no `(`.
    fn param_flags(&mut self) -> PResult<Option<Vec<ParamFlag>>> {
        let mut flags = Vec::new();
        if self.cooked().next() != Some('(') {
            return Ok(None);
        }
        self.consume(TokenKind::Parameter, 1);
        loop {
            let Some(c) = self.cooked().next() else {
                return Err(self.expected("`)`"));
            };
            self.consume(TokenKind::Parameter, 1);
            flags.push(match c {
                ')' => return Ok(Some(flags)),
                'j' => ParamFlag::Join(self.flag_argument()?),
                's' => ParamFlag::Split(self.flag_argument()?),
                'f' => ParamFlag::Split("\n".to_owned()),
                'F' => ParamFlag::Join("\n".to_owned()),
                'U' => ParamFlag::Upper,
                'L' => ParamFlag::Lower,
                'k' => ParamFlag::Keys,
                'v' => ParamFlag::Values,
                '@' => ParamFlag::Each,
                'q' => ParamFlag::Quote,
                'Q' => ParamFlag::Unquote,
                _ => ParamFlag::Unknown(c),
            });
        }
    }

    /// The text after `j` or `s`: any character `d`, then text up to the next `d`; for `(`, `[`,
    /// `{` or `<` up to the matching closing character.
    fn flag_argument(&mut self) -> PResult<String> {
        let Some(open) = self.cooked().next() else {
            return Err(self.expected("a delimiter"));
        };
        self.consume(TokenKind::Parameter, 1);
        let close = match open {
            '(' => ')',
            '[' => ']',
            '{' => '}',
            '<' => '>',
            other => other,
        };
        let text: String = self.cooked().take_while(|c| *c != close).collect();
        self.consume(TokenKind::Parameter, text.chars().count());
        if self.cooked().next() != Some(close) {
            return Err(self.expected(&format!("`{close}`")));
        }
        self.consume(TokenKind::Parameter, 1);
        Ok(text)
    }

    /// The `[..]` after the name in `${..}`, if one is there.
    fn parameter_subscript(&mut self) -> PResult<Option<Subscript>> {
        if self.cooked().next() != Some('[') {
            return Ok(None);
        }
        self.consume(TokenKind::Parameter, 1);
        let ahead: String = self.cooked().take(2).collect();
        let (subscript, rest) = match ahead.as_str() {
            "@]" => (Subscript::At, 2),
            "*]" => (Subscript::Star, 2),
            _ => (Subscript::Word(self.subscript()?), 1),
        };
        self.consume(TokenKind::Parameter, rest);
        Ok(Some(subscript))
    }

    /// The text of a subscript up to its `]`, which is left unconsumed.
    pub(crate) fn subscript(&mut self) -> PResult<Word> {
        let start = self.pos;
        let parts = self.word_parts(WordMode::Subscript)?;
        if parts.is_empty() || self.peek_raw() != Some(']') {
            return Err(self.expected("a subscript and `]`"));
        }
        Ok(word_from_parts(start, parts))
    }

    /// True for `${!name[@]}` and `${!name[*]}`.
    fn is_keys_form(&self) -> bool {
        let mut ahead = self.cooked();
        if ahead.next() != Some('!') {
            return false;
        }
        let rest = ahead.skip_while(|c| is_name_char(*c));
        matches!(rest.take(4).collect::<String>().as_str(), "[@]}" | "[*]}")
    }

    /// True for `${!name..}`. Before another character the `!` is the parameter (XCU 2.5.2).
    fn is_indirect_form(&self) -> bool {
        let mut ahead = self.cooked();
        ahead.next() == Some('!') && ahead.next().is_some_and(is_name_char)
    }

    /// True when the `#` after `${` asks for a length. `${#}` is the parameter `#`. A `#` and a
    /// special parameter character before `}` is a length (`${##}`, `${#-}`); before more text
    /// the `#` is the parameter and the next character starts an operator (`${#-x}`, `${#:-x}`).
    fn is_length_form(&self) -> bool {
        let mut ahead = self.cooked();
        if ahead.next() != Some('#') {
            return false;
        }
        match ahead.next() {
            Some(c) if is_name_char(c) => true,
            Some('@' | '*' | '#' | '?' | '-' | '$' | '!') => ahead.next() == Some('}'),
            _ => false,
        }
    }

    /// The name in `${..}`: a variable name, digits, or one special parameter character.
    fn parameter_name(&mut self) -> String {
        let ahead: String = self.cooked().take_while(|c| is_name_char(*c)).collect();
        let name = if is_name(&ahead)
            || ahead.chars().all(|c| c.is_ascii_digit()) && !ahead.is_empty()
        {
            ahead
        } else if let Some(c) =
            self.cooked().next().filter(|c| matches!(c, '@' | '*' | '#' | '?' | '-' | '$' | '!'))
        {
            c.to_string()
        } else if !self.posix && self.cooked().next() == Some('.') {
            // ksh: `${.sh.file}`, a name that psh never sets: `.name` and more `.name` parts.
            let dotted: String =
                self.cooked().take_while(|c| is_name_char(*c) || *c == '.').collect();
            let parts = dotted.split('.').skip(1);
            if parts.clone().all(is_name) { dotted } else { String::new() }
        } else {
            String::new()
        };
        if !name.is_empty() {
            self.consume(TokenKind::Parameter, name.chars().count());
        }
        name
    }

    fn modifier(&mut self, in_double_quotes: bool) -> PResult<Modifier> {
        let ahead: String = self.cooked().take(2).collect();
        let (op, colon, count) = match ahead.as_str() {
            s if s.starts_with('}') => return Ok(Modifier::Plain),
            ":-" => (ParamOp::Default, true, 2),
            ":=" => (ParamOp::Assign, true, 2),
            ":?" => (ParamOp::Error, true, 2),
            ":+" => (ParamOp::Alternative, true, 2),
            "%%" => (ParamOp::LargestSuffix, false, 2),
            "##" => (ParamOp::LargestPrefix, false, 2),
            s if s.starts_with(['^', ',']) => {
                let (upper, all) = (s.starts_with('^'), matches!(s, "^^" | ",,"));
                self.consume(TokenKind::Parameter, 1 + usize::from(all));
                let pattern = self.modifier_word(WordMode::Brace)?;
                return Ok(Modifier::Case { upper, all, pattern });
            }
            s if s.starts_with('@') => {
                let Some(op) = ahead.chars().nth(1).filter(char::is_ascii_alphabetic) else {
                    return Err(self.expected("a transformation after `@`"));
                };
                self.consume(TokenKind::Parameter, 2);
                return Ok(Modifier::Transform(op));
            }
            s if s.starts_with('/') => return self.replacement(),
            s if s.starts_with('-') => (ParamOp::Default, false, 1),
            s if s.starts_with('=') => (ParamOp::Assign, false, 1),
            s if s.starts_with('?') => (ParamOp::Error, false, 1),
            s if s.starts_with('+') => (ParamOp::Alternative, false, 1),
            s if s.starts_with('%') => (ParamOp::SmallestSuffix, false, 1),
            s if s.starts_with('#') => (ParamOp::SmallestPrefix, false, 1),
            s if s.starts_with(':') => {
                self.consume(TokenKind::Parameter, 1);
                if !matches!(self.cooked().next(), None | Some('}')) {
                    return self.slice();
                }
                let message = "expected an offset, `-`, `=`, `?` or `+` after `:`".to_owned();
                // Not `expected`: it skips a `#` as the start of a comment.
                return Err(if self.peek_raw().is_none() {
                    self.unclosed(self.pos, &message)
                } else {
                    self.error(ErrorKind::Unexpected, self.pos, message)
                });
            }
            _ => return Err(self.expected("`}` or a parameter operator")),
        };
        self.consume(TokenKind::Parameter, count);
        let mode = match (in_double_quotes, op.is_pattern()) {
            (false, _) => WordMode::Brace,
            (true, false) => WordMode::QuotedBrace,
            (true, true) => WordMode::QuotedPatternBrace,
        };
        Ok(Modifier::Op { op, colon, word: self.modifier_word(mode)? })
    }

    fn modifier_word(&mut self, mode: WordMode) -> PResult<Word> {
        self.skip_continuations();
        let start = self.pos;
        let parts = self.word_parts(mode)?;
        Ok(word_from_parts(start, parts))
    }

    /// The operator `/` and its words. They are read as outside double quotes, as in bash.
    fn replacement(&mut self) -> PResult<Modifier> {
        let (place, count) = match self.cooked().nth(1) {
            Some('/') => (ReplacePlace::All, 2),
            Some('#') => (ReplacePlace::Start, 2),
            Some('%') => (ReplacePlace::End, 2),
            _ => (ReplacePlace::First, 1),
        };
        self.consume(TokenKind::Parameter, count);
        // A `/` that starts the pattern of `//` is part of it.
        let empty = place != ReplacePlace::All && self.cooked().next() == Some('/');
        let pattern =
            if empty { Word::default() } else { self.modifier_word(WordMode::ReplacePattern)? };
        let mut text = Word::default();
        if self.cooked().next() == Some('/') {
            self.consume(TokenKind::Parameter, 1);
            text = self.modifier_word(WordMode::Brace)?;
        }
        Ok(Modifier::Replace { place, pattern, text })
    }

    /// The offset and the length of a slice, after its `:`.
    fn slice(&mut self) -> PResult<Modifier> {
        let offset = self.modifier_word(WordMode::Slice)?;
        let mut length = None;
        if self.cooked().next() == Some(':') {
            self.consume(TokenKind::Parameter, 1);
            length = Some(self.modifier_word(WordMode::Slice)?);
        }
        Ok(Modifier::Slice { offset, length })
    }
}
