/// A byte range in the source text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Span {
    /// Offset of the first byte.
    pub start: usize,

    /// Offset after the last byte.
    pub end: usize,
}

impl Span {
    pub(crate) const fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }
}

/// A token: its kind and its byte range.
///
/// `kind` is what the parser found the text to be in its context. The tokens of a [`crate::Parse`]
/// cover the input with no gap and no overlap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

/// The kind of a token, as classified by the parser in context.
///
/// A line continuation inside a word or an operator splits it into more than one token of the
/// same kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TokenKind {
    /// Spaces and tabs between tokens.
    Blank,

    /// A newline that ends a command or a line.
    Newline,

    /// A comment, from `#` to the end of the line, the newline not included.
    Comment,

    /// A backslash and the newline after it (XCU 2.2.1).
    LineContinuation,

    /// A control or redirection operator (XCU 2.10.2), for example `&&`, `;&` or `>|`.
    Operator,

    /// A reserved word in a position where XCU 2.4 recognizes it.
    Reserved,

    /// The digits of an `IO_NUMBER` before a redirection operator.
    IoNumber,

    /// The `name=` part of an assignment word, also its `name[` and `]=`, and the parentheses of an
    /// array literal.
    AssignmentName,

    /// Unquoted literal text of a word.
    Word,

    /// A backslash and the character it quotes, outside single quotes.
    Escape,

    /// Text in single quotes, the quotes included.
    SingleQuoted,

    /// Text in `$'..'`, the quotes included.
    DollarSingleQuoted,

    /// The opening or closing `"` of a double-quoted part.
    DoubleQuote,

    /// Literal text inside double quotes or inside a here-document body.
    QuotedText,

    /// A parameter expansion: `$name`, or the `${`, name, operator and `}` of a braced one.
    Parameter,

    /// The `$(` or the `)` of a command substitution.
    CommandSubstitution,

    /// A backquoted command substitution, the backquotes included.
    Backquoted,

    /// An arithmetic expansion `$((..))`.
    Arithmetic,

    /// Literal text of a here-document body.
    HereDocBody,

    /// The line that ends a here-document, its newline included.
    HereDocEnd,
}
