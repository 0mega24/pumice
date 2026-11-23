//! psh, the pumice shell.

mod arith;
mod assist;
mod builtin;
mod dollar;
mod exec;
mod expand;
mod field;
mod glob;
mod history;
mod param;
mod pattern;
mod redir;
mod script;
mod shell;
mod subst;
mod sys;

use std::ffi::{OsStr, OsString};
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::process::ExitCode;

use shell::Shell;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    sys::init();
    let mut args = std::env::args_os();
    let shell_name = args.next().unwrap_or_default();
    let rest: Vec<OsString> = args.collect();
    ExitCode::from(start(&shell_name, &rest))
}

/// What the command line asks for, after the options.
#[derive(Debug, Default)]
struct Invocation<'a> {
    /// `-c`: the first operand is the script text.
    command: bool,

    /// `-s`: the script is standard input, whatever the operands are.
    stdin: bool,

    /// `-i` or `+i`: the shell is interactive or not, whatever its input is.
    interactive: Option<bool>,

    /// `-m` or `+m`: job control is on or off; by default on in an interactive shell (XCU `sh`).
    monitor: Option<bool>,

    /// The operands, after the options.
    operands: &'a [OsString],
}

/// Runs the shell with the command-line arguments `args`; `shell_name` is `argv[0]` (XCU chapter
/// 3 `sh`). Gives the exit status.
fn start(shell_name: &OsStr, args: &[OsString]) -> u8 {
    let mut sh =
        Shell { pid: sys::pid(), name: shell_name.as_bytes().to_vec(), ..Shell::default() };
    let environment: Vec<Vec<u8>> = std::env::vars_os()
        .map(|(name, value)| [name.as_bytes(), b"=", value.as_bytes()].concat())
        .collect();
    sh.import_env(environment.iter().map(Vec::as_slice));
    let inv = match parse_options(args, &mut sh) {
        Ok(inv) => inv,
        Err(status) => return status,
    };
    // With no `-i`, a shell that reads commands from a terminal and writes errors to a terminal
    // is interactive (XCU 3 `sh`).
    let reads_stdin = !inv.command && (inv.stdin || inv.operands.is_empty());
    sh.options.interactive =
        inv.interactive.unwrap_or_else(|| reads_stdin && sys::is_tty(0) && sys::is_tty(2));
    // A login shell is one whose name starts with `-` (XCU `sh`).
    sh.options.login = shell_name.as_bytes().first() == Some(&b'-');
    sh.options.monitor = inv.monitor.unwrap_or(sh.options.monitor || sh.options.interactive);
    if sh.options.monitor {
        builtin::jobs::monitor(&mut sh);
    }
    // `psh history import ...` is a command of psh, not a script that is named `history`.
    if let (false, [name, sub, rest @ ..]) = (inv.command || inv.stdin, inv.operands)
        && name == "history"
        && sub == "import"
    {
        return match history::import(&sh, rest) {
            Ok(count) => say(format_args!("imported {count}")),
            Err(message) => usage(format_args!("history import: {message}")),
        };
    }
    let status = match (inv.command, inv.operands.split_first()) {
        (true, Some((text, rest))) => {
            if let Some((name, params)) = rest.split_first() {
                sh.name = name.as_bytes().to_vec();
                set_positional(&mut sh, params);
            }
            match text.to_str() {
                Some(src) => script::run_command_string(&mut sh, src),
                None => usage(format_args!("-c: the command is not valid UTF-8")),
            }
        }
        (true, None) => usage(format_args!("-c: option requires an argument")),
        (false, Some((file, params))) if !inv.stdin => {
            sh.name = file.as_bytes().to_vec();
            set_positional(&mut sh, params);
            script::run_file(&mut sh, Path::new(file))
        }
        (false, _) => {
            set_positional(&mut sh, inv.operands);
            script::run_stdin(&mut sh)
        }
    };
    builtin::jobs::release(&mut sh);
    status
}

fn set_positional(sh: &mut Shell, params: &[OsString]) {
    sh.positional = params.iter().map(|p| p.as_bytes().to_vec()).collect();
}

/// Reads the options before the operands. Gives the status to exit with when the shell must stop
/// at once.
fn parse_options<'a>(args: &'a [OsString], sh: &mut Shell) -> Result<Invocation<'a>, u8> {
    let mut inv = Invocation::default();
    let mut index = 0;
    while let Some(text) = args.get(index).and_then(|arg| arg.to_str()) {
        if matches!(text, "--version" | "-V") {
            return Err(say(format_args!("psh (pumice) {VERSION}")));
        }
        if text == "--pure" {
            sh.options.pure = true;
            index += 1;
            continue;
        }
        if matches!(text, "--" | "-") {
            index += 1;
            break;
        }
        let (sign, letters) = match text.split_at_checked(1) {
            Some((sign @ ("-" | "+"), letters)) if !letters.is_empty() => (sign, letters),
            _ => break,
        };
        if letters.starts_with('-') {
            return Err(usage(format_args!("{text}: option not supported yet")));
        }
        let set = sign == "-";
        for letter in letters.chars() {
            match (letter, set) {
                ('c', true) => inv.command = true,
                ('s', true) => inv.stdin = true,
                ('i', _) => inv.interactive = Some(set),
                ('m', _) => inv.monitor = Some(set),
                ('o', _) => {
                    index += 1;
                    let name = args.get(index).map(|name| name.as_bytes());
                    if !name.is_some_and(|name| sh.options.set_named(name, set)) {
                        return Err(usage(format_args!("{sign}o: bad option name")));
                    }
                }
                _ if u8::try_from(letter).is_ok_and(|l| sh.options.set(l, set)) => {}
                _ => {
                    return Err(usage(format_args!("{sign}{letter}: option not supported yet")));
                }
            }
        }
        index += 1;
    }
    inv.operands = args.get(index..).unwrap_or_default();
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
