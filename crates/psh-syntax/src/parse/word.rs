use crate::error::ErrorKind;
use crate::parse::lexer::{PResult, Parser, is_delimiter};
use crate::token::{Span, TokenKind};
use crate::tree::{Word, WordPart};

/// Where a word is and so which characters end it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WordMode {
    /// A word of a command: blanks, newlines and operator characters end it.
    Unquoted,

    /// The first word of a command: as [`Self::Unquoted`], but an empty `X()`, also with blanks in
    /// it, is the name of a function and not an extended pattern.
    Command,

    /// The word of a `${..}` operator outside double quotes: `}` ends it.
    Brace,

    /// The word of a `${..}` operator inside double quotes: `}` ends it.
    QuotedBrace,

    /// The pattern of `%` or `#` inside double quotes. Like [`Self::QuotedBrace`], but single
    /// quotes quote (XCU 2.6.2).
    QuotedPatternBrace,

    /// The pattern of `/`: `}` ends it, and a `/` that is not its first character.
    ReplacePattern,

    /// An operand of a slice: `}` ends it, and a `:` that is not in parentheses or after a `?`.
    Slice,

    /// A subscript: the `]` that closes it ends it.
    Subscript,

    /// The right side of `=~`: as [`Self::Unquoted`], but `|` and what is in parentheses, also
    /// blanks and operators, belong to it.
    Regex,

    /// The text of `compgen -W`: nothing ends it.
    List,
}

impl WordMode {
    const fn in_double_quotes(self) -> bool {
        matches!(self, Self::QuotedBrace | Self::QuotedPatternBrace)
    }
}

impl WordPart {
    pub(crate) const fn span(&self) -> Span {
        match self {
            Self::Literal(span, _)
            | Self::Escaped(span, _)
            | Self::SingleQuoted(span, _)
            | Self::DollarSingleQuoted(span, _)
            | Self::DoubleQuoted(span, _)
            | Self::CommandSubstitution(span, _)
            | Self::ProcessSubstitution(span, ..)
            | Self::Arithmetic(span, _) => *span,
            Self::Parameter(p) => p.span,
            Self::Backquoted(b) => b.span,
        }
    }
}

/// Literal text that grows one character at a time until another part starts.
#[derive(Debug, Default)]
pub(crate) struct Literal {
    start: usize,
    end: usize,
    text: String,
}

impl Literal {
    pub(crate) fn push(&mut self, parser: &mut Parser<'_>, kind: TokenKind) {
        if self.text.is_empty() {
            self.start = parser.pos;
            parser.open(kind);
        }
        if let Some(c) = parser.bump() {
            self.text.push(c);
        }
        self.end = parser.pos;
    }

    /// Moves the text into `parts` as a literal part.
    pub(crate) fn flush(&mut self, parser: &mut Parser<'_>, parts: &mut Vec<WordPart>) {
        if !self.text.is_empty() {
            parser.close();
            let text = std::mem::take(&mut self.text);
            parts.push(WordPart::Literal(Span::new(self.start, self.end), text));
        }
    }
}

/// What `(` starts in a word: a qualifier with its length, or one that the input ends in.
enum Qualifier {
    Closed(usize),
    Open,
}

/// True when the unquoted text before a `(` has a pattern character: in the `text` that is still
/// open, or in a literal of an earlier `parts` (`*""(.)`).
fn has_pattern(text: &str, parts: &[WordPart]) -> bool {
    let pattern = |t: &str| t.contains(['*', '?', ']']);
    pattern(text) || parts.iter().any(|p| matches!(p, WordPart::Literal(_, t) if pattern(t)))
}

/// The length in characters of the glob qualifier `(..)` that starts `rest`, when the unquoted
/// word has an unquoted pattern character before it (`pattern`) and the text in the
/// parentheses is not empty and has no blank, quote or operator (zsh `*(.)`; in POSIX the `(` is a syntax error there).
fn qualifier_len(rest: &str, pattern: bool) -> Option<Qualifier> {
    if !pattern {
        return None;
    }
    let plain = |c: char| c.is_ascii_alphanumeric() || ".@*/^-[],!".contains(c);
    let Some((inner, _)) = rest.get(1..)?.split_once(')') else {
        // Unfinished at the end of the input: more text can still close it.
        return rest.get(1..)?.chars().all(plain).then_some(Qualifier::Open);
    };
    (!inner.is_empty() && inner.chars().all(plain))
        .then(|| Qualifier::Closed(inner.chars().count() + 2))
}

