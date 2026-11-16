//! Prints the syntax errors of shell files.

use std::fmt::Write as _;
use std::io::Write as _;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut out = String::new();
    let mut failed = false;
    for path in std::env::args().skip(1) {
        let src = match std::fs::read(&path) {
            Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
            Err(e) => {
                failed = true;
                let _ = writeln!(out, "{path}: {e}");
                continue;
            }
        };
        let parse = psh_syntax::parse(&src);
        if parse.errors.is_empty() {
            let _ = writeln!(out, "{path}: ok");
        }
        for error in &parse.errors {
            failed = true;
            let _ = writeln!(
                out,
                "{path}:{}:{}: {}",
                error.line, error.column, error.message
            );
        }
    }
    let written = std::io::stdout().write_all(out.as_bytes());
    if failed || written.is_err() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
