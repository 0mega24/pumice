//! Built-in utilities (XCU 1.7, 2.15).

mod alias;
pub(crate) mod cd;
pub(crate) mod compgen;
pub(crate) mod declare;
pub(crate) mod dirstack;
pub(crate) mod fc;
mod getopts;
mod history;
pub(crate) mod jobs;
pub(crate) mod limits;
pub(crate) mod plugin;
pub(crate) mod printf;
mod read;
mod search;
mod shopt;
mod zsh;
pub(crate) use search::is_command;
pub(crate) mod test;
pub(crate) mod timings;
pub(crate) mod trap;
pub(crate) mod vars;

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use crate::arith::Number;
#[cfg(feature = "data")]
use crate::data;
use crate::exec::{exec_external, program, run_found, unguarded};
use crate::shell::{Exec, Flow, Shell, report};
use crate::{arith, ipc, policy, script, sys};
use vars::Attribute;

/// A built-in utility. The special built-ins (XCU 2.15) come first: the command search finds them
/// before functions, and their errors end a non-interactive shell (XCU 2.8.1). The regular ones
/// come after functions and before `PATH`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Builtin {
    Break,
    Colon,
    Continue,
    Dot,
    Eval,
    Exec,
    Exit,
    Export,
    Readonly,
    Return,
    Set,
    Shift,
    Times,
    Trap,
    Unset,
    Alias,
    Bracket,
    Cd,
    Command,
    Direct,
    Echo,
    False,
    Getopts,
    Hash,
    Printf,
    Pwd,
    Read,
    Test,
    True,
    Type,
    Ulimit,
    Umask,
    Unalias,
    Wait,
    Kill,
    Jobs,
    Fg,
    Bg,
    Fc,
    History,
    IsInteractive,
    Lua,
    Doc,
    Plugin,
    Declare,
    Local,
    Typeset,
    Source,
    Let,
    Setopt,
    Unsetopt,
    Print,
    Shopt,
    Pushd,
    Popd,
    Dirs,
    Complete,
    Compgen,
    Compopt,
    Bind,
    Mapfile,
    Readarray,
    Help,
    Unguarded,
    Timings,

    /// A data command, which only a stage after `|>` finds.
    #[cfg(feature = "data")]
    Data,
}

impl Builtin {
    /// Each built-in with its name.
    pub(crate) const ALL: [(&[u8], Self); 65] = [
        (b"break", Self::Break),
        (b":", Self::Colon),
        (b"continue", Self::Continue),
        (b".", Self::Dot),
        (b"eval", Self::Eval),
        (b"exec", Self::Exec),
        (b"exit", Self::Exit),
        (b"export", Self::Export),
        (b"readonly", Self::Readonly),
        (b"return", Self::Return),
        (b"set", Self::Set),
        (b"shift", Self::Shift),
        (b"times", Self::Times),
        (b"trap", Self::Trap),
        (b"unset", Self::Unset),
        (b"alias", Self::Alias),
        (b"[", Self::Bracket),
        (b"cd", Self::Cd),
        (b"command", Self::Command),
        (b"builtin", Self::Direct),
        (b"echo", Self::Echo),
        (b"false", Self::False),
        (b"getopts", Self::Getopts),
        (b"hash", Self::Hash),
        (b"printf", Self::Printf),
        (b"pwd", Self::Pwd),
        (b"read", Self::Read),
        (b"test", Self::Test),
        (b"true", Self::True),
        (b"type", Self::Type),
        (b"ulimit", Self::Ulimit),
        (b"umask", Self::Umask),
        (b"unalias", Self::Unalias),
        (b"wait", Self::Wait),
        (b"kill", Self::Kill),
        (b"jobs", Self::Jobs),
        (b"fg", Self::Fg),
        (b"bg", Self::Bg),
        (b"fc", Self::Fc),
        (b"history", Self::History),
        (b"is-interactive", Self::IsInteractive),
        (b"lua", Self::Lua),
        (b"doc", Self::Doc),
        (b"plugin", Self::Plugin),
        (b"declare", Self::Declare),
        (b"local", Self::Local),
        (b"typeset", Self::Typeset),
        (b"source", Self::Source),
        (b"let", Self::Let),
        (b"setopt", Self::Setopt),
        (b"unsetopt", Self::Unsetopt),
        (b"print", Self::Print),
        (b"shopt", Self::Shopt),
        (b"pushd", Self::Pushd),
        (b"popd", Self::Popd),
        (b"dirs", Self::Dirs),
        (b"complete", Self::Complete),
        (b"compgen", Self::Compgen),
        (b"compopt", Self::Compopt),
        (b"bind", Self::Bind),
        (b"mapfile", Self::Mapfile),
        (b"readarray", Self::Readarray),
        (b"help", Self::Help),
        (b"unguarded", Self::Unguarded),
        (b"timings", Self::Timings),
    ];

