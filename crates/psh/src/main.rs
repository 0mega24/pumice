//! psh, the pumice shell.

use std::fmt::Arguments;
use std::io::{self, Write};
use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    match std::env::args().nth(1).as_deref() {
        Some("--version" | "-V") => say(
            io::stdout(),
            format_args!("psh (pumice) {VERSION}"),
            ExitCode::SUCCESS,
        ),
        Some(arg) => say(
            io::stderr(),
            format_args!("psh: {arg}: not implemented yet"),
            ExitCode::from(2),
        ),
        None => ExitCode::SUCCESS,
    }
}

fn say(mut out: impl Write, line: Arguments<'_>, code: ExitCode) -> ExitCode {
    match writeln!(out, "{line}") {
        Ok(()) => code,
        Err(_) => ExitCode::FAILURE,
    }
}
