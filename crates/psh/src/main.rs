//! psh, the pumice shell.

mod builtin;
mod dollar;
mod exec;
mod expand;
mod field;
mod script;
mod shell;
mod sys;

use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use shell::Shell;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    sys::init();
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    ExitCode::from(start(&args))
}

/// Runs the shell with the command-line arguments `args` (XCU chapter 3 `sh`). Gives the exit
/// status.
fn start(args: &[OsString]) -> u8 {
    let mut sh = Shell::default();
    let mut command = false;
    let mut rest = args.iter();
    let mut operand = None;
    for arg in rest.by_ref() {
        match arg.to_str() {
            Some("--version" | "-V") => return say(format_args!("psh (pumice) {VERSION}")),
            Some("-c") => command = true,
            Some("-C") => sh.options.noclobber = true,
            Some("--") => {
                operand = rest.next();
                break;
            }
            Some(flag) if flag.starts_with('-') && flag.len() > 1 => {
                return usage(format_args!("{flag}: option not supported yet"));
            }
            _ => {
                operand = Some(arg);
                break;
            }
        }
    }
    match (command, operand) {
        (true, Some(text)) => match text.to_str() {
            Some(src) => script::run(&mut sh, src),
            None => usage(format_args!("-c: the command is not valid UTF-8")),
        },
        (true, None) => usage(format_args!("-c: option requires an argument")),
        (false, Some(file)) => script::run_file(Path::new(file)),
        (false, None) => 0,
    }
}

fn say(line: std::fmt::Arguments<'_>) -> u8 {
    match writeln!(io::stdout(), "{line}") {
        Ok(()) => 0,
        Err(_) => 1,
    }
}

fn usage(message: std::fmt::Arguments<'_>) -> u8 {
    drop(writeln!(io::stderr(), "psh: {message}"));
    2
}
