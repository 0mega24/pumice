//! psh, the pumice shell.

mod arith;
mod array;
mod assist;
mod brace;
mod builtin;
mod dollar;
mod exec;
mod expand;
mod field;
mod glob;
mod helper;
mod history;
mod lua;
mod param;
mod pattern;
mod prompt;
mod promptfmt;
mod redir;
mod script;
mod shell;
mod subst;
mod sys;

use std::ffi::{OsStr, OsString};
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::OpenOptionsExt;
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
#[expect(clippy::struct_excessive_bools, reason = "one flag per option of the command line")]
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

    /// `--agent`: the shell is never interactive (0012).
    agent: bool,

    /// `--clean-env`: the shell gets only a few variables of its environment.
    clean_env: bool,

    /// The names of `--env`, which `--clean-env` keeps too.
    env: Vec<&'a OsStr>,
}

/// Runs the shell with the command-line arguments `args`; `shell_name` is `argv[0]` (XCU chapter
/// 3 `sh`). Gives the exit status.
fn start(shell_name: &OsStr, args: &[OsString]) -> u8 {
    let mut sh =
        Shell { pid: sys::pid(), name: shell_name.as_bytes().to_vec(), ..Shell::default() };
    sh.options.posix = Path::new(shell_name).file_name() == Some(OsStr::new("sh"));
    let inv = match parse_options(args, &mut sh) {
        Ok(inv) => inv,
        Err(status) => return status,
    };
    if inv.clean_env {
        let kept = |name: &OsStr| {
            ["PATH", "HOME", "LANG", "TERM"].iter().any(|own| name == *own)
                || inv.env.contains(&name)
        };
        // The process loses them too: `temp_dir` and Lua read its environment.
        sys::keep_env(kept);
    }
    let environment: Vec<Vec<u8>> = std::env::vars_os()
        .map(|(name, value)| [name.as_bytes(), b"=", value.as_bytes()].concat())
        .collect();
    // The variables that the shell sets here are not exported by `-a`.
    let options = std::mem::take(&mut sh.options);
    sh.import_env(environment.iter().map(Vec::as_slice));
    sh.options = options;
    if !sh.options.posix {
        sh.set_user_ids();
    }
    // With no `-i`, a shell that reads commands from a terminal and writes errors to a terminal
    // is interactive (XCU 3 `sh`).
    let reads_stdin = !inv.command && (inv.stdin || inv.operands.is_empty());
    if inv.agent && (inv.interactive == Some(true) || reads_stdin && sys::is_tty(0)) {
        return usage(format_args!("--agent: can not be interactive"));
    }
    sh.options.interactive =
        inv.interactive.unwrap_or_else(|| reads_stdin && sys::is_tty(0) && sys::is_tty(2));
    sys::set_interactive_shell(sh.options.interactive);
    // A login shell is one whose name starts with `-` (XCU `sh`).
    sh.options.login = shell_name.as_bytes().first() == Some(&b'-');
    sh.options.monitor = inv.monitor.unwrap_or(sh.options.monitor || sh.options.interactive);
    if sh.options.monitor {
        builtin::jobs::monitor(&mut sh);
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
    sh.prompt.exit();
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
        match text {
            "--version" | "-V" => return Err(say(format_args!("psh (pumice) {VERSION}"))),
            "--pure" => sh.options.pure = true,
            "--posix" => sh.options.posix = true,
            "--json-errors" => shell::set_json_errors(),
            // The options after it can turn these off, as a script can.
            "--agent" => {
                inv.agent = true;
                shell::set_json_errors();
                let on = &mut sh.options;
                (on.pure, on.errexit, on.nounset, on.pipefail) = (true, true, true, true);
            }
            "--trace" | "--trace-fd" => {
                index += 1;
                open_trace(text, args.get(index))?;
            }
            "--clean-env" => inv.clean_env = true,
            "--env" => {
                index += 1;
                let Some(name) = args.get(index) else {
                    return Err(usage(format_args!("--env: needs a name")));
                };
                inv.env.push(name);
            }
            "--" | "-" => {
                index += 1;
                break;
            }
            _ => {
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
                            let message = format_args!("{sign}{letter}: option not supported yet");
                            return Err(usage(message));
                        }
                    }
                }
            }
        }
        index += 1;
    }
    if !inv.env.is_empty() && !inv.clean_env {
        return Err(usage(format_args!("--env: needs --clean-env")));
    }
    inv.operands = args.get(index..).unwrap_or_default();
    Ok(inv)
}

/// Sets the trace of `--trace FILE` or `--trace-fd N` (0012). Its descriptor is high and
/// close-on-exec, and `N` is closed unless it is a standard stream, so that the script and its
/// programs do not see the trace.
fn open_trace(option: &str, value: Option<&OsString>) -> Result<(), u8> {
    let refused = |why: std::fmt::Arguments<'_>| usage(format_args!("{option}: {why}"));
    if exec::TRACE.get().is_some() {
        return Err(refused(format_args!("only one trace")));
    }
    let Some(value) = value else {
        return Err(refused(format_args!("needs a value")));
    };
    let shown = Path::new(value).display();
    let opened = if option == "--trace" {
        let file = OpenOptions::new().append(true).create(true).mode(0o600).open(value);
        file.and_then(|file| redir::high(file.into()))
    } else {
        let number = value.to_str().and_then(|text| text.parse().ok()).filter(|&fd| fd >= 0);
        let Some(fd) = number else {
            return Err(refused(format_args!("{shown}: not a descriptor")));
        };
        redir::copy_above(fd, &[]).inspect(|_| {
            if fd > 2 {
                sys::close(fd);
            }
        })
    };
    let file = opened.map_err(|err| refused(format_args!("{shown}: {}", sys::error_text(&err))))?;
    // Empty: this function checked it above.
    drop(exec::TRACE.set(file.into()));
    Ok(())
}

fn say(line: std::fmt::Arguments<'_>) -> u8 {
    match writeln!(io::stdout(), "{line}") {
        Ok(()) => 0,
        Err(_) => 1,
    }
}

fn usage(message: std::fmt::Arguments<'_>) -> u8 {
    // The flags count wherever they are, also after the argument that is wrong.
    if std::env::args_os().any(|arg| arg == "--agent" || arg == "--json-errors") {
        shell::set_json_errors();
    }
    if !shell::json_error("exec", (0, 0), "", 2, message) {
        drop(writeln!(io::stderr(), "psh: {message}"));
    }
    2
}