    /// The built-in for `name` in the shell `sh`. The ones from zsh and bash are off in posix
    /// mode, and a command that a Lua config gave the same name keeps its place. Restricted mode has
    /// no `timings`.
    pub(crate) fn find_in(sh: &Shell, name: &[u8]) -> Option<Self> {
        #[cfg(feature = "data")]
        if sh.stage.is_some() && (data::is_command(sh, name) || data::is_source(name)) {
            return Some(Self::Data);
        }
        Self::find(name)
            .filter(|b| !b.is_zsh() || !(sh.options.posix || sh.commands.contains(name)))
            .filter(|&b| b != Self::Timings || !sh.options.restricted)
    }

    pub(crate) fn find(name: &[u8]) -> Option<Self> {
        Self::ALL.iter().find(|(known, _)| *known == name).map(|&(_, builtin)| builtin)
    }

    /// True for a built-in that zsh or bash has and POSIX does not: posix mode does not find it.
    pub(crate) const fn is_zsh(self) -> bool {
        matches!(
            self,
            Self::Direct
                | Self::Setopt
                | Self::Unsetopt
                | Self::Print
                | Self::Pushd
                | Self::Popd
                | Self::Dirs
                | Self::Complete
                | Self::Compgen
                | Self::Compopt
                | Self::Bind
                | Self::Mapfile
                | Self::Readarray
                | Self::Help
                | Self::Timings
        )
    }

    /// True for a special built-in (XCU 2.15).
    pub(crate) const fn is_special(self) -> bool {
        matches!(
            self,
            Self::Break
                | Self::Colon
                | Self::Continue
                | Self::Dot
                | Self::Eval
                | Self::Exec
                | Self::Exit
                | Self::Export
                | Self::Readonly
                | Self::Return
                | Self::Set
                | Self::Shift
                | Self::Times
                | Self::Trap
                | Self::Unset
        )
    }

    /// Runs the built-in with the arguments `argv`, the name first, when restricted mode permits
    /// it.
    pub(crate) fn run(self, sh: &mut Shell, src: &str, offset: usize, argv: &[Vec<u8>]) -> Exec {
        if policy::builtin(sh, src, offset, self, argv) {
            return Ok(1);
        }
        let status = self.perform(sh, src, offset, argv);
        if policy::changes_folder(self) {
            policy::log_folder(argv);
        }
        status
    }

