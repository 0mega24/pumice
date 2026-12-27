//! Lexer, parser and syntax tree for psh.

mod error;
mod parse;
mod token;
mod tree;

pub use error::{ErrorKind, SyntaxError};
pub use parse::{STACK_RAN_OUT, set_stack_limit, stack_address};
pub use token::{Span, Token, TokenKind};
pub use tree::{
    AndOr, AndOrOp, ArithmeticFor, ArrayItem, Assignment, AssignmentValue, Backquoted, CaseClause,
    CaseItem, CaseTerminator, Command, CompoundCommand, CompoundKind, ForClause,
    FunctionDefinition, HereDoc, IfClause, Join, List, ListItem, LoopClause, Modifier, ParamFlag,
    ParamOp, Parameter, Pipeline, Program, Redirect, RedirectKind, RedirectOp, ReplacePlace,
    SimpleCommand, SimpleItem, Subscript, Test, Word, WordPart,
};

use parse::{Parser, Step, WordMode, word_from_parts};

/// True for the first character of a name (XCU 3.216): a letter or `_`. A byte or a char.
pub fn is_name_start(c: impl Into<char>) -> bool {
    matches!(c.into(), 'a'..='z' | 'A'..='Z' | '_')
}

/// True for a later character of a name: also a digit. A byte or a char.
pub fn is_name_char(c: impl Into<char>) -> bool {
    matches!(c.into(), 'a'..='z' | 'A'..='Z' | '0'..='9' | '_')
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parse {
    /// The tokens. Their texts, joined, give back the input.
    pub tokens: Vec<Token>,

    /// The complete commands that have no syntax error.
    pub program: Program,

    /// The syntax errors, in source order.
    pub errors: Vec<SyntaxError>,
}

/// The result of [`parse_next`]. `tokens` run from the start offset to `end`. `command` is `None`
/// at the end of input or after a syntax error. `end` is the offset after the command, its newline
/// and its here-document bodies. `alias` is the word that the lookup took as an alias: the parser
/// stopped before it, with no error and no command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NextCommand {
    pub tokens: Vec<Token>,
    pub command: Option<List>,
    pub alias: Option<Span>,
    pub errors: Vec<SyntaxError>,
    pub end: usize,
}

/// Parses all of `src`. A syntax error skips the rest of its line; the parser continues after.
#[must_use]
pub fn parse(src: &str) -> Parse {
    // No command waits for this parse.
    let ran_out = STACK_RAN_OUT.get();
    let mut parser = Parser::new(src, 0);
    let program = parser.program();
    STACK_RAN_OUT.set(ran_out);
    Parse {
        tokens: parser.tokens,
        program,
        errors: parser.errors.into_iter().map(|e| e.locate(src)).collect(),
    }
}

/// Parses the next complete command of `src` from byte offset `offset` (XCU 2.10). Blank lines
/// and comments before the command are skipped. `alias` is called with the text and offset of each
/// unquoted literal word of a simple command, and true for the command name. With `posix`,
/// `((` is two subshells, not arithmetic, and `|>` is `|` and then `>`.
#[must_use]
pub fn parse_next(
    src: &str,
    offset: usize,
    posix: bool,
    alias: &dyn Fn(&str, usize, bool) -> bool,
) -> NextCommand {
    let mut parser = Parser::new(src, offset.min(src.len()));
    parser.alias = Some(alias);
    parser.posix = posix;
    let command = match parser.step() {
        Step::Command(list) => Some(list),
        Step::Error | Step::End => None,
    };
    NextCommand {
        tokens: parser.tokens,
        command,
        alias: parser.alias_hit,
        errors: parser.errors.into_iter().map(|e| e.locate(src)).collect(),
        end: parser.pos,
    }
}

/// Parses the text of `$((..))`; `posix` is as for [`parse_next`]. The text is read as the
/// body of an unquoted here-document: `$`, `` ` `` and `\` are special, `"` and `'` are literal, as
/// in dash. Spans are offsets into `text`.
///
/// # Errors
///
/// The first syntax error, for example an unclosed `${`.
pub fn parse_arithmetic(text: &str, posix: bool) -> Result<Word, SyntaxError> {
    let mut parser = Parser::new(text, 0);
    parser.posix = posix;
    parser.eof_incomplete = false;
    let parts = parser.body_parts(false);
    if let Some(error) = parser.errors.into_iter().next() {
        return Err(error.locate(text));
    }
    Ok(word_from_parts(0, parts.unwrap_or_default()))
}

/// Parses `text` as one word, where blanks, newlines and operators are plain text (`compgen -W`).
/// Spans are offsets into `text`.
#[must_use]
pub fn parse_word_list(text: &str) -> Option<Word> {
    let mut parser = Parser::new(text, 0);
    let parts = parser.word_parts(WordMode::List).ok()?;
    parser.errors.is_empty().then(|| word_from_parts(0, parts))
}

/// Parses `subscript]` at the start of `text`, after the `[` of an operand such as `name[subscript]`.
/// Gives the word and the length with the `]`. Spans are offsets into `text`.
#[must_use]
pub fn parse_subscript(text: &str) -> Option<(Word, usize)> {
    let mut parser = Parser::new(text, 0);
    let word = parser.subscript().ok()?;
    text.get(parser.pos..)?.starts_with(']').then_some((word, parser.pos + 1))
}
