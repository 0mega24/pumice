/// A syntax error with its position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxError {
    /// What kind of error it is.
    pub kind: ErrorKind,

    /// Byte offset of the error in the source.
    pub offset: usize,

    /// Line of the error, 1-based.
    pub line: usize,

    /// Column of the error in characters, 1-based.
    pub column: usize,

    /// A description for the user.
    pub message: String,
}

/// The kind of a [`SyntaxError`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    /// The input ends inside a construct. More input can complete it.
    Incomplete,

    /// A token that the grammar does not permit at this position.
    Unexpected,

    /// The constructs are nested deeper than the parser permits.
    TooDeep,
}

/// An error before its line and column are known.
#[derive(Debug, Clone)]
pub(crate) struct RawError {
    pub(crate) kind: ErrorKind,
    pub(crate) offset: usize,
    pub(crate) message: String,
}

/// Gives the 1-based line and character column of `offset` in `src`.
pub(crate) fn line_column(src: &str, offset: usize) -> (usize, usize) {
    let before = src.get(..offset).unwrap_or(src);
    let line_start = before.rfind('\n').map_or(0, |i| i + 1);
    let line = before.matches('\n').count() + 1;
    let column = before.get(line_start..).map_or(0, |s| s.chars().count()) + 1;
    (line, column)
}

impl RawError {
    pub(crate) fn locate(self, src: &str) -> SyntaxError {
        let (line, column) = line_column(src, self.offset);
        SyntaxError {
            kind: self.kind,
            offset: self.offset,
            line,
            column,
            message: self.message,
        }
    }
}
