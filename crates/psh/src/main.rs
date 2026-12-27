//! psh, the pumice shell.

#[cfg(not(target_os = "linux"))]
compile_error!("pumice runs on Linux only: it needs Landlock, seccomp and Linux system calls");

mod arith;
mod array;
mod assist;
mod brace;
mod builtin;
mod bytes;
mod completions;
#[cfg(feature = "data")]
mod data;
mod dollar;
mod exec;
mod expand;
mod field;
mod glob;
mod guard;
mod helper;
mod history;
mod ipc;
mod lua;
mod param;
mod pattern;
mod policy;
mod prompt;
mod promptfmt;
mod redir;
mod script;
mod session;
mod shell;
mod subst;
mod sys;

use std::ffi::{OsStr, OsString};
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::os::fd::AsFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use shell::Shell;
use sys::Resource;

const VERSION: &str = env!("CARGO_PKG_VERSION");

// A short form of man/psh.1, for a reader with no man page (a static binary, cargo install).
const HELP: &str = "\
Usage: psh [options] [-c command [name [argument ...]]]
       psh [options] [-s] [file [argument ...]]
       psh --ctl [--pid N | --all] operation ...
       psh --init-config
       psh --update-completions

Options:
  -c                    read commands from the first operand
  -s                    read commands from standard input
  -i                    interactive, also when standard input is not a terminal
  -l, --login           login shell: read /etc/profile and ~/.profile first
  -o NAME, +o NAME      set or unset a named option, as set does
  --pure                read no startup file
  --posix               POSIX behavior: no bash and zsh extensions, no |>
  --init-config         write a starter config.lua and ~/.pshrc, keep files that exist
  --update-completions  write completion specs from the man pages of the commands on PATH
  --json-errors         write errors to standard error as JSON lines
  --agent               agent mode: no startup files, strict, JSON errors
  --repl                with --agent, run each line of standard input and show its status
  --trace FILE          append one JSON line for each command to FILE
  --trace-fd N          write the trace lines to descriptor N
  --timeout SECONDS     end the whole run after SECONDS (status 124)
  --cmd-timeout SECONDS the same limit for each program
  --max-output BYTES    cut the output of each program after BYTES
  --limits pids=N,memory=SIZE,file_size=SIZE | off
                        limits of the session; with --agent pids=4096,file_size=64G
  --rlimit cpu=N,as=N,nofile=N,data=N,fsize=N,nproc=N
                        resource limits for each program
  --clean-env           keep only PATH, HOME, LANG, TERM and each --env NAME
  --env NAME            keep NAME too (with --clean-env)
  --restricted          restricted mode
  --profile NAME        restricted mode with the profile NAME
  --ctl                 control a running interactive shell (first option)
  --version, -V         write the version
  --help                write this help

More: man psh";

// A test hook lets the user choose the policy folder, so restricted mode is not restricted.
#[cfg(all(feature = "test-hooks", not(debug_assertions)))]
compile_error!("the feature test-hooks is for debug test builds only");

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

    /// `-l` or `--login`: a login shell, as a name that starts with `-` makes one.
    login: bool,

    /// `-m` or `+m`: job control is on or off; by default on in an interactive shell (XCU `sh`).
    monitor: Option<bool>,

    /// `-o guard` or `+o guard`; by default on in an interactive shell and with `--agent`, and off
    /// in posix mode.
    guard: Option<bool>,

    /// The words after the options: the script file or, with `-c`, the text, then the arguments.
    operands: &'a [OsString],

    /// `--agent`: the shell is never interactive.
    agent: bool,

    /// `--repl`: with `--agent`, the lines of standard input run in one shell, each with its status.
    repl: bool,

    /// `--clean-env`: the shell gets only a few variables of its environment.
    clean_env: bool,

    /// The names of `--env`, which `--clean-env` keeps too.
    env: Vec<&'a OsStr>,

    /// `--trace` and `--trace-fd` with their values. They open after restricted mode is decided.
    traces: Vec<(&'a str, Option<&'a OsString>)>,

    /// The limits of `--rlimit`, set once before the script runs, as soft and hard limit.
    rlimits: Option<Vec<(Resource, u64)>>,

    /// The limits of `--limits`; none for `off`.
    limits: Option<Vec<builtin::limits::Limit>>,

    /// `--restricted`.
    restricted: bool,

    /// The name of `--profile`, which turns on restricted mode too.
    profile: Option<&'a [u8]>,

    /// `--init-config`: write the starter files and exit.
    init_config: bool,

    /// `--update-completions`: write the specs of the man pages and exit.
    update_completions: bool,

    /// The arguments after `--ctl`, which makes psh a client of the IPC socket.
    ctl: Option<&'a [OsString]>,
}

