//! `history import zsh|bash|fish [file]` (0011): adds the entries of an old history file.

use super::write_out;
use crate::history::import;
use crate::shell::{Shell, report};

pub(super) fn history(sh: &Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    if sh.options.restricted {
        report(src, offset, "history: off in restricted mode");
        return 2;
    }
    let result = match args.split_first() {
        Some((sub, rest)) if sub == b"import" => import(sh, rest),
        _ => Err("usage: history import zsh|bash|fish [file]".into()),
    };
    match result {
        Ok(count) => write_out(src, offset, "history", format!("imported {count}\n").as_bytes()),
        Err(message) => {
            report(src, offset, format_args!("history import: {message}"));
            2
        }
    }
}
