//! Lexer, parser and syntax tree for psh.

mod command;
mod error;
mod heredoc;
mod lexer;
mod param;
mod subst;
mod token;
mod tree;
mod word;

pub use error::{ErrorKind, SyntaxError};
pub use token::{Span, Token, TokenKind};
pub use tree::{
    AndOr, AndOrOp, Assignment, Backquoted, CaseClause, CaseItem, CaseTerminator, Command,
    CompoundCommand, CompoundKind, ForClause, FunctionDefinition, HereDoc, IfClause, List,
    ListItem, LoopClause, Modifier, ParamOp, Parameter, Pipeline, Program, Redirect, RedirectKind,
    RedirectOp, SimpleCommand, SimpleItem, Word, WordPart,
};

use command::Step;
use lexer::Parser;

/// The result of [`parse`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parse {
    /// The tokens. Their texts, joined, give back the input.
    pub tokens: Vec<Token>,

    /// The complete commands that have no syntax error.
    pub program: Program,

    /// The syntax errors, in source order.
    pub errors: Vec<SyntaxError>,
}

/// The result of [`parse_next`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NextCommand {
    /// The tokens from the start offset to `end`.
    pub tokens: Vec<Token>,

    /// The complete command, or `None` at the end of input or after a syntax error.
    pub command: Option<List>,

    /// The syntax errors of this step.
    pub errors: Vec<SyntaxError>,

    /// The offset after the command, its newline and its here-document bodies.
    pub end: usize,
}

/// Parses all of `src`. A syntax error skips the rest of its line; the parser continues after.
#[must_use]
pub fn parse(src: &str) -> Parse {
    let mut parser = Parser::new(src, 0);
    let program = parser.program();
    Parse {
        tokens: parser.tokens,
        program,
        errors: parser.errors.into_iter().map(|e| e.locate(src)).collect(),
    }
}

/// Parses the next complete command of `src` from byte offset `offset` (XCU 2.10). Blank lines
/// and comments before the command are skipped.
#[must_use]
pub fn parse_next(src: &str, offset: usize) -> NextCommand {
    let mut parser = Parser::new(src, offset.min(src.len()));
    let command = match parser.step() {
        Step::Command(list) => Some(list),
        Step::Error | Step::End => None,
    };
    NextCommand {
        tokens: parser.tokens,
        command,
        errors: parser.errors.into_iter().map(|e| e.locate(src)).collect(),
        end: parser.pos,
    }
}