/// Runs the shell with the command-line arguments `args`; `shell_name` is `argv[0]` (XCU chapter
/// 3 `sh`). Gives the exit status.
#[expect(clippy::too_many_lines, reason = "one shell from its options to its status")]
fn start(shell_name: &OsStr, args: &[OsString]) -> u8 {
    let began = Instant::now();
    let mut sh =
        Shell { pid: sys::pid(), name: shell_name.as_bytes().to_vec(), ..Shell::default() };
    sh.timings.borrow_mut().began = Some(began);
    sh.options.posix = Path::new(shell_name).file_name() == Some(OsStr::new("sh"));
    let inv = match parse_options(args, &mut sh) {
        Ok(inv) => inv,
        Err(status) => return status,
    };
    // With no `-i`, a shell that reads commands from a terminal and writes errors to a terminal
    // is interactive (XCU 3 `sh`).
    let reads_stdin = !inv.command && (inv.stdin || inv.operands.is_empty());
    if inv.repl {
        let why = if !inv.agent {
            "needs --agent"
        } else if exec::RUN_END.get().is_some() {
            "can not use --timeout"
        } else if !reads_stdin || inv.stdin {
            "takes no script, -c or -s"
        } else {
            ""
        };
        if !why.is_empty() {
            return usage(format_args!("--repl: {why}"));
        }
        sh.options.repl = true;
    }
    if inv.agent && (inv.interactive == Some(true) || reads_stdin && sys::is_tty(0) && !inv.repl) {
        let why = if inv.interactive == Some(true) || inv.stdin {
            "can not be interactive"
        } else {
            "needs a script, -c, -s or --repl"
        };
        return usage(format_args!("--agent: {why}"));
    }
    sh.options.interactive = inv
        .interactive
        .unwrap_or_else(|| reads_stdin && !inv.repl && sys::is_tty(0) && sys::is_tty(2));
    // Nothing before this line opens a file or starts a program: only here is the mode decided.
    // Before `--clean-env` drops variables that the rules of a profile read.
    let ssh = match policy::enter(shell_name, &inv, &mut sh.options, reads_stdin) {
        Ok(ssh) => ssh,
        Err(status) => return status,
    };
    if let Some(words) = inv.ctl {
        return ipc::ctl(words);
    }
    if inv.init_config {
        return init_config();
    }
    if inv.update_completions {
        return match completions::update() {
            Ok(line) => say(format_args!("{line}")),
            Err(why) => {
                drop(writeln!(io::stderr(), "psh: --update-completions: {why}"));
                1
            }
        };
    }
    sys::set_interactive_shell(sh.options.interactive);
    for &(option, value) in &inv.traces {
        if let Err(status) = open_trace(option, value) {
            return status;
        }
    }
    // A profile makes its environment from the one that the shell got.
    if inv.clean_env && !sh.options.restricted {
        let kept = |name: &OsStr| {
            ["PATH", "HOME", "LANG", "TERM"].iter().any(|own| name == *own)
                || inv.env.contains(&name)
        };
        // The process loses them too: `temp_dir` and Lua read its environment.
        sys::keep_env(kept);
    }
    let environment = policy::environment();
    // Before a profile closes `/proc`, which has the number of tasks. `--rlimit` comes later and wins.
    if let Err(err) = builtin::limits::start_session(inv.limits, inv.agent) {
        return usage(format_args!("--limits: {}", sys::error_text(&err)));
    }
    // From here on the layers of a profile limit this process and its children.
    if let Err(status) = policy::confine() {
        return status;
    }
    // The variables that the shell sets here are not exported by `-a`.
    let options = std::mem::take(&mut sh.options);
    sh.import_env(environment.iter().map(Vec::as_slice));
    let bytes = sh.options.bytes;
    sh.options = options;
    sh.options.bytes = bytes;
    if !sh.options.posix {
        sh.set_user_ids();
    }
    let guarded = !sh.options.posix && (sh.options.interactive || inv.agent);
    sh.options.guard = inv.guard.unwrap_or(guarded);
    // A login shell is one whose name starts with `-` (XCU `sh`), or one started with `-l`.
    sh.options.login = inv.login || shell_name.as_bytes().first() == Some(&b'-');
    sh.options.monitor = inv.monitor.unwrap_or(sh.options.monitor || sh.options.interactive);
    let run_end = exec::RUN_END.get();
    if sh.options.interactive && (run_end.is_some() || exec::CMD_TIMEOUT.get().is_some()) {
        return usage(format_args!("a timeout: can not be interactive"));
    }
    if sh.options.interactive && exec::MAX_OUTPUT.get().is_some() {
        return usage(format_args!("--max-output: can not be interactive"));
    }
    let run = |shell: &mut Shell| {
        for &(resource, number) in inv.rlimits.iter().flatten() {
            if let Err(err) = sys::set_limits(resource, Some(number), Some(number)) {
                return usage(format_args!("--rlimit: {}", sys::error_text(&err)));
            }
        }
        session::watch();
        if shell.options.monitor {
            builtin::jobs::monitor(shell);
        }
        let status = match (inv.command, inv.operands.split_first()) {
            (true, Some((text, rest))) => {
                if let Some((name, params)) = rest.split_first() {
                    shell.name = name.as_bytes().to_vec();
                    set_positional(shell, params);
                }
                script::run_command_string(shell, &bytes::encode(text.as_bytes()))
            }
            (true, None) => usage(format_args!("-c: option requires an argument")),
            (false, Some((file, params))) if !inv.stdin => {
                shell.name = file.as_bytes().to_vec();
                set_positional(shell, params);
                script::run_file(shell, Path::new(file))
            }
            (false, _) => {
                set_positional(shell, inv.operands);
                match &ssh {
                    Some(src) => script::run_command_string(shell, src),
                    None => script::run_stdin(shell),
                }
            }
        };
        shell.prompt.exit();
        builtin::jobs::release(shell);
        status
    };
    let Some(&end) = run_end else {
        let status = run(&mut sh);
        return if session::leave() { 254 } else { status };
    };
    // The pipe of the mark: high numbers, so that scripts do not see them.
    let Ok((mark_read, mark_write)) = sys::pipe() else {
        return usage(format_args!("--timeout: pipe failed"));
    };
    if let Ok(write) = redir::high(mark_write) {
        drop(exec::RUN_MARK.set(write));
    }
    // The script runs in a child, so that this process outlives the signals to its group.
    let body = || {
        sh.pid = sys::pid();
        // No script has run, so `PPID` is not read-only.
        drop(sh.set_var(b"PPID", sys::ppid().to_string().into_bytes()));
        run(&mut sh)
    };
    let mark = redir::high(mark_read).ok();
    // The script left the mark when the end of the run cut it; `exit 124` leaves none.
    let cut = |change| {
        change == sys::Change::Exited(124)
            && mark.as_ref().is_some_and(|fd| sys::marked(fd.as_fd()))
    };
    match sys::run_until(end, exec::GRACE, session::terminate, body, || (), None) {
        Ok(Some(change)) if !cut(change) => {
            if session::leave() {
                return 254;
            }
            if let sys::Change::Killed(number) = change {
                sys::end_by(number);
            }
            change.status()
        }
        Ok(_) => {
            session::time_out(end + exec::GRACE);
            shell::report_timeout((0, 0), "");
            let _reported = session::leave();
            124
        }
        Err(err) => shell::child_status(exec::fork_failed(&mut sh, "", 0, &err)),
    }
}

