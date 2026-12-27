//! The parser: the lexer with the grammar on top of it.

mod compound;
mod heredoc;
mod lexer;
mod list;
mod param;
mod simple;
mod subst;
mod word;

pub(crate) use lexer::Parser;
pub use lexer::{STACK_RAN_OUT, set_stack_limit, stack_address};
pub(crate) use list::Step;
pub(crate) use word::{WordMode, word_from_parts};

use crate::token::Span;

fn span_of(start: usize, end: usize) -> Span {
    Span::new(start, end.max(start))
}