    /// [`Self::run`] with no check and no log line: for the calls that make up one declaration.
    #[expect(clippy::too_many_lines, reason = "one arm for each built-in")]
    pub(crate) fn perform(
        self,
        sh: &mut Shell,
        src: &str,
        offset: usize,
        argv: &[Vec<u8>],
    ) -> Exec {
        // A NUL ends an argument, as for a program (dash).
        let cut: Vec<Vec<u8>>;
        let argv = if argv.iter().any(|arg| arg.contains(&0)) {
            cut = argv
                .iter()
                .map(|arg| arg.split(|&b| b == 0).next().unwrap_or_default().to_vec())
                .collect();
            &cut
        } else {
            argv
        };
        let operands = argv.get(1..).unwrap_or_default();
        // `.`, `exec` and `let` accept `--` (XBD 12.2); exit, return and shift do not, as in dash, and
        // eval only outside posix mode (bash).
        let dashes = matches!(self, Self::Dot | Self::Source | Self::Exec | Self::Let)
            || self == Self::Eval && !sh.options.posix;
        let operands = match operands.split_first() {
            Some((first, rest)) if first == b"--" && dashes => rest,
            _ => operands,
        };
        match self {
            #[cfg(feature = "data")]
            Self::Data => data::command(sh, src, offset, argv),
            Self::Break => leave(sh, src, offset, "break", operands, Flow::Break),
            Self::Colon | Self::True => Ok(0),
            Self::Continue => leave(sh, src, offset, "continue", operands, Flow::Continue),
            Self::Dot => dot(sh, src, offset, operands),
            Self::Declare | Self::Local | Self::Typeset => {
                Ok(declare::declare(sh, src, offset, argv))
            }
            Self::Source if operands.is_empty() => {
                report(src, offset, "source: usage: source file [argument...]");
                Ok(2)
            }
            // `.` with no special properties: an error does not end the shell.
            Self::Source => match dot(sh, src, offset, operands) {
                Err(Flow::Error(_)) => Ok(1),
                result => result,
            },
            Self::Eval => eval(sh, src, offset, operands),
            Self::Exec => exec(sh, src, offset, operands),
            Self::Exit => exit(sh, src, offset, operands),
            Self::Export => vars::declare(sh, src, offset, Attribute::Export, operands),
            Self::False => Ok(1),
            Self::Readonly => vars::declare(sh, src, offset, Attribute::Readonly, operands),
            Self::Return => Err(status_operand(sh, src, offset, "return", operands)
                .map_or_else(|flow| flow, Flow::Return)),
            Self::Set | Self::Shopt | Self::Setopt | Self::Unsetopt => {
                let monitor = sh.options.monitor;
                let result = if matches!(self, Self::Set) {
                    vars::set(sh, src, offset, operands)
                } else if matches!(self, Self::Shopt) {
                    Ok(shopt::shopt(sh, src, offset, operands))
                } else {
                    Ok(zsh::setopt(sh, src, offset, operands, self == Self::Setopt))
                };
                if sh.options.monitor != monitor {
                    jobs::monitor(sh);
                }
                result
            }
            Self::Shift => vars::shift(sh, src, offset, operands),
            Self::Unset => vars::unset(sh, src, offset, operands),
            Self::Alias => Ok(alias::alias(sh, src, offset, operands)),
            Self::Unalias => Ok(alias::unalias(sh, src, offset, operands)),
            Self::Cd => cd::cd(sh, src, offset, operands),
            Self::Command => command(sh, src, offset, operands),
            Self::Direct => builtin(sh, src, offset, operands),
            Self::Unguarded => unguarded(sh, src, offset, argv.to_vec(), (&[], &[]), false),
            Self::Hash => Ok(search::hash(sh, src, offset, operands)),
            Self::Pwd => Ok(cd::pwd(sh, src, offset, operands)),
            Self::Times => Ok(limits::times(src, offset)),
            Self::Trap => Ok(trap::trap(sh, src, offset, operands)),
            Self::Type => Ok(search::type_(sh, src, offset, operands)),
            Self::Ulimit => Ok(limits::ulimit(src, offset, operands)),
            Self::Umask => Ok(limits::umask(src, offset, operands)),
            Self::Wait => jobs::wait(sh, src, offset, operands),
            Self::Kill => jobs::kill(sh, src, offset, operands),
            Self::Jobs => Ok(jobs::jobs(sh, src, offset, operands)),
            Self::Fg => Ok(jobs::resume(sh, src, offset, operands, true)),
            Self::Bg => Ok(jobs::resume(sh, src, offset, operands, false)),
            Self::Fc => fc::fc(sh, src, offset, operands),
            Self::History => Ok(history::history(sh, src, offset, operands)),
            Self::IsInteractive => Ok(u8::from(!sh.options.interactive)),
            Self::Lua => lua(sh, src, offset, operands),
            Self::Doc => Ok(doc(sh, src, offset, operands)),
            Self::Help => Ok(help(src, offset, operands)),
            Self::Timings => Ok(timings::timings(sh, src, offset, operands)),
            Self::Plugin => Ok(plugin::plugin(sh, src, offset, operands)),
            Self::Print => Ok(zsh::print(sh, src, offset, operands)),
            Self::Pushd => dirstack::pushd(sh, src, offset, operands),
            Self::Popd => dirstack::popd(sh, src, offset, operands),
            Self::Dirs => Ok(dirstack::dirs(sh, src, offset, operands)),
            Self::Complete => Ok(compgen::complete(sh, src, offset, operands)),
            Self::Compgen => compgen::compgen(sh, src, offset, operands),
            Self::Compopt => Ok(compgen::compopt(sh, src, offset, operands)),
            Self::Echo => Ok(printf::echo(src, offset, operands, sh.options.posix)),
            Self::Getopts => Ok(getopts::getopts(sh, src, offset, operands)),
            Self::Printf => printf::printf(sh, src, offset, operands),
            Self::Read => read::read(sh, src, offset, operands),
            Self::Mapfile | Self::Readarray => read::mapfile(sh, src, offset, operands),
            Self::Bind => Ok(compgen::bind(src, offset, operands)),
            Self::Let => let_(sh, src, offset, operands),
            Self::Bracket | Self::Test => Ok(test::run(sh, src, offset, argv)),
        }
    }
}

