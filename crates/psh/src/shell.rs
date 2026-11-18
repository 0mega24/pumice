//! Shell state, control flow and diagnostics.

use std::borrow::Cow;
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

    /// The variables by name (XCU 2.5.3).
    pub(crate) vars: HashMap<Vec<u8>, Var>,

    /// The positional parameters, `$1` first (XCU 2.5.1).
    pub(crate) positional: Vec<Vec<u8>>,

    /// The name of the shell or of the script (`$0`).
    pub(crate) name: Vec<u8>,

    /// The process ID of the shell (`$$`). A subshell keeps the value of its parent.
    pub(crate) pid: i32,

    /// The process ID of the last asynchronous list (`$!`).
    pub(crate) last_bg: Option<i32>,
}

/// A variable. `value` is `None` for a variable that is exported or read-only but not set.
#[derive(Debug, Clone, Default)]
pub(crate) struct Var {
    pub(crate) value: Option<Vec<u8>>,
    #[expect(dead_code, reason = "export and the environment of a child read it")]
    pub(crate) exported: bool,
    pub(crate) readonly: bool,
}

/// The error of an assignment to a read-only variable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ReadOnly;

impl Shell {
    /// The value of the variable `name`, or `None` when it is not set.
    pub(crate) fn var(&self, name: &[u8]) -> Option<&[u8]> {
        self.vars.get(name)?.value.as_deref()
    }

    /// Sets the variable `name` to `value`.
    pub(crate) fn set_var(&mut self, name: &[u8], value: Vec<u8>) -> Result<(), ReadOnly> {
        let Some(var) = self.vars.get_mut(name) else {
            let var = Var { value: Some(value), ..Var::default() };
            drop(self.vars.insert(name.to_vec(), var));
            return Ok(());
        };
        if var.readonly {
            return Err(ReadOnly);
        }
        var.value = Some(value);
        Ok(())
    }

    /// The value of the parameter `name` (XCU 2.5): a variable, a positional parameter or a
    /// special parameter. `None` when it is not set. `$@` and `$*` give the positional parameters
    /// joined with spaces; the field breaks of `"$@"` are made in `expand`.
    pub(crate) fn param(&self, name: &str) -> Option<Cow<'_, [u8]>> {
        let number = |n: &dyn Display| Some(Cow::Owned(n.to_string().into_bytes()));
        match name {
            "?" => number(&self.status),
            "#" => number(&self.positional.len()),
            "$" => number(&self.pid),
            "!" => self.last_bg.and_then(|pid| number(&pid)),
            "-" => Some(Cow::Owned(self.options.letters())),
            "0" => Some(Cow::Borrowed(&self.name)),
            "@" | "*" => Some(Cow::Owned(self.positional.join(&b' '))),
            _ if name.starts_with(|c: char| c.is_ascii_digit()) => {
                let index = name.parse::<usize>().ok()?.checked_sub(1)?;
                self.positional.get(index).map(|value| Cow::Borrowed(value.as_slice()))
            }
            _ => self.var(name.as_bytes()).map(Cow::Borrowed),
        }
    }
}

/// Shell options (XCU 2.14 `set`).
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Options {
    pub(crate) noclobber: bool, // -C: `>` does not overwrite a file
    pub(crate) nounset: bool,   // -u: the expansion of an unset parameter is an error
}

impl Options {
    /// The letters of the options that are on, as `$-` shows them.
    fn letters(self) -> Vec<u8> {
        [(self.noclobber, b'C'), (self.nounset, b'u')]
            .into_iter()
            .filter_map(|(on, letter)| on.then_some(letter))
            .collect()
    }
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

pub(crate) fn report_line(line: usize, message: impl Display) {
    // A diagnostic that can not be written has nowhere else to go.
    drop(writeln!(io::stderr(), "psh: line {line}: {message}"));
}

/// Reports a feature that the shell does not have yet. The shell exits with status 2.
pub(crate) fn unsupported<T>(src: &str, offset: usize, feature: &str) -> Result<T, Flow> {
    report(src, offset, format_args!("{feature}: not supported yet"));
    Err(Flow::Exit(2))
}