/// Writes the starter `config.lua` and `.pshrc` that the binary embeds, and keeps a file that exists.
fn init_config() -> u8 {
    let var = |name| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let home = var("HOME");
    let config = var("XDG_CONFIG_HOME").or_else(|| home.as_ref().map(|home| home.join(".config")));
    let files = [
        (
            config.map(|dir| dir.join("pumice/config.lua")),
            include_str!("../../../examples/config.lua"),
        ),
        (home.map(|dir| dir.join(".pshrc")), include_str!("../../../examples/pshrc")),
    ];
    let mut status = 0;
    for (path, text) in files {
        let Some(path) = path else {
            status = fail("HOME is not set");
            continue;
        };
        let made = path.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| {
            OpenOptions::new().write(true).create_new(true).open(&path)?.write_all(text.as_bytes())
        });
        match made {
            Ok(()) => status |= say(format_args!("wrote {}", path.display())),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {
                status |= say(format_args!("kept {}", path.display()));
            }
            Err(err) => status = fail(&format!("{}: {}", path.display(), sys::error_text(&err))),
        }
    }
    status
}

fn fail(message: &str) -> u8 {
    drop(writeln!(io::stderr(), "psh: --init-config: {message}"));
    1
}

fn set_positional(sh: &mut Shell, params: &[OsString]) {
    sh.positional = params.iter().map(|p| p.as_bytes().to_vec()).collect();
}

