//! Shell state, control flow and diagnostics.

use std::collections::HashMap;
use std::fmt::Display;
use std::io::{self, Write};
use std::os::fd::RawFd;
use std::path::PathBuf;

/// The state of one shell execution environment (XCU 2.12). A subshell gets a copy.
#[derive(Debug, Default)]
pub(crate) struct Shell {
    /// The exit status of the last pipeline (`$?`).
    pub(crate) status: u8,

    /// The options from the command line.
    pub(crate) options: Options,

    /// Paths found by the command search, by command name (XCU 2.9.1.4).
    pub(crate) hash: HashMap<Vec<u8>, PathBuf>,

    /// The descriptors that hold saved copies while a command with redirections runs.
    pub(crate) saved_fds: Vec<RawFd>,
}

/// Shell options (XCU 2.14 `set`).
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Options {
    pub(crate) noclobber: bool, // -C: `>` does not overwrite a file
}

/// A change of control flow that stops the commands after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Flow {
    /// The shell exits with this status.
    Exit(u8),
}

/// The result of running a command: its exit status, or a change of control flow.
pub(crate) type Exec = Result<u8, Flow>;

/// The exit status of a forked child that ran `result`.
pub(crate) const fn child_status(result: Exec) -> u8 {
    match result {
        Ok(status) | Err(Flow::Exit(status)) => status,
    }
}

/// Writes `psh: line N: message` to standard error. `offset` is a byte offset into `src`.
pub(crate) fn report(src: &str, offset: usize, message: impl Display) {
    let before = src.get(..offset).unwrap_or(src);
    report_line(before.matches('\n').count() + 1, message);
}

/// Writes `psh: line N: message` to standard error.
pub(crate) fn report_line(line: usize, message: impl Display) {
    // A diagnostic that can not be written has nowhere else to go.
    drop(writeln!(io::stderr(), "psh: line {line}: {message}"));
}

/// Reports a feature that the shell does not have yet. The shell exits with status 2.
pub(crate) fn unsupported(src: &str, offset: usize, feature: &str) -> Exec {
    report(src, offset, format_args!("{feature}: not supported yet"));
    Err(Flow::Exit(2))
}