impl Parser<'_> {
    /// Parses an unquoted word at the position, or gives `None` when no word starts there.
    pub(crate) fn word(&mut self) -> PResult<Option<Word>> {
        self.word_in(WordMode::Unquoted)
    }

    /// As [`Self::word`], in `mode`.
    pub(crate) fn word_in(&mut self, mode: WordMode) -> PResult<Option<Word>> {
        self.skip_continuations();
        let start = self.pos;
        let parts = self.word_parts(mode)?;
        Ok((!parts.is_empty()).then(|| word_from_parts(start, parts)))
    }

    /// Parses word parts until a character that ends a word in `mode`.
    pub(crate) fn word_parts(&mut self, mode: WordMode) -> PResult<Vec<WordPart>> {
        let mut parts = Vec::new();
        let mut literal = Literal::default();
        // What is open in a subscript, an operand of a slice, a regex or an extended pattern.
        let mut depth = 0_usize;
        let start = self.pos;
        let unquoted = matches!(mode, WordMode::Unquoted | WordMode::Command);
        let literal_kind =
            if mode.in_double_quotes() { TokenKind::QuotedText } else { TokenKind::Word };
        loop {
            self.skip_continuations();
            let before = self.pos;
            let Some(c) = self.peek_raw() else { break };
            if unquoted
                && c == '('
                && let Some(len) = qualifier_len(self.rest(), has_pattern(&literal.text, &parts))
            {
                let Qualifier::Closed(len) = len else {
                    return Err(self.error(
                        ErrorKind::Incomplete,
                        self.pos,
                        "unterminated glob qualifier".to_owned(),
                    ));
                };
                for _ in 0..len {
                    literal.push(self, literal_kind);
                }
                self.progress(before)?;
                continue;
            }
            let ends = match mode {
                // What is in an extended pattern belongs to the word (0036).
                WordMode::Unquoted | WordMode::Command => {
                    depth == 0
                        && is_delimiter(c)
                        && !self.at_process_substitution()
                        && !self.at_extended(mode, &literal.text)
                }
                WordMode::Subscript => c == ']' && depth == 0,
                WordMode::ReplacePattern => c == '}' || (c == '/' && before > start),
                WordMode::Slice => c == '}' || (c == ':' && depth == 0),
                WordMode::Regex => is_delimiter(c) && !matches!(c, '(' | '|') && depth == 0,
                WordMode::List => false,
                WordMode::Brace | WordMode::QuotedBrace | WordMode::QuotedPatternBrace => c == '}',
            };
            if ends {
                break;
            }
            match (mode, c) {
                (WordMode::Subscript, '[')
                | (WordMode::Regex | WordMode::Unquoted | WordMode::Command, '(')
                | (WordMode::Slice, '(' | '?') => depth += 1,
                (WordMode::Subscript, ']')
                | (WordMode::Regex | WordMode::Unquoted | WordMode::Command, ')')
                | (WordMode::Slice, ')' | ':') => depth = depth.saturating_sub(1),
                _ => {}
            }
            let special = match c {
                '\\' => {
                    !mode.in_double_quotes()
                        || self.quoted_brace_escape_char().is_some()
                        // The single quote quotes in this pattern, so a backslash can escape it.
                        || mode == WordMode::QuotedPatternBrace && self.rest().starts_with("\\'")
                }
                '\'' => mode != WordMode::QuotedBrace,
                '$' => self.peek_dollar(mode.in_double_quotes()).is_some(),
                '"' | '`' => true,
                '<' | '>' => {
                    unquoted && depth == 0
                        || mode == WordMode::Brace && self.at_process_substitution()
                }
                _ => false,
            };
            if !special {
                literal.push(self, literal_kind);
                self.progress(before)?;
                continue;
            }
            literal.flush(self, &mut parts);
            let part = match c {
                '\\' => self.escape(),
                '\'' => self.single_quoted()?,
                '"' => self.double_quoted()?,
                '`' => self.backquoted(mode.in_double_quotes())?,
                '<' | '>' => self.command_substitution()?,
                _ => self.dollar(mode.in_double_quotes())?,
            };
            parts.push(part);
            self.progress(before)?;
        }
        literal.flush(self, &mut parts);
        if unquoted && depth > 0 {
            return Err(self.unclosed(start, "unterminated extended pattern"));
        }
        Ok(parts)
    }

    /// True at the `(` of an extended pattern, after the open unquoted `text` (0036).
    fn at_extended(&self, mode: WordMode, text: &str) -> bool {
        let mut ahead = self.cooked();
        !self.posix
            && text.ends_with(['?', '*', '+', '@', '!'])
            && ahead.next() == Some('(')
            && (mode == WordMode::Unquoted || ahead.find(|c| !matches!(c, ' ' | '\t')) != Some(')'))
    }

    /// A backslash outside quotes: it quotes the next character (XCU 2.2.1).
    pub(super) fn escape(&mut self) -> WordPart {
        let start = self.pos;
        self.open(TokenKind::Escape);
        self.bump();
        let quoted = self.bump();
        self.close();
        let span = Span::new(start, self.pos);
        quoted.map_or_else(
            || WordPart::Literal(span, "\\".to_owned()),
            |c| WordPart::Escaped(span, c),
        )
    }

    /// The character after a backslash inside double quotes when the backslash quotes it:
    /// only `$`, `` ` ``, `"` and `\` (XCU 2.2.3). Before another character it is literal.
    pub(crate) fn quoted_escape_char(&self) -> Option<char> {
        let mut ahead = self.rest().chars();
        ahead.next();
        ahead.next().filter(|c| matches!(c, '$' | '`' | '"' | '\\'))
    }

    /// A backslash inside double quotes that [`Self::quoted_escape_char`] accepts.
    pub(crate) fn quoted_escape(&mut self) -> WordPart {
        let quoted = self.quoted_escape_char().unwrap_or('\\');
        let start = self.pos;
        self.consume(TokenKind::Escape, 2);
        WordPart::Escaped(Span::new(start, self.pos), quoted)
    }

    /// Like [`Self::quoted_escape_char`] in the word of a `${..}` operator, where a backslash
    /// also quotes the `}` that would end the word.
    fn quoted_brace_escape_char(&self) -> Option<char> {
        self.quoted_escape_char().or_else(|| self.rest().strip_prefix("\\}").map(|_| '}'))
    }

    fn single_quoted(&mut self) -> PResult<WordPart> {
        let start = self.pos;
        self.open(TokenKind::SingleQuoted);
        self.bump();
        let mut text = String::new();
        loop {
            let before = self.pos;
            match self.bump() {
                Some('\'') => break,
                Some(c) => text.push(c),
                None => return Err(self.unclosed(start, "unterminated single quote")),
            }
            self.progress(before)?;
        }
        self.close();
        Ok(WordPart::SingleQuoted(Span::new(start, self.pos), text))
    }

    fn double_quoted(&mut self) -> PResult<WordPart> {
        let start = self.pos;
        self.consume(TokenKind::DoubleQuote, 1);
        let mut parts = Vec::new();
        let mut literal = Literal::default();
        loop {
            self.skip_continuations();
            let before = self.pos;
            let special = match self.peek_raw() {
                None => return Err(self.unclosed(start, "unterminated double quote")),
                Some('"') => break,
                Some('\\') => self.quoted_escape_char().is_some(),
                Some('$') => self.peek_dollar(true).is_some(),
                Some('`') => true,
                Some(_) => false,
            };
            if !special {
                literal.push(self, TokenKind::QuotedText);
                self.progress(before)?;
                continue;
            }
            literal.flush(self, &mut parts);
            let part = match self.peek_raw() {
                Some('\\') => self.quoted_escape(),
                Some('`') => self.backquoted(true)?,
                _ => self.dollar(true)?,
            };
            parts.push(part);
            self.progress(before)?;
        }
        literal.flush(self, &mut parts);
        self.consume(TokenKind::DoubleQuote, 1);
        Ok(WordPart::DoubleQuoted(Span::new(start, self.pos), parts))
    }

    /// What the `$` at the position starts, or `None` when it is literal.
    pub(crate) fn peek_dollar(&self, in_double_quotes: bool) -> Option<Dollar> {
        let mut ahead = self.cooked();
        ahead.next();
        match ahead.next()? {
            '{' => Some(Dollar::Braced),
            '(' if ahead.next() == Some('(') => Some(Dollar::DoubleParen),
            '(' => Some(Dollar::Paren),
            '\'' if !in_double_quotes => Some(Dollar::SingleQuote),
            c if is_parameter_start(c) => Some(Dollar::Name),
            _ => None,
        }
    }

    /// Parses the part that the `$` at the position starts. [`Self::peek_dollar`] must accept it.
    pub(crate) fn dollar(&mut self, in_double_quotes: bool) -> PResult<WordPart> {
        match self.peek_dollar(in_double_quotes) {
            Some(Dollar::Braced) => self.braced_parameter(in_double_quotes),
            Some(Dollar::DoubleParen) => self.arithmetic_or_substitution(),
            Some(Dollar::Paren) => self.command_substitution(),
            Some(Dollar::SingleQuote) => self.dollar_single_quoted(),
            Some(Dollar::Name) | None => Ok(self.simple_parameter()),
        }
    }
}

/// The constructs that start with `$`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Dollar {
    Braced,
    DoubleParen,
    Paren,
    SingleQuote,
    Name,
}

/// True for the first character after `$` of an unbraced parameter (XCU 2.5, 2.6.2).
pub(crate) const fn is_parameter_start(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '@' | '*' | '#' | '?' | '-' | '$' | '!')
}

pub(crate) fn word_from_parts(start: usize, parts: Vec<WordPart>) -> Word {
    let end = parts.last().map_or(start, |p| p.span().end);
    Word { span: Span::new(start, end), parts }
}