/// Reads the options before the operands. Gives the status to exit with when the shell must stop
/// at once.
#[expect(clippy::too_many_lines, reason = "one arm for each option")]
fn parse_options<'a>(args: &'a [OsString], sh: &mut Shell) -> Result<Invocation<'a>, u8> {
    let mut inv = Invocation::default();
    let mut index = 0;
    while let Some(text) = args.get(index).and_then(|arg| arg.to_str()) {
        match text {
            "--version" | "-V" => return Err(say(format_args!("psh (pumice) {VERSION}"))),
            "--help" => return Err(say(format_args!("{HELP}"))),
            "--ctl" if index == 0 => {
                inv.ctl = args.get(1..);
                return Ok(inv);
            }
            "--ctl" => return Err(usage(format_args!("--ctl: must be the first option"))),
            "--init-config" if args.len() == 1 => {
                inv.init_config = true;
                return Ok(inv);
            }
            "--init-config" => {
                return Err(usage(format_args!("--init-config: takes no other option")));
            }
            "--update-completions" if args.len() == 1 => {
                inv.update_completions = true;
                return Ok(inv);
            }
            "--update-completions" => {
                return Err(usage(format_args!("--update-completions: takes no other option")));
            }
            "--pure" => sh.options.pure = true,
            "--posix" => sh.options.posix = true,
            "--login" => inv.login = true,
            "--json-errors" => shell::set_json_errors(),
            // The options after it can turn these off, as a script can.
            "--agent" => {
                inv.agent = true;
                shell::set_json_errors();
                let on = &mut sh.options;
                (on.pure, on.errexit, on.nounset, on.pipefail) = (true, true, true, true);
            }
            "--repl" => inv.repl = true,
            "--trace" | "--trace-fd" => {
                index += 1;
                inv.traces.push((text, args.get(index)));
            }
            "--timeout" | "--cmd-timeout" => {
                index += 1;
                set_timeout(text, args.get(index))?;
            }
            "--max-output" => {
                index += 1;
                set_max_output(args.get(index))?;
            }
            "--rlimit" => {
                index += 1;
                let value = args.get(index).map_or_default(|v| v.to_string_lossy());
                let Some(limits) = builtin::limits::rlimits(&value) else {
                    let why = "not cpu=N, as=N, nofile=N, data=N, fsize=N or nproc=N";
                    return Err(usage(format_args!("{text}: {value}: {why}")));
                };
                if inv.rlimits.replace(limits).is_some() {
                    return Err(usage(format_args!("{text}: given twice")));
                }
            }
            "--limits" => {
                index += 1;
                let value = args.get(index).map_or_default(|v| v.to_string_lossy());
                let Some(limits) = builtin::limits::session(&value) else {
                    let why = "not pids=N, memory=SIZE, file_size=SIZE or off";
                    return Err(usage(format_args!("{text}: {value}: {why}")));
                };
                if inv.limits.replace(limits).is_some() {
                    return Err(usage(format_args!("{text}: given twice")));
                }
            }
            "--clean-env" => inv.clean_env = true,
            "--restricted" => inv.restricted = true,
            "--profile" => {
                index += 1;
                let Some(name) = args.get(index) else {
                    return Err(usage(format_args!("--profile: needs a name")));
                };
                if inv.profile.replace(name.as_bytes()).is_some() {
                    return Err(usage(format_args!("--profile: given twice")));
                }
            }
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
                        ('l', true) => inv.login = true,
                        ('m', _) => inv.monitor = Some(set),
                        ('o', _) => {
                            index += 1;
                            let name = args.get(index).map(|name| name.as_bytes());
                            if name == Some(b"guard") {
                                inv.guard = Some(set);
                            }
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

/// Sets the time of `--timeout SECS`, from now, or of `--cmd-timeout SECS`.
fn set_timeout(option: &str, value: Option<&OsString>) -> Result<(), u8> {
    let value = value.map_or_default(|v| v.to_string_lossy());
    // The upper bound keeps the end of the run in the range of the clock.
    let seconds = value.parse().ok().filter(|&seconds: &f64| seconds <= f64::from(u32::MAX));
    let time = seconds.and_then(|seconds| Duration::try_from_secs_f64(seconds).ok());
    let Some(time) = time.filter(|time| !time.is_zero()) else {
        let why = "not a positive number of seconds";
        return Err(usage(format_args!("{option}: {value}: {why}")));
    };
    let first = if option == "--timeout" {
        exec::RUN_END.set(Instant::now() + time).is_ok()
    } else {
        exec::CMD_TIMEOUT.set(time).is_ok()
    };
    if first { Ok(()) } else { Err(usage(format_args!("{option}: given twice"))) }
}

/// Sets the cap of `--max-output BYTES`, with the standard output that the shell got.
fn set_max_output(value: Option<&OsString>) -> Result<(), u8> {
    let value = value.map_or_default(|v| v.to_string_lossy());
    let refused = |why| Err(usage(format_args!("--max-output: {why}")));
    let Some(bytes) = value.parse().ok().filter(|&bytes: &u64| bytes > 0) else {
        return refused(format_args!("{value}: not a positive number of bytes"));
    };
    let first = exec::MAX_OUTPUT.set((bytes, sys::file_id(1))).is_ok();
    if first { Ok(()) } else { refused(format_args!("given twice")) }
}

/// Sets the trace of `--trace FILE` or `--trace-fd N`. Its descriptor is high and
/// close-on-exec, and `N` is closed unless it is a standard stream, so that the script and its
/// programs do not see the trace.
fn open_trace(option: &str, value: Option<&OsString>) -> Result<(), u8> {
    let refused = |why: std::fmt::Arguments<'_>| usage(format_args!("{option}: {why}"));
    if exec::has_trace() {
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
        let number = value.to_str().and_then(|text| text.parse().ok());
        // The caller of a restricted shell gives it only the standard streams.
        let number = number.filter(|&fd| fd >= 0 && !policy::holds(fd));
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
    exec::set_trace(file.into());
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
        let text = format!("psh: {message}\n");
        drop(io::stderr().write_all(&bytes::lines_for(2, text.as_bytes())));
    }
    2
}