/// The options at the start of `args`, as dash reads them: each argument that starts with `-`
/// gives its letters, `--` ends the options, and `-` alone is an operand. Gives the letters in
/// order and the operands, or `None` after it reports a letter that is not in `valid`.
pub(super) fn options<'a>(
    src: &str,
    offset: usize,
    name: &str,
    args: &'a [Vec<u8>],
    valid: &[u8],
) -> Option<(Vec<u8>, &'a [Vec<u8>])> {
    split_options(args, valid)
        .map_err(|bad| {
            let bad = char::from(bad);
            report(src, offset, format_args!("{name}: Illegal option -{bad}"));
        })
        .ok()
}

/// The letters of the options at the start of `args` and the operands after them, or the first
/// letter that is not in `valid`.
pub(crate) fn split_options<'a>(
    args: &'a [Vec<u8>],
    valid: &[u8],
) -> Result<(Vec<u8>, &'a [Vec<u8>]), u8> {
    let mut letters = Vec::new();
    let mut rest = args;
    while let Some((arg, tail)) = rest.split_first() {
        match arg.as_slice() {
            b"--" => return Ok((letters, tail)),
            [b'-', given @ ..] if !given.is_empty() => {
                if let Some(&bad) = given.iter().find(|letter| !valid.contains(letter)) {
                    return Err(bad);
                }
                letters.extend_from_slice(given);
            }
            _ => break,
        }
        rest = tail;
    }
    Ok((letters, rest))
}

/// Writes `text` to standard output. Gives 1 and reports it when that fails, also for a closed
/// descriptor, which `io::stdout` does not report.
pub(super) fn write_out(src: &str, offset: usize, name: &str, text: &[u8]) -> u8 {
    match sys::write_stdout(text) {
        Ok(()) => 0,
        Err(err) => {
            report(src, offset, format_args!("{name}: write error: {}", sys::error_text(&err)));
            1
        }
    }
}

/// Reports an error of a special built-in (XCU 2.8.1).
fn fail(src: &str, offset: usize, message: impl std::fmt::Display) -> Exec {
    report(src, offset, message);
    Err(Flow::Error(2))
}

