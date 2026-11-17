//! psh, the pumice shell.

mod builtin;
mod dollar;
mod exec;
mod expand;
mod field;
mod redir;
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

/// What the command line asks for, after the options.
#[derive(Debug, Default)]
struct Invocation<'a> {
    /// `-c`: the first operand is the script text.
    command: bool,

    /// `-s`: the script is standard input, whatever the operands are.
    stdin: bool,

    /// `-i`: the shell is interactive.
    interactive: bool,

    /// The first operand, after the options.
    operand: Option<&'a OsString>,
}

/// Runs the shell with the command-line arguments `args` (XCU chapter 3 `sh`). Gives the exit
/// status.
fn start(args: &[OsString]) -> u8 {
    let mut sh = Shell::default();
    let inv = match parse_options(args, &mut sh) {
        Ok(inv) => inv,
        Err(status) => return status,
    };
    match (inv.command, inv.operand) {
        (true, Some(text)) => match text.to_str() {
            Some(src) => script::run(&mut sh, src),
            None => usage(format_args!("-c: the command is not valid UTF-8")),
        },
        (true, None) => usage(format_args!("-c: option requires an argument")),
        (false, Some(file)) if !inv.stdin => script::run_file(Path::new(file)),
        (false, _) => {
            if inv.interactive || sys::stdin_is_terminal() {
                return usage(format_args!("interactive mode is not available yet"));
            }
            script::run_stdin(&mut sh)
        }
    }
}

/// Reads the options before the operands. Gives the status to exit with when the shell must stop
/// at once.
fn parse_options<'a>(args: &'a [OsString], sh: &mut Shell) -> Result<Invocation<'a>, u8> {
    let mut inv = Invocation::default();
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        let Some(text) = arg.to_str() else {
            inv.operand = Some(arg);
            break;
        };
        if matches!(text, "--version" | "-V") {
            return Err(say(format_args!("psh (pumice) {VERSION}")));
        }
        if matches!(text, "--" | "-") {
            inv.operand = rest.next();
            break;
        }
        let (sign, letters) = match text.split_at_checked(1) {
            Some((sign @ ("-" | "+"), letters)) if !letters.is_empty() => (sign, letters),
            _ => {
                inv.operand = Some(arg);
                break;
            }
        };
        if letters.starts_with('-') {
            return Err(usage(format_args!("{text}: option not supported yet")));
        }
        let set = sign == "-";
        for letter in letters.chars() {
            match (letter, set) {
                ('c', true) => inv.command = true,
                ('s', true) => inv.stdin = true,
                ('i', true) => inv.interactive = true,
                ('C', _) => sh.options.noclobber = set,
                _ => {
                    return Err(usage(format_args!(
                        "{sign}{letter}: option not supported yet"
                    )));
                }
            }
        }
    }
    Ok(inv)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<OsString> {
        list.iter().map(OsString::from).collect()
    }

    #[test]
    fn noclobber_is_set_and_unset() {
        let mut sh = Shell::default();
        let set = args(&["-C"]);
        let first = parse_options(&set, &mut sh).expect("-C parses");
        assert!(first.operand.is_none(), "no operand");
        assert!(sh.options.noclobber, "-C sets noclobber");
        let clear = args(&["+C"]);
        let inv = parse_options(&clear, &mut sh).expect("+C parses");
        assert!(inv.operand.is_none(), "no operand");
        assert!(!sh.options.noclobber, "+C clears noclobber");
    }

    #[test]
    fn letters_set_the_invocation() {
        let mut sh = Shell::default();
        let list = args(&["-sic", "x"]);
        let inv = parse_options(&list, &mut sh).expect("parses");
        assert!(
            inv.stdin && inv.interactive && inv.command,
            "all three letters"
        );
        assert_eq!(inv.operand, list.get(1), "operand");
    }
}
