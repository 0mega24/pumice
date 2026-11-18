//! The parser: the lexer with the grammar on top of it.

mod command;
mod heredoc;
mod lexer;
mod param;
mod subst;
mod word;

pub(crate) use command::Step;
pub(crate) use lexer::Parser;