/// `. file [argument...]`: runs the commands of `file` in the shell, with the arguments, if there
/// are any, as the positional parameters (bash). A `file` with no `/` is searched in the
/// folders of `PATH` only, as in dash, and a file that is not readable is passed over. A `return` ends
/// the file. An error in the file ends it with its status, in an interactive shell.
fn dot(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> Exec {
    let Some(name) = args.first() else {
        return Ok(0);
    };
    let shown = String::from_utf8_lossy(name);
    let path = if name.contains(&b'/') {
        PathBuf::from(OsStr::from_bytes(name))
    } else {
        let dirs = sh.var(b"PATH").unwrap_or(sys::default_path());
        let found = dirs.split(|&b| b == b':').find_map(|dir| {
            let dir = if dir.is_empty() { b"." } else { dir };
            let path = Path::new(OsStr::from_bytes(dir)).join(OsStr::from_bytes(name));
            (sys::is_regular(&path) && std::fs::File::open(&path).is_ok()).then_some(path)
        });
        let Some(path) = found else {
            return fail(src, offset, format_args!(".: {shown}: not found"));
        };
        path
    };
    let text = match std::fs::read(&path).map(String::from_utf8) {
        Ok(Ok(text)) => text,
        Ok(Err(_)) => return fail(src, offset, format_args!(".: {shown}: not valid UTF-8")),
        Err(err) => {
            let err = sys::error_text(&err);
            return fail(src, offset, format_args!(".: cannot open {shown}: {err}"));
        }
    };
    let extra = args.get(1..).filter(|extra| !extra.is_empty()).map(<[_]>::to_vec);
    let positional = extra.map(|extra| std::mem::replace(&mut sh.positional, extra));
    let result = script::run_sourced(sh, &path, text);
    if let Some(positional) = positional {
        sh.positional = positional;
    }
    match result {
        Err(Flow::Return(status)) => Ok(status),
        // An interactive shell does not exit for it (XCU 2.8.1); as in bash, only the file ends.
        Err(Flow::Error(status) | Flow::Fatal(status)) if sh.options.interactive => Ok(status),
        result => result,
    }
}

/// `eval [argument...]`: runs the arguments, joined with spaces, as commands in the shell.
fn eval(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> Exec {
    match String::from_utf8(args.join(&b' ')) {
        Ok(text) => script::run_text(sh, text),
        Err(_) => fail(src, offset, "eval: the text is not valid UTF-8"),
    }
}

/// `lua chunk`: runs the Lua chunk in the state of `config.lua`.
fn lua(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> Exec {
    let message = match args {
        _ if sh.options.restricted => "off in restricted mode",
        _ if !sys::is_interactive_shell() => "only in an interactive shell",
        [chunk] => return crate::lua::run(sh, "=lua", chunk),
        _ => "usage: lua chunk",
    };
    report(src, offset, format_args!("lua: {message}"));
    Ok(2)
}

/// `let expression...`: the status is 0 when the value of the last one is not 0, as in `(( ))`.
fn let_(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> Exec {
    if sh.options.posix {
        report(src, offset, "let: off in posix mode");
        return Ok(2);
    }
    let mut value = None;
    for arg in args {
        let result = arith::number(sh, arg, true);
        value = arith::checked(src, offset, result)?;
        if value.is_none() {
            break;
        }
    }
    Ok(u8::from(!value.is_some_and(Number::is_true)))
}

/// `doc [name]`: the `## name: text` lines of the files that were read and the `desc` of the Lua
/// commands, as `name  text`, sorted; with a name, that one.
fn doc(sh: &Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    let line = |(name, text): (&Vec<u8>, &Vec<u8>)| [name, b"  ".as_slice(), text, b"\n"].concat();
    match args {
        [] => write_out(src, offset, "doc", &sh.docs.iter().flat_map(line).collect::<Vec<_>>()),
        [name] => {
            if let Some(entry) = sh.docs.get_key_value(name) {
                return write_out(src, offset, "doc", &line(entry));
            }
            let name = String::from_utf8_lossy(name);
            report(src, offset, format_args!("doc: {name}: no text"));
            1
        }
        _ => {
            report(src, offset, "doc: usage: doc [name]");
            2
        }
    }
}

/// The usage in psh of each built-in with options that bash-completion asks `help` about.
const USAGES: [&str; 10] = [
    "bind [-vV]",
    "cd [-LPe] [dir]",
    "complete [-abcdefgjksuvprDEI] [-o o] [-A a] [-W w] [-F f] [-C c] [-X x] [-P p] [-S s]",
    "declare [-aAfFgiprx] [name[=value]...]",
    "export [-p] [name[=value]...]",
    "hash [-dpr] [name...]",
    "help [-s] name...",
    "kill [-ls] [signal] [pid|job]...",
    "pwd [-LP]",
    "ulimit [-HSacdflmnprstvw] [limit]",
];

/// `help [-s] name...` of bash for [`USAGES`]; without `-s` also a line for each option letter.
fn help(src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    let Some((letters, names)) = options(src, offset, "help", args, b"s") else {
        return 2;
    };
    let (mut text, mut status) = (String::new(), 0);
    for name in names {
        let name = String::from_utf8_lossy(name);
        let mut usages = USAGES.iter().filter_map(|usage| usage.split_once(' '));
        let Some((_, usage)) = usages.find(|(known, _)| *known == name) else {
            report(src, offset, format_args!("help: {name}: no help text"));
            status = 1;
            continue;
        };
        text.extend([&*name, ": ", &name, " ", usage, "\n"]);
        let flags = usage.strip_prefix("[-").and_then(|rest| rest.split_once(']'));
        let flags = flags.filter(|_| letters.is_empty()).map_or("", |(flags, _)| flags);
        text.extend(flags.chars().map(|flag| format!("  -{flag}\n")));
    }
    status.max(write_out(src, offset, "help", text.as_bytes()))
}

/// The option letters of `command`.
pub(crate) const COMMAND_OPTIONS: &[u8] = b"pvV";

/// `command [-p] [-v|-V] name [argument...]`: runs the built-in or the program `name` with no
/// search for a function, or with `-v` or `-V` says how `name` is read. A special built-in loses
/// its special properties, so its errors do not end the shell. `-p` searches the default path.
/// `builtin name [argument...]`: runs the built-in `name`, never a function or alias of that name.
fn builtin(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> Exec {
    let Some(name) = args.first() else {
        return Ok(0);
    };
    let Some(found) = Builtin::find_in(sh, name) else {
        report(
            src,
            offset,
            format_args!("builtin: {}: not a shell builtin", String::from_utf8_lossy(name)),
        );
        return Ok(1);
    };
    match found.run(sh, src, offset, args) {
        Err(Flow::Error(status)) => Ok(status),
        result => result,
    }
}

fn command(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> Exec {
    let Some((letters, args)) = options(src, offset, "command", args, COMMAND_OPTIONS) else {
        return Ok(2);
    };
    let Some(name) = args.first() else {
        return Ok(0);
    };
    let default_path = letters.contains(&b'p');
    if letters.iter().any(|letter| matches!(letter, b'v' | b'V')) {
        let verbose = letters.contains(&b'V');
        let (text, status) =
            search::describe(sh, std::slice::from_ref(name), (verbose, false), default_path);
        return Ok(status.max(write_out(src, offset, "command", &text)));
    }
    if let Some(builtin) = Builtin::find_in(sh, name) {
        return match builtin.run(sh, src, offset, args) {
            Err(Flow::Error(status)) => Ok(status),
            result => result,
        };
    }
    if sh.commands.contains(name) {
        return crate::lua::command(sh, name, args.get(1..).unwrap_or_default());
    }
    let path =
        if default_path { search::default_search(sh, name) } else { crate::exec::search(sh, name) };
    Ok(run_found(sh, src, offset, args, path, &[], false))
}

/// `break [n]` and `continue [n]`: `flow` for `n` loops, cut to the loop depth. Outside a loop
/// nothing happens.
fn leave(
    sh: &Shell,
    src: &str,
    offset: usize,
    name: &str,
    args: &[Vec<u8>],
    flow: fn(u32) -> Flow,
) -> Exec {
    let count = match args.first().map(|arg| (arg, parse_level(arg))) {
        None => 1,
        Some((_, Some(count))) => count,
        Some((arg, None)) => {
            let arg = String::from_utf8_lossy(arg);
            return fail(src, offset, format_args!("{name}: Illegal number: {arg}"));
        }
    };
    if sh.loop_depth == 0 {
        return Ok(0);
    }
    Err(flow(count.min(sh.loop_depth)))
}

/// The value of a run of decimal digits that is 1 or more. A value too big for `u32` is the
/// maximum, as the depth cuts it anyway.
fn parse_level(arg: &[u8]) -> Option<u32> {
    if arg.is_empty() || !arg.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let value = arg
        .iter()
        .fold(0_u32, |acc, &b| acc.saturating_mul(10).saturating_add(u32::from(b - b'0')));
    (value > 0).then_some(value)
}

/// `exec [command [argument...]]`: replaces the shell with `command`. When that fails, the shell
/// exits with 127 or 126, unless it is interactive (XCU 2.8.1).
fn exec(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> Exec {
    if args.is_empty() {
        return Ok(0);
    }
    let program = program(sh, args);
    sh.helpers.kill_all();
    jobs::release(sh);
    let listened = sh.ipc.is_open();
    trap::set_interactive(sh, false);
    let status = exec_external(src, offset, &program);
    if sh.options.interactive {
        jobs::monitor(sh);
        trap::set_interactive(sh, true);
        if listened {
            ipc::open(sh);
        }
        return Ok(status);
    }
    Err(Flow::Exit(status))
}

/// `exit [n]`: the shell exits with `n` modulo 256, or with the last status. With stopped jobs
/// the first `exit` only warns.
fn exit(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> Exec {
    if jobs::warn_stopped(sh) {
        return Ok(0);
    }
    Err(status_operand(sh, src, offset, "exit", args).map_or_else(|flow| flow, Flow::Exit))
}

/// The status that the first operand of `exit` or `return` gives: the last status when there is
/// no operand. A bad number ends the shell with 2.
fn status_operand(
    sh: &Shell,
    src: &str,
    offset: usize,
    name: &str,
    args: &[Vec<u8>],
) -> Result<u8, Flow> {
    let Some(arg) = args.first() else {
        return Ok(sh.trap_status.unwrap_or(sh.status));
    };
    parse_status(arg).ok_or_else(|| {
        report(src, offset, format_args!("{name}: {}: bad number", String::from_utf8_lossy(arg)));
        Flow::Error(2)
    })
}

/// The value of a non-empty run of decimal digits, modulo 256.
fn parse_status(arg: &[u8]) -> Option<u8> {
    if arg.is_empty() {
        return None;
    }
    arg.iter().try_fold(0_u8, |acc, &b| {
        let digit = b.is_ascii_digit().then(|| b - b'0')?;
        Some(acc.wrapping_mul(10).wrapping_add(digit))
    })
}
