//! The executor: runs the syntax tree (XCU 2.9).

use std::ffi::{CStr, CString, OsStr};
use std::fs::File;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::fd::{AsFd, AsRawFd, OwnedFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::FileTypeExt;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::Ordering;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use psh_syntax::{
    AndOr, AndOrOp, ArithmeticFor, Assignment, AssignmentValue, CaseClause, CaseTerminator,
    Command, CompoundCommand, CompoundKind, ForClause, IfClause, Join, List, LoopClause, Pipeline,
    Redirect, STACK_RAN_OUT, SimpleCommand, SimpleItem, Word, WordPart,
};
use serde_json::json;

use crate::arith::Number;
use crate::array::Item;
use crate::builtin::test::conditional;
use crate::builtin::{Builtin, jobs, limits, trap};
use crate::bytes::lines_for;
#[cfg(feature = "data")]
use crate::data;
use crate::expand::{Mode, expand, expand_assignment, expand_body, expand_single};
use crate::field::Field;
use crate::pattern::Pattern;
use crate::shell::{
    Exec, Flow, Frame, Function, Key, Options, Saved, Shell, Value, child_status, deeper,
    enough_stack, is_name, json_exit, position, ran_out, report, report_limit, report_timeout,
    too_deep, write_report,
};
use crate::sys::{Change, Resource};
use crate::{arith, array, assist, brace, guard, lua, policy, prompt, redir, script, sys};

/// The trace of `--trace` or `--trace-fd`. A global, so that a script with no `#!` that the
/// shell runs itself writes its lines too, and so that the exec path can write them.
static TRACE: OnceLock<Mutex<Trace>> = OnceLock::new();

/// The end of the run of `--timeout` and the time of `--cmd-timeout`. Globals, as the trace.
pub(crate) static RUN_END: OnceLock<Instant> = OnceLock::new();
pub(crate) static CMD_TIMEOUT: OnceLock<Duration> = OnceLock::new();

/// The write end of the pipe where a script that the end of the run cut leaves a mark, for the
/// shell that reports the timeout (a late wake of that shell can not tell it from `exit 124`).
pub(crate) static RUN_MARK: OnceLock<OwnedFd> = OnceLock::new();

/// The bytes of `--max-output`, and the file of the standard output that the shell got: only
/// output that goes there is capped.
pub(crate) static MAX_OUTPUT: OnceLock<(u64, Option<(u64, u64)>)> = OnceLock::new();

/// The time from `SIGTERM` to `SIGKILL` after a timeout.
pub(crate) const GRACE: Duration = Duration::from_secs(2);

struct Trace {
    file: File,

    /// A line could not be written: no more lines follow, so that none joins a part of it.
    failed: bool,

    /// The lines of the commands that did not end, the innermost one last. A child has the ones of
    /// its parent too.
    open: Vec<Line>,
}

/// The trace line of a command that runs in the process `pid`.
struct Line {
    pid: i32,
    argv: Vec<String>,
    cwd: String,
    start: u128,
    clock: Instant,
}

/// Runs the and-or lists of `list` in order (XCU 2.9.3).
pub(crate) fn run_list(sh: &mut Shell, src: &str, list: &List) -> Exec {
    for item in &list.items {
        sh.status = if item.asynchronous {
            run_async(sh, src, &item.and_or)?
        } else {
            run_and_or(sh, src, &item.and_or)?
        };
    }
    Ok(sh.status)
}

/// Starts `and_or` in a child and does not wait for it (XCU 2.9.3.1). With job control off, the
/// child ignores SIGINT and SIGQUIT, and its standard input is `/dev/null`.
fn run_async(sh: &mut Shell, src: &str, and_or: &AndOr) -> Exec {
    let job_control = sh.job_control;
    let group = jobs::group(sh, 0, false);
    let started = sys::spawn(group, || {
        trap::in_child(sh, |sh| {
            if !job_control {
                sys::ignore_interrupts();
                let null = File::open("/dev/null").and_then(|null| sys::move_fd(null.into(), 0));
                if let Err(err) = null {
                    report(src, and_or.span.start, format_args!("/dev/null: {err}"));
                    return Ok(2);
                }
            }
            sh.exec_last = has_lone_end(and_or);
            sh.async_pid = sys::pid();
            run_and_or(sh, src, and_or)
        })
    });
    match started {
        Ok(child) => {
            sh.last_bg = Some(child.id());
            let text = src.get(and_or.span.start..and_or.span.end).unwrap_or_default();
            let index = jobs::add(sh, &[child.id()], text.to_owned(), true);
            if sh.options.interactive && sh.job_control {
                let number = sh.jobs.get(index).map_or(0, |job| job.number);
                drop(io::stderr().write_all(format!("[{number}] {}\n", child.id()).as_bytes()));
            }
            drop(child);
            Ok(0)
        }
        Err(err) => fork_failed(sh, src, and_or.span.start, &err),
    }
}

/// True when a child shell that runs `command` last can become that command: a simple command
/// (replaced by its program) or a subshell (which is then the child itself).
fn is_lone(command: &Command) -> bool {
    match command {
        Command::Simple(_) => true,
        Command::Compound(compound) => matches!(compound.kind, CompoundKind::Subshell(_)),
        Command::Function(_) => false,
    }
}

/// True when a child shell that runs `and_or` has nothing to do after its last command: one
/// command, or a pipeline whose last command the child runs itself (`run_children`).
fn has_lone_end(and_or: &AndOr) -> bool {
    let pipeline = &and_or.first;
    and_or.rest.is_empty()
        && !pipeline.negated
        && match pipeline.commands.as_slice() {
            [command] => is_lone(command),
            commands => !commands.is_empty(),
        }
}

/// True when `list` is one such and-or list that runs in the foreground.
pub(crate) fn is_lone_list(list: &List) -> bool {
    matches!(list.items.as_slice(), [item] if !item.asynchronous && has_lone_end(&item.and_or))
}

/// Runs the pipelines of `and_or`, each one only when the status before it permits (XCU 2.9.3.2).
fn run_and_or(sh: &mut Shell, src: &str, and_or: &AndOr) -> Exec {
    sh.status = run_pipeline(sh, src, &and_or.first, and_or.rest.is_empty())?;
    for (index, (op, pipeline)) in and_or.rest.iter().enumerate() {
        let run = match op {
            AndOrOp::And => sh.status == 0,
            AndOrOp::Or => sh.status != 0,
        };
        if run {
            sh.status = run_pipeline(sh, src, pipeline, index + 1 == and_or.rest.len())?;
        }
    }
    Ok(sh.status)
}

/// Runs `run` with `set -e` ignored when `ignored` is true (XCU 2.8.1): its status is tested.
fn with_errexit_ignored(
    sh: &mut Shell,
    ignored: bool,
    run: impl FnOnce(&mut Shell) -> Exec,
) -> Exec {
    let before = sh.errexit_ignored;
    sh.errexit_ignored |= ignored;
    let result = run(sh);
    sh.errexit_ignored = before;
    result
}

/// Runs a pipeline (XCU 2.9.2). A single command runs in the shell; each command of a longer
/// pipeline runs in a child. `last` is true for the last pipeline of its and-or list: only its
/// failure, and only when it is not negated, ends a shell with `set -e`.
fn run_pipeline(sh: &mut Shell, src: &str, pipeline: &Pipeline, last: bool) -> Exec {
    let ignored = pipeline.negated || !last;
    if sh.job_control {
        let text = src.get(pipeline.span.start..pipeline.span.end).unwrap_or_default();
        text.clone_into(&mut sh.job_text);
    }
    let outer = sh.process_fds.len();
    // The command whose status the pipeline has.
    let mut source = pipeline.commands.last();
    let result = with_errexit_ignored(sh, ignored, |sh| match pipeline.commands.as_slice() {
        [command] => run_command(sh, src, command),
        _ if policy::pipeline(sh, src, pipeline.span) => Ok(1),
        #[cfg(feature = "data")]
        _ if pipeline.joins.contains(&Join::Data) => data::run(sh, src, pipeline, &mut source),
        #[cfg(not(feature = "data"))]
        _ if pipeline.joins.contains(&Join::Data) => {
            let message = "structured pipelines need a psh built with data";
            report(src, pipeline.span.start, message);
            Ok(2)
        }
        commands => run_children(sh, src, commands, None, &mut source),
    });
    // The names of process substitutions end with their command.
    sh.process_fds.drain(outer..).for_each(sys::close);
    sh.process_pids.retain(|&pid| match sys::wait_pid(pid, false, false) {
        sys::Waited::Running => true,
        // `wait` can still ask for the status.
        sys::Waited::Changed(change) => {
            sh.reported.insert(pid, change);
            false
        }
        sys::Waited::Interrupted | sys::Waited::NotChild => false,
    });
    sh.helpers.reap();
    let status = result?;
    sh.status = if pipeline.negated { u8::from(status == 0) } else { status };
    trap::run_pending(sh)?;
    if ignored {
        return Ok(sh.status);
    }
    errexit(sh, src, source, pipeline.commands.len() == 1, sh.status)
}

/// Ends the shell when `set -e` is on and `status` is a failure (XCU 2.8.1). `command` has the
/// status, and `lone` is true when the shell checks it alone, not as part of a longer pipeline.
/// Most compound commands end with the status of a command inside them, which was checked.
fn errexit(sh: &Shell, src: &str, command: Option<&Command>, lone: bool, status: u8) -> Exec {
    let checked = match command {
        Some(Command::Compound(compound)) if lone => {
            use CompoundKind::{Arithmetic, Subshell, Test};
            matches!(compound.kind, Subshell(_) | Arithmetic(_) | Test(_))
        }
        _ => true,
    };
    if sh.options.errexit && !sh.errexit_ignored && checked && status != 0 {
        let text = match command {
            Some(Command::Simple(simple)) => src.get(simple.span.start..simple.span.end),
            _ => None,
        };
        let offset = command.map_or(0, |c| c.span().start);
        json_exit(sh, src, offset, text.unwrap_or_default(), status);
        sh.errexited.set(true);
        return Err(Flow::Exit(status));
    }
    Ok(status)
}

/// Runs each command in a child, the output of each one connected to the input of the next. The
/// first one reads `input`, when there is one.
/// Gives the status of the last one, or 2 when a pipe or a child could not be made. The shell runs
/// the last command itself when it is a child that has only this pipeline to run (`exec_last`),
/// and with `lastpipe` and no job control. With `lastpipe`, an `exit`, a `return`, an error or a
/// `set -e` failure of that command does not wait for the others, as in bash.
pub(crate) fn run_children<'a>(
    sh: &mut Shell,
    src: &str,
    commands: &'a [Command],
    mut input: Option<OwnedFd>,
    source: &mut Option<&'a Command>,
) -> Exec {
    // The last command can change it, for the pipelines after this one.
    let pipefail = sh.options.pipefail;
    // With pipefail the shell must stay to wait for the others: the program would replace it.
    let own_last = std::mem::take(&mut sh.exec_last) && !pipefail;
    let lastpipe = sh.options.lastpipe && !sh.options.posix && !sh.job_control;
    let mut own_result = None;
    let mut children = Vec::new();
    let mut failed = false;
    let mut forked = Ok(0);
    for (index, command) in commands.iter().enumerate() {
        let (next_input, output) = if index + 1 < commands.len() {
            match sys::pipe() {
                Ok((read, write)) => (Some(read), Some(write)),
                Err(err) => {
                    report(src, command.span().start, format_args!("pipe: {err}"));
                    failed = true;
                    break;
                }
            }
        } else {
            (None, None)
        };
        let next_raw = next_input.as_ref().map(AsRawFd::as_raw_fd);
        let stdin = input.take();
        if own_last && index + 1 == commands.len() {
            if let Some(fd) = stdin
                && let Err(err) = sys::move_fd(fd, 0)
            {
                report(src, command.span().start, format_args!("pipe: {err}"));
                failed = true;
                break;
            }
            sh.exec_last = is_lone(command);
            let result = run_command(sh, src, command);
            // Without `lastpipe`, the child waits for the others before it ends with this status.
            own_result = Some(if lastpipe { result } else { Ok(child_status(result)) });
            break;
        }
        if lastpipe
            && index + 1 == commands.len()
            && let Some(fd) = stdin
        {
            let offset = command.span().start;
            let result = redir::with_input(sh, src, offset, fd, |sh| run_command(sh, src, command));
            own_result = Some(result);
            break;
        }
        // The job gets the terminal with its last command: a Ctrl-C before that would miss the rest.
        let last = index + 1 == commands.len();
        let group = jobs::group(sh, children.first().map_or(0, sys::Child::id), last);
        let started = sys::spawn(group, || {
            if let Some(fd) = next_raw {
                sys::close(fd);
            }
            for (fd, target) in [(stdin, 0), (output, 1)] {
                if let Some(fd) = fd
                    && let Err(err) = sys::move_fd(fd, target)
                {
                    report(src, command.span().start, format_args!("pipe: {err}"));
                    return 2;
                }
            }
            trap::in_child(sh, |sh| {
                sh.exec_last = is_lone(command);
                run_command(sh, src, command)
            })
        });
        match started {
            Ok(child) => children.push(child),
            Err(err) => {
                forked = fork_failed(sh, src, command.span().start, &err);
                break;
            }
        }
        input = next_input;
    }
    let offset = commands.last().map_or(0, |c| c.span().start);
    let mut status = 0;
    if lastpipe {
        let last = commands.last();
        own_result = own_result.map(|r| r.and_then(|code| errexit(sh, src, last, true, code)));
        if let Some(Err(flow)) = own_result
            && !matches!(flow, Flow::Break(_) | Flow::Continue(_))
        {
            // The others run on; a later pipeline reaps the ones that ended.
            sh.process_pids.extend(children.iter().map(sys::Child::id));
            return Err(flow);
        }
    }
    // As in bash, only the end of the last command has a message.
    let last = commands.last().filter(|_| children.len() == commands.len());
    let text = || last.and_then(|command| src.get(command.span().start..command.span().end));
    let waited = wait_foreground(sh, src, offset, || text().map(str::to_owned), children);
    forked?;
    // A `break` or `continue` in the last command goes on after the children end.
    let statuses = waited.into_iter().chain(own_result.transpose()?);
    for (command, child_status) in commands.iter().zip(statuses) {
        if child_status != 0 || !pipefail {
            status = child_status;
            *source = Some(command);
        }
    }
    Ok(if failed { 2 } else { status })
}

pub(crate) fn run_command(sh: &mut Shell, src: &str, command: &Command) -> Exec {
    let result = match command {
        Command::Simple(simple) => run_simple(sh, src, simple),
        Command::Compound(compound) => run_compound(sh, src, compound),
        Command::Function(definition) => {
            let name = definition.name.as_bytes();
            let start = definition.span.start;
            if policy::forbid(sh, src, start, "a function definition") {
                return Ok(1);
            }
            if sh.options.posix && (definition.keyword || !is_name(name)) {
                report(src, definition.span.start, "this function definition is off in posix mode");
                return Err(Flow::Fatal(2));
            }
            if guard::definition(sh, src, definition) {
                return Ok(1);
            }
            // dash rejects these names when it parses the definition (XCU 2.9.5); bash accepts
            // them, and psh does so for the `function` form only, out of posix mode.
            let special = Builtin::find(name).is_some_and(Builtin::is_special);
            if special && (sh.options.posix || !definition.keyword) {
                report(src, definition.span.start, "syntax error: Bad function name");
                return Err(Flow::Fatal(2));
            }
            if sh.options.hashall {
                hash_commands(sh, &definition.body);
            }
            // With no script and no sourced file, bash gives `main` or `$0`.
            let file = match sh.calls.last() {
                Some((_, file)) => Rc::clone(file),
                None if sh.options.interactive => Rc::from(&b"main"[..]),
                None => Rc::from(&*sh.name),
            };
            let function = Function {
                body: Rc::clone(&definition.body),
                src: shared_src(sh, src),
                name: Rc::from(name),
                file,
            };
            drop(sh.functions.insert(name.to_vec(), Rc::new(function)));
            Ok(0)
        }
    };
    settle(sh, src, command.span().start, Some(command), result)
}

/// The result of `command` at `offset`, which ended with `result`: the error of a stack that ran out and the
/// line of a refusal are written here. Code that expands words with no command around it ends here too.
pub(crate) fn settle(
    sh: &Shell,
    src: &str,
    offset: usize,
    command: Option<&Command>,
    result: Exec,
) -> Exec {
    if !STACK_RAN_OUT.get() {
        return policy::settle(src, offset, result);
    }
    let word = if let Some(Command::Simple(one)) = command { command_word(one) } else { None };
    let name = word.and_then(|word| src.get(word.span.start..word.span.end));
    policy::settle(src, offset, ran_out(sh, src, offset, name.map(str::as_bytes)))
}

/// With `set -h`, looks up the programs that `body` names with a literal word when the function is
/// defined, so that `hash` lists them (XCU `set`).
fn hash_commands(sh: &mut Shell, body: &CompoundCommand) {
    for item in lists(&body.kind).into_iter().flat_map(|list| &list.items) {
        let rest = item.and_or.rest.iter().map(|(_, pipeline)| pipeline);
        for command in std::iter::once(&item.and_or.first).chain(rest).flat_map(|p| &p.commands) {
            match command {
                Command::Simple(simple) => {
                    if let Some([WordPart::Literal(_, name)]) =
                        command_word(simple).map(|word| word.parts.as_slice())
                        && Builtin::find(name.as_bytes()).is_none()
                        && !sh.functions.contains_key(name.as_bytes())
                        && !sh.commands.contains(name.as_bytes())
                    {
                        drop(search(sh, name.as_bytes()));
                    }
                }
                Command::Compound(compound) => hash_commands(sh, compound),
                Command::Function(_) => {}
            }
        }
    }
}

/// The word that names the command `simple`.
pub(crate) fn command_word(simple: &SimpleCommand) -> Option<&Word> {
    simple.items.iter().find_map(|part| match part {
        SimpleItem::Word(word) => Some(word),
        SimpleItem::Assignment(_) | SimpleItem::Redirect(_) => None,
    })
}

/// The command lists of a compound command.
pub(crate) fn lists(kind: &CompoundKind) -> Vec<&List> {
    match kind {
        CompoundKind::BraceGroup(list) | CompoundKind::Subshell(list) => vec![list],
        CompoundKind::Always { body, always } => vec![body, always],
        CompoundKind::For(clause) => vec![&clause.body],
        CompoundKind::Case(clause) => clause.items.iter().filter_map(|i| i.body.as_ref()).collect(),
        CompoundKind::If(clause) => {
            let elifs = clause.elifs.iter().flat_map(|(cond, then)| [cond, then]);
            [&clause.condition, &clause.then_body]
                .into_iter()
                .chain(elifs)
                .chain(&clause.else_body)
                .collect()
        }
        CompoundKind::While(clause) | CompoundKind::Until(clause) => {
            vec![&clause.condition, &clause.body]
        }
        CompoundKind::ArithmeticFor(clause) => vec![&clause.body],
        CompoundKind::Arithmetic(_) | CompoundKind::Test(_) => Vec::new(),
    }
}

/// The `Rc` of a stored function whose source text is `src`, or a new one, so that all functions
/// of one source text share one copy. A script read from standard input grows line by line, so
/// there each definition after more lines makes a new copy.
fn shared_src(sh: &Shell, src: &str) -> Rc<str> {
    let same = |f: &&Rc<Function>| *f.src == *src;
    sh.functions.values().find(same).map_or_else(|| Rc::from(src), |f| Rc::clone(&f.src))
}

/// Calls `function` with the arguments `args`. The positional parameters and the loop depth are
/// restored after the call, as are the variables that it made local, and a `return` ends it.
pub(crate) fn call(sh: &mut Shell, function: &Function, args: &[Vec<u8>]) -> Exec {
    let positional = std::mem::replace(&mut sh.positional, args.to_vec());
    let loop_depth = std::mem::replace(&mut sh.loop_depth, 0);
    // A `return` in a function ends the function, not the trap action, so it keeps `$?`
    // (XCU `return`). shortcut: `exit` in a function that a trap calls uses `$?` too; give it the
    // trap status when a test needs it.
    let trap_status = sh.trap_status.take();
    sh.frames.push(Frame { options: (sh.options, false), ..Frame::default() });
    sh.calls.push((Rc::clone(&function.name), Rc::clone(&function.file)));
    let holes = sh.funcname_holes.len();
    let result = run_compound(sh, &function.src, &function.body);
    // The EXIT trap sees the locals and the calls of the functions that `exit` ends.
    if !matches!(result, Err(Flow::Exit(_))) {
        sh.return_call(holes);
        let Frame { vars, getopts, options, traps, .. } = sh.frames.pop().unwrap_or_default();
        restore(sh, vars);
        sh.getopts = getopts.unwrap_or(sh.getopts);
        if let (options, true) = options {
            // Job control and the locale have a state outside the options.
            let Options { monitor, bytes, .. } = sh.options;
            sh.options = Options { monitor, bytes, ..options };
        }
        if let Some(traps) = traps {
            trap::restore(sh, &traps);
        }
    }
    sh.trap_status = trap_status;
    sh.positional = positional;
    sh.loop_depth = loop_depth;
    match result {
        Err(Flow::Return(status)) => Ok(status),
        other => other,
    }
}

/// Runs a compound command (XCU 2.9.4).
fn run_compound(sh: &mut Shell, src: &str, compound: &CompoundCommand) -> Exec {
    let offset = compound.span.start;
    deeper(sh, src, offset, None)?;
    if matches!(compound.kind, CompoundKind::Subshell(_))
        && policy::forbid(sh, src, offset, "a subshell")
    {
        return Ok(1);
    }
    let redirects: Vec<&Redirect> = compound.redirects.iter().collect();
    let redirects = redir::expand(sh, src, &redirects)?;
    match &compound.kind {
        CompoundKind::BraceGroup(list) => {
            redir::with_saved(sh, src, &redirects, false, |sh| run_list(sh, src, list))
        }
        CompoundKind::Always { body, always } => {
            redir::with_saved(sh, src, &redirects, false, |sh| {
                let result = run_list(sh, src, body);
                // `exit` leaves the shell with no cleanup, as in zsh. After too many levels the list could go
                // down again from each one of them.
                if matches!(result, Err(Flow::Exit(_) | Flow::TooDeep)) {
                    return result;
                }
                run_list(sh, src, always)?;
                result
            })
        }
        CompoundKind::Arithmetic(text) => redir::with_saved(sh, src, &redirects, false, |sh| {
            let value = arith::command(sh, src, offset, text)?;
            Ok(u8::from(!value.is_some_and(Number::is_true)))
        }),
        CompoundKind::Subshell(list) => {
            // A child that has only this subshell to run is the subshell, so that its ID is the
            // one that `$!` and `kill` use.
            let direct = std::mem::take(&mut sh.exec_last);
            let group = jobs::group(sh, 0, true);
            let mut child = || {
                sh.stdout_moved |= sh.redirect_fds.contains(&1);
                if let Err(result) = redir::apply(sh, src, &redirects, false) {
                    return child_status(result);
                }
                trap::in_child(sh, |sh| {
                    sh.exec_last = is_lone_list(list);
                    run_list(sh, src, list)
                })
            };
            if direct {
                return Ok(child());
            }
            match sys::spawn(group, child) {
                Ok(child) => {
                    let text = || src.get(offset..compound.span.end).map(str::to_owned);
                    Ok(wait_foreground(sh, src, offset, text, vec![child]).pop().unwrap_or(2))
                }
                Err(err) => fork_failed(sh, src, offset, &err),
            }
        }
        CompoundKind::For(clause) => redir::with_saved(sh, src, &redirects, false, |sh| {
            in_loop(sh, |sh| run_for(sh, src, clause))
        }),
        CompoundKind::Case(clause) => {
            redir::with_saved(sh, src, &redirects, false, |sh| run_case(sh, src, clause))
        }
        CompoundKind::If(clause) => {
            redir::with_saved(sh, src, &redirects, false, |sh| run_if(sh, src, clause))
        }
        CompoundKind::While(clause) => redir::with_saved(sh, src, &redirects, false, |sh| {
            in_loop(sh, |sh| run_while(sh, src, clause, true))
        }),
        CompoundKind::Until(clause) => redir::with_saved(sh, src, &redirects, false, |sh| {
            in_loop(sh, |sh| run_while(sh, src, clause, false))
        }),
        CompoundKind::Test(test) => redir::with_saved(sh, src, &redirects, false, |sh| {
            if sh.options.posix {
                report(src, offset, "`[[` is off in posix mode");
                return Err(Flow::Fatal(2));
            }
            match conditional(sh, src, offset, test) {
                Err(Flow::Error(status)) => Ok(status),
                result => result.map(|truth| u8::from(!truth)),
            }
        }),
        CompoundKind::ArithmeticFor(clause) => {
            redir::with_saved(sh, src, &redirects, false, |sh| {
                in_loop(sh, |sh| run_arithmetic_for(sh, src, offset, clause))
            })
        }
    }
}

/// Runs the body of the first item with a pattern that matches the subject, with `;&` the bodies
/// after it, and with `;;&` goes on with the tests. The patterns expand in order and only up to a
/// match (XCU 2.9.4.3).
fn run_case(sh: &mut Shell, src: &str, clause: &CaseClause) -> Exec {
    let subject = expand_single(sh, src, &clause.subject)?;
    let text = subject.parts().0;
    let (mut status, mut falls) = (0, false);
    for item in &clause.items {
        let mut found = falls;
        for word in &item.patterns {
            if found {
                break;
            }
            let pattern = expand_single(sh, src, word)?;
            let fold = sh.options.nocasematch && !sh.options.posix;
            found = Pattern::new(&pattern, &sh.options).folded(fold).matches(text);
            enough_stack()?;
        }
        if !found {
            continue;
        }
        // A matched item with no commands gives 0 (bash).
        status = match &item.body {
            Some(body) => run_list(sh, src, body)?,
            None => 0,
        };
        match item.terminator {
            Some(CaseTerminator::FallThrough) => falls = true,
            Some(CaseTerminator::Continue) => falls = false,
            Some(CaseTerminator::Break) | None => break,
        }
    }
    Ok(status)
}

/// Runs the `then` body of the first condition that gives 0, else the `else` body. With no body
/// run, the status is 0 (XCU 2.9.4.4).
fn run_if(sh: &mut Shell, src: &str, clause: &IfClause) -> Exec {
    let first = (&clause.condition, &clause.then_body);
    for (condition, body) in std::iter::once(first).chain(clause.elifs.iter().map(|(c, b)| (c, b)))
    {
        if with_errexit_ignored(sh, true, |sh| run_list(sh, src, condition))? == 0 {
            return run_list(sh, src, body);
        }
    }
    clause.else_body.as_ref().map_or(Ok(0), |body| run_list(sh, src, body))
}

/// Runs the body while the condition gives 0 (`while_true`) or not 0 (`until`). The status is
/// that of the last body, or 0 when no body ran or a `break` stopped the loop (XCU 2.9.4.5).
fn run_while(sh: &mut Shell, src: &str, clause: &LoopClause, while_true: bool) -> Exec {
    let mut status = 0;
    loop {
        let condition = with_errexit_ignored(sh, true, |sh| run_list(sh, src, &clause.condition));
        match pass(condition)? {
            Pass::Done(condition) if (condition == 0) != while_true => return Ok(status),
            Pass::Done(_) => {}
            Pass::Continue => continue,
            Pass::Break => return Ok(0),
        }
        match pass(run_list(sh, src, &clause.body))? {
            Pass::Done(body) => status = body,
            Pass::Continue => status = 0,
            Pass::Break => return Ok(0),
        }
    }
}

/// Runs the body once for each word, with the variable set to it. The words are those of the `in`
/// list, or the positional parameters when there is none. The status is that of the last body, or
/// 0 when no body ran or a `break` stopped the loop (XCU 2.9.4.3).
fn run_for(sh: &mut Shell, src: &str, clause: &ForClause) -> Exec {
    let words = match &clause.words {
        Some(words) => {
            let mut fields = Vec::new();
            for word in words {
                fields.extend(brace::fields(sh, src, word)?);
            }
            fields
        }
        None => sh.positional.clone(),
    };
    let mut status = 0;
    for word in words {
        if let Err(err) = sh.set_var(clause.name.as_bytes(), word) {
            report(src, clause.name_span.start, format_args!("{}: {err}", clause.name));
            return Err(Flow::Fatal(2));
        }
        match pass(run_list(sh, src, &clause.body))? {
            Pass::Done(body) => status = body,
            Pass::Continue => status = 0,
            Pass::Break => return Ok(0),
        }
    }
    Ok(status)
}

/// Runs the body while the condition is not 0; an empty one is true. The status is as for
/// [`run_for`], or 1 when an expression is bad, which ends the loop (bash).
fn run_arithmetic_for(sh: &mut Shell, src: &str, offset: usize, clause: &ArithmeticFor) -> Exec {
    let ArithmeticFor { init, condition, step, body } = clause;
    let mut status = 0;
    let mut before = init;
    loop {
        if arith::command(sh, src, offset, before)?.is_none() {
            return Ok(1);
        }
        before = step;
        if !condition.trim().is_empty() {
            match arith::command(sh, src, offset, condition)? {
                None => return Ok(1),
                Some(value) if !value.is_true() => return Ok(status),
                Some(_) => {}
            }
        }
        match pass(run_list(sh, src, body))? {
            Pass::Done(done) => status = done,
            Pass::Continue => status = 0,
            Pass::Break => return Ok(0),
        }
    }
}

/// Runs the loop `run` one loop deeper, for `break` and `continue`.
pub(crate) fn in_loop(sh: &mut Shell, run: impl FnOnce(&mut Shell) -> Exec) -> Exec {
    sh.loop_depth += 1;
    let result = run(sh);
    sh.loop_depth -= 1;
    result
}

/// How a part of one pass of a loop ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Pass {
    /// It ran to the end with this status.
    Done(u8),

    /// `continue` for this loop: the next pass starts.
    Continue,

    /// `break` for this loop: the loop stops.
    Break,
}

/// The pass of a loop that `result` ended. A `break` or `continue` for an outer loop goes up
/// with one loop less.
pub(crate) fn pass(result: Exec) -> Result<Pass, Flow> {
    match result {
        Ok(status) => Ok(Pass::Done(status)),
        Err(Flow::Break(n @ 2..)) => Err(Flow::Break(n - 1)),
        Err(Flow::Break(_)) => Ok(Pass::Break),
        Err(Flow::Continue(n @ 2..)) => Err(Flow::Continue(n - 1)),
        Err(Flow::Continue(_)) => Ok(Pass::Continue),
        Err(flow) => Err(flow),
    }
}

/// The fields of a word. An operand `name=value` of `export` or `readonly`, also behind `command`,
/// expands as an assignment: one field, with no splitting or pathname expansion (XCU 2.9.1.1).
fn operand_fields(
    sh: &mut Shell,
    src: &str,
    word: &Word,
    argv: &[Vec<u8>],
) -> Result<Vec<Vec<u8>>, Flow> {
    let declares = argv
        .iter()
        .find(|arg| !matches!(arg.as_slice(), b"command" | b"unguarded"))
        .is_some_and(|arg| matches!(arg.as_slice(), b"export" | b"readonly"));
    let operand = match word.parts.first() {
        Some(WordPart::Literal(span, text)) => text.split_once('=').map(|pair| (*span, pair)),
        _ => None,
    };
    let assigns = operand.filter(|(_, (name, _))| declares && is_name(name.as_bytes()));
    let Some((span, (name, value))) = assigns else {
        let fields = expand(sh, src, word, Mode::Fields)?;
        return Ok(fields.into_iter().map(Field::into_bytes).collect());
    };
    let mut parts = word.parts.clone();
    if let Some(first) = parts.first_mut() {
        *first = WordPart::Literal(span, value.to_owned());
    }
    let expanded = expand_assignment(sh, src, &Word { span: word.span, parts })?;
    Ok(vec![[name.as_bytes(), b"=", &expanded.into_bytes()].concat()])
}

/// A simple command with no name: the assignments stay in the shell, and the redirections are
/// performed in a subshell. The status is that of the last command substitution, or of the
/// failed redirection (XCU 2.9.1.4).
fn run_nameless(
    sh: &mut Shell,
    src: &str,
    offset: usize,
    assignments: &[&Assignment],
    redirects: &[&Redirect],
) -> Exec {
    let mut redirect_status = 0;
    if !redirects.is_empty() {
        let child = || {
            trap::in_child(sh, |sh| {
                // No command of this child ends here, so an error gets its line here.
                let expanded = match redir::expand(sh, src, redirects) {
                    Ok(expanded) => expanded,
                    Err(flow) => return settle(sh, src, offset, None, Err(flow)),
                };
                if let Err(result) = redir::apply(sh, src, &expanded, false) {
                    return result;
                }
                Ok(sh.subst_status)
            })
        };
        redirect_status = match sys::spawn(None, child) {
            Ok(child) => wait(sh, src, offset, &child).status(),
            Err(err) => return fork_failed(sh, src, offset, &err),
        };
    }
    let assigned = assign(sh, src, assignments)?;
    trace(sh, src, assignments, &[]);
    let status = if assigned == 0 { sh.subst_status } else { assigned };
    Ok(if redirect_status == 0 { status } else { redirect_status })
}

/// Appends the fields of the operand `word` to `argv`.
pub(crate) fn push_words(
    sh: &mut Shell,
    src: &str,
    word: &Word,
    argv: &mut Vec<Vec<u8>>,
) -> Result<(), Flow> {
    for one in brace::words(sh, src, word)?.iter() {
        argv.extend(operand_fields(sh, src, one, argv)?);
    }
    Ok(())
}

/// Runs a simple command (XCU 2.9.1).
fn run_simple(sh: &mut Shell, src: &str, simple: &SimpleCommand) -> Exec {
    let last = std::mem::take(&mut sh.exec_last);
    sh.subst_status = 0;
    // An error that a Lua function caught wrote no report.
    sys::HINTED.store(false, Ordering::Relaxed);
    redir::avoid(sh, &simple.items);
    // Only a command that can read LINENO counts lines, which keeps the run loop linear.
    if let Some(text) = src.get(simple.span.start..simple.span.end)
        && (text.contains("LINENO") || text.contains("${!"))
    {
        let line = src.get(..simple.span.start).unwrap_or_default().matches('\n').count() + 1;
        // Not read-only: the assignment can not fail.
        drop(sh.set_var(b"LINENO", line.to_string().into_bytes()));
    }
    let mut argv = Vec::new();
    let mut assignments = Vec::new();
    let mut arrays = Vec::new();
    let mut redirects = Vec::new();
    for item in &simple.items {
        match item {
            SimpleItem::Word(word) => push_words(sh, src, word, &mut argv)?,
            SimpleItem::Assignment(assignment) if argv.is_empty() => assignments.push(assignment),
            SimpleItem::Assignment(assignment) => {
                let name = assignment.name.as_bytes();
                let items = array::expand_value(sh, src, assignment)?;
                match items.as_slice() {
                    [only] if assignment.is_scalar() && !assignment.append => {
                        argv.push([name, b"=", &only.value].concat());
                    }
                    _ if argv.first().is_some_and(|command| command == b"let") => {
                        argv.push(array::let_operand(assignment, &items));
                    }
                    _ => {
                        arrays.push((argv.len(), assignment, items));
                        argv.push(name.to_vec());
                    }
                }
            }
            SimpleItem::Redirect(redirect) => redirects.push(redirect),
        }
    }
    // The targets expand after the words and before the assignments, in the shell, as in dash.
    // With no command name they expand in a subshell with the redirections (XCU 2.9.1.4).
    if argv.is_empty() {
        return run_nameless(sh, src, simple.span.start, &assignments, &redirects);
    }
    let offset = simple.span.start;
    open_line(sh, &argv);
    sh.command_end = simple.span.end;
    let rest = (&assignments[..], &redirects[..]);
    // Settled here too, so that the trace line has the status.
    let result = policy::settle(src, offset, run_named(sh, src, offset, argv, arrays, rest, last));
    end_line(src, offset, Some(child_status(result)));
    result
}

/// Runs a simple command with the words `argv`, after their expansion.
fn run_named(
    sh: &mut Shell,
    src: &str,
    offset: usize,
    mut argv: Vec<Vec<u8>>,
    arrays: Vec<(usize, &Assignment, Vec<Item>)>,
    (assignments, redirects): (&[&Assignment], &[&Redirect]),
    last: bool,
) -> Exec {
    let overridden = match argv.first().map(Vec::as_slice) {
        Some(b"unguarded") => argv.len() > 1,
        // Also after `command`, whose redirections are performed before it runs.
        Some(b"command") if !sh.unguarded => guard::program_words(&argv)
            .and_then(<[_]>::first)
            .is_some_and(|name| name == b"unguarded"),
        _ => false,
    };
    if overridden && argv.first().is_some_and(|name| !sh.functions.contains_key(name)) {
        return unguarded(sh, src, offset, argv, (assignments, redirects), last);
    }
    let redirects = redir::expand(sh, src, redirects)?;
    // `command exec` is `exec` without the special properties: its redirections stay, and an error
    // does not end the shell.
    let plain_exec = argv.first().is_some_and(|name| name == b"command")
        && argv.get(1).is_some_and(|name| name == b"exec");
    if plain_exec {
        argv.remove(0);
    }
    let Some(name) = argv.first() else {
        return Ok(0);
    };
    if !sh.functions.contains_key(name) && guard::command(sh, src, offset, &argv) {
        policy::log(false, &argv);
        return Ok(1);
    }
    let builtin = Builtin::find_in(sh, name);
    // Before the redirections and the assignments of the command, so that none of them is made.
    if sh.options.restricted
        && (redir::refused(sh, src, &redirects)
            || assignments.iter().any(|one| policy::variable(sh, one.name.as_bytes()))
            || !assignments.is_empty() && policy::prefix(sh, src, offset, name, builtin))
    {
        policy::log(false, &written(src, &argv, &arrays));
        return Ok(1);
    }
    // Out of posix mode a function hides a special built-in, as in bash.
    let hidden = !sh.options.posix && sh.functions.contains_key(name);
    if let Some(builtin) = builtin.filter(|builtin| builtin.is_special() && !hidden) {
        // The assignments before a special built-in stay in the shell (XCU 2.9.1.1), and a
        // redirection error ends the shell. With `exec` the redirections stay in the shell, and
        // the assignments go to the new program.
        // A refused `exec` keeps no redirection.
        if builtin == Builtin::Exec && !sh.options.restricted {
            drop(assign_temporary(sh, src, assignments)?);
            trace(sh, src, assignments, &argv);
            if let Err(result) = redir::apply(sh, src, &redirects, !plain_exec) {
                return result;
            }
            return builtin.run(sh, src, offset, &argv);
        }
        assign(sh, src, assignments)?;
        trace(sh, src, assignments, &argv);
        return redir::with_saved(sh, src, &redirects, true, |sh| {
            declare(sh, src, (builtin, offset), &argv, arrays)
        });
    }
    let function = sh.functions.get(name).map(Rc::clone);
    // A data command comes before a function.
    #[cfg(feature = "data")]
    let function = function.filter(|_| builtin != Some(Builtin::Data));
    let lua_command = function.is_none() && builtin.is_none() && sh.commands.contains(name);
    if function.is_some() || lua_command {
        deeper(sh, src, offset, Some(name))?;
    }
    let calls = || sh.frames.iter().filter(|frame| !frame.temporary).count();
    if function.is_some() && sh.funcnest > 0 && calls() >= sh.funcnest {
        too_deep(src, offset, name, &format!(" (FUNCNEST={})", sh.funcnest))?;
    }
    if function.is_some() || lua_command || builtin.is_some() {
        // The redirections happen before the assignments of a function or built-in.
        return redir::with_saved(sh, src, &redirects, false, |sh| {
            let getopts = Some(sh.getopts);
            let place = sh.getopts;
            let saved = assign_temporary(sh, src, assignments)?;
            trace(sh, src, assignments, &argv);
            // The assignments are a scope around the command. It goes by its place: `exit`
            // leaves the frames of its functions above it.
            let depth = sh.frames.len();
            sh.frames.push(Frame { vars: saved, getopts, temporary: true, ..Frame::default() });
            let result = match (&function, builtin) {
                (Some(function), _) => call(sh, function, argv.get(1..).unwrap_or_default()),
                (None, Some(builtin)) => declare(sh, src, (builtin, offset), &argv, arrays),
                // Neither: a command of Lua.
                (None, None) => lua::command(sh, name, argv.get(1..).unwrap_or_default()),
            };
            let scope = sh.frames.remove(depth);
            // `OPTIND=1 cmd` leaves the place of `getopts`, but a function and `getopts` itself
            // move it, and the `OPTIND` that `getopts` leaves stays (bash).
            let target = argv.iter().skip(1).find(|arg| !arg.starts_with(b"-"));
            let is_getopts = function.is_none()
                && (builtin == Some(Builtin::Getopts)
                    || builtin == Some(Builtin::Command)
                        && target.is_some_and(|t| t == b"getopts"));
            let kept = scope.vars.into_iter().filter(|(var, _)| !is_getopts || var != b"OPTIND");
            restore(sh, kept.collect());
            if function.is_none() && !is_getopts && !assignments.is_empty() {
                sh.getopts = place;
            }
            result
        });
    }
    let place = sh.getopts;
    let saved = assign_temporary(sh, src, assignments)?;
    trace(sh, src, assignments, &argv);
    let path = search(sh, name);
    let result = if auto_cd(sh, &argv, path.as_deref()) {
        let cd = [b"cd".to_vec(), b"--".to_vec(), name.clone()];
        redir::with_saved(sh, src, &redirects, false, |sh| Builtin::Cd.run(sh, src, offset, &cd))
    } else {
        run_found(sh, src, offset, &argv, path, &redirects, last)
    };
    restore(sh, saved);
    sh.getopts = place;
    result
}

/// `unguarded [name [argument...]]`: runs the rest of the words as a command, and all that it
/// runs, with no check of the guard, also for its redirections. `argv` can start with the
/// `command` before `unguarded`.
pub(crate) fn unguarded(
    sh: &mut Shell,
    src: &str,
    offset: usize,
    mut argv: Vec<Vec<u8>>,
    rest: (&[&Assignment], &[&Redirect]),
    last: bool,
) -> Exec {
    if argv.first().is_some_and(|name| name == b"unguarded") {
        argv.remove(0);
    }
    deeper(sh, src, offset, Some(b"unguarded"))?;
    let before = std::mem::replace(&mut sh.unguarded, true);
    // The parser reads an array operand only after a declaration command or `let` as first word.
    let result = run_named(sh, src, offset, argv, Vec::new(), rest, last);
    sh.unguarded = before;
    result
}

/// `AUTO_CD`: a line of one word that names no command and is a folder (before `not_found`).
fn auto_cd(sh: &Shell, argv: &[Vec<u8>], path: Option<&Path>) -> bool {
    let [name] = argv else { return false };
    sh.options.autocd
        && !sh.options.posix
        && sh.options.interactive
        && (path.is_none() || name.contains(&b'/'))
        && Path::new(OsStr::from_bytes(name)).is_dir()
}

/// Runs `builtin`. The operands `arrays`, at their index in `argv`, are assigned first and it gets
/// their names. As in bash, the options that choose the scope and the type of the variables apply
/// before that. Each operand is then a call, so that they apply in order.
fn declare(
    sh: &mut Shell,
    src: &str,
    (builtin, offset): (Builtin, usize),
    argv: &[Vec<u8>],
    arrays: Vec<(usize, &Assignment, Vec<Item>)>,
) -> Exec {
    if arrays.is_empty() {
        return builtin.run(sh, src, offset, argv);
    }
    // One line for the command. No rule refuses a declaration built-in as a whole.
    if sh.options.restricted {
        policy::log(true, &written(src, argv, &arrays));
    }
    let options = argv.iter().skip(1).take_while(|arg| arg.starts_with(b"-") && *arg != b"--");
    let letters: Vec<u8> = options.clone().flatten().copied().collect();
    let first = 1 + options.count();
    let (head, operands) = argv.split_at(first);
    let mut arrays = arrays.into_iter().peekable();
    let mut status = 0;
    for (index, operand) in (first..).zip(operands).filter(|(_, operand)| *operand != b"--") {
        if let Some((_, assignment, items)) = arrays.next_if(|(at, ..)| *at == index) {
            if !builtin.is_special() {
                let mut call: Vec<Vec<u8>> = argv.iter().take(1).cloned().collect();
                let kind = letters.iter().filter(|letter| b"aAgi".contains(letter));
                call.extend(kind.map(|&letter| vec![b'-', letter]));
                call.push(operand.clone());
                let declared = builtin.perform(sh, src, offset, &call)?;
                if declared != 0 {
                    status = declared;
                    continue;
                }
            }
            let global = letters.contains(&b'g');
            sh.swap_global(operand, global);
            let stored = array::store(sh, src, assignment, items, true);
            sh.swap_global(operand, global);
            if !stored? {
                status = 1;
                continue;
            }
        }
        let call = [head, &[b"--".to_vec(), operand.clone()]].concat();
        status = status.max(builtin.perform(sh, src, offset, &call)?);
    }
    Ok(status)
}

/// The words of a command, each array operand as the source has it.
fn written(
    src: &str,
    argv: &[Vec<u8>],
    arrays: &[(usize, &Assignment, Vec<Item>)],
) -> Vec<Vec<u8>> {
    let mut words = argv.to_vec();
    for (at, assignment, _) in arrays {
        let text = src.get(assignment.span.start..assignment.span.end);
        if let Some((word, text)) = words.get_mut(*at).zip(text) {
            *word = text.into();
        }
    }
    words
}

/// Puts the variables of `saved` back, last first.
fn restore(sh: &mut Shell, saved: Saved) {
    for (var, old) in saved.into_iter().rev() {
        sh.restore_var(&var, old);
    }
}

/// With `set -x`, writes the command to standard error after `PS4`: the assignments as they are
/// set (an array or an element as its source text), then the words, joined with spaces and not
/// quoted, as dash does.
fn trace(sh: &mut Shell, src: &str, assignments: &[&Assignment], argv: &[Vec<u8>]) {
    if !sh.options.xtrace {
        return;
    }
    let mut line = expand_var(sh, b"PS4");
    if enough_stack().is_err() {
        return;
    }
    // A trace in a file is exact.
    if sys::is_tty(2) {
        line = prompt::filter(sh, line);
    }
    let assigned = assignments.iter().map(|a| {
        let name = a.name.as_bytes();
        if a.is_scalar() {
            return [name, b"=", sh.var(name).unwrap_or_default()].concat();
        }
        src.get(a.span.start..a.span.end).unwrap_or_default().into()
    });
    let words = assigned.chain(argv.iter().cloned()).collect::<Vec<_>>().join(&b' ');
    line.extend_from_slice(&lines_for(2, &words));
    line.push(b'\n');
    // A trace line that can not be written has nowhere else to go.
    drop(io::stderr().write_all(&line));
}

pub(crate) fn set_trace(file: File) {
    // `main` sets it once.
    drop(TRACE.set(Mutex::new(Trace { file, failed: false, open: Vec::new() })));
}

/// The trace, when the shell has one.
fn trace_state() -> Option<MutexGuard<'static, Trace>> {
    Some(TRACE.get()?.lock().unwrap_or_else(PoisonError::into_inner))
}

pub(crate) fn has_trace() -> bool {
    TRACE.get().is_some()
}

/// True when `fd` is the descriptor of the trace.
pub(crate) fn is_trace(fd: RawFd) -> bool {
    trace_state().is_some_and(|trace| trace.file.as_raw_fd() == fd)
}

/// Moves the trace off the descriptor `fd`, which a redirection of the script takes, to a number
/// that is not one of `targets`.
pub(crate) fn free_trace(fd: RawFd, targets: &[RawFd]) -> io::Result<()> {
    if let Some(mut trace) = trace_state()
        && trace.file.as_raw_fd() == fd
    {
        trace.file = redir::copy_above(fd, targets)?.into();
    }
    Ok(())
}

/// Starts the trace line of the command `argv`.
fn open_line(sh: &Shell, argv: &[Vec<u8>]) {
    let Some(mut trace) = trace_state() else { return };
    let text = |bytes: &Vec<u8>| String::from_utf8_lossy(bytes).into_owned();
    let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
    trace.open.push(Line {
        pid: sys::pid(),
        argv: argv.iter().map(text).collect(),
        cwd: text(&sh.cwd),
        start,
        clock: Instant::now(),
    });
}

/// Writes the line of the innermost command of this process that did not end, with its status;
/// `None` is a command that no process waits for: its status and duration are 0. False when there
/// is no such line.
fn end_line(src: &str, offset: usize, status: Option<u8>) -> bool {
    let Some(mut trace) = trace_state() else { return false };
    let pid = sys::pid();
    let Some(line) = trace.open.pop_if(|line| line.pid == pid) else { return false };
    if trace.failed {
        return true;
    }
    let dur = status.map_or(0, |_| line.clock.elapsed().as_millis());
    let Line { argv, cwd, start, .. } = line;
    let json = json!({"argv": argv, "cwd": cwd, "dur_ms": dur, "start": start,
        "status": status.unwrap_or(0), "type": "cmd"});
    // One write, so that the lines of the commands of a pipeline do not mix. A reader that is
    // gone must not end the shell.
    let text = format!("{json}\n");
    let written = sys::ignoring(&[sys::SIGPIPE], || trace.file.write_all(text.as_bytes()));
    if let Err(err) = written {
        trace.failed = true;
        report(src, offset, format_args!("trace: {}", sys::error_text(&err)));
    }
    true
}

/// A shell that waits only for the trace line gives up each pipe, and its standard input and
/// output: only the program holds them, as after an exec, so that the other end sees the end of the
/// file or `SIGPIPE`. A standard error that is a pipe goes too, with the messages of this shell.
/// A shell that copies the output from `capped` keeps that, and where it writes it and its errors.
fn give_up_pipes(keep_error: bool, capped: Option<RawFd>) {
    let Ok(null) = OpenOptions::new().read(true).write(true).open("/dev/null") else { return };
    let listed = fs::read_dir("/proc/self/fd").into_iter().flatten();
    let listed = listed.filter_map(|entry| entry.ok()?.file_name().to_str()?.parse().ok());
    let all: Vec<RawFd> = [0, 1].into_iter().chain(listed).collect();
    for fd in all {
        let is_pipe = || {
            let found = fs::metadata(format!("/proc/self/fd/{fd}"));
            found.is_ok_and(|found| found.file_type().is_fifo())
        };
        let copies = capped.is_some_and(|read| [read, 1, 2].contains(&fd));
        // The mark of a timeout is a pipe too: it must reach the supervisor.
        let mark = RUN_MARK.get().is_some_and(|mark| mark.as_raw_fd() == fd);
        let kept =
            fd == null.as_raw_fd() || is_trace(fd) || (keep_error && fd == 2) || copies || mark;
        if !kept && (fd < 2 || is_pipe()) {
            // Fails only for a number that is not open, which holds nothing.
            drop(sys::dup_to(null.as_raw_fd(), fd));
        }
    }
}

/// The value of the variable `name` (`PS1`, `PS2`, `PS4`, `ENV`), expanded as in a here-document.
/// Gives it as it is when it does not parse. The trace is off while it expands, so that a command
/// in `PS4` does not trace itself.
pub(crate) fn expand_var(sh: &mut Shell, name: &[u8]) -> Vec<u8> {
    let text = String::from_utf8_lossy(sh.var(name).unwrap_or_default()).into_owned();
    let Ok(word) = psh_syntax::parse_arithmetic(&text, sh.options.posix) else {
        return text.into_bytes();
    };
    let trace = std::mem::replace(&mut sh.options.xtrace, false);
    let value = expand_body(sh, &text, &word.parts).unwrap_or_default();
    // A prompt is no command: its refusal gets its line here.
    let _status = policy::settle(&text, 0, Ok(0));
    sh.options.xtrace = trace;
    value
}

/// Runs the program that the command search found at `path` for the command `argv`, like
/// [`run_program`], when restricted mode permits it.
pub(crate) fn run_found(
    sh: &mut Shell,
    src: &str,
    offset: usize,
    argv: &[Vec<u8>],
    path: Option<PathBuf>,
    redirects: &[redir::Expanded<'_>],
    replace: bool,
) -> Exec {
    match policy::program(sh, src, offset, argv, path) {
        Ok(path) => {
            let program = program_at(sh, argv, path);
            run_program(sh, src, offset, &program, redirects, replace)
        }
        Err(status) => Ok(status),
    }
}

/// Runs `program` in a child with the redirections `redirects`, and waits for it. Gives its exit
/// status. With `replace` the shell is a child shell that ends with this command, so the program
/// replaces it and no second process is made; this returns only when the exec fails.
#[expect(clippy::too_many_lines, reason = "one program from its fork to its status")]
fn run_program(
    sh: &mut Shell,
    src: &str,
    offset: usize,
    program: &Program,
    redirects: &[redir::Expanded<'_>],
    replace: bool,
) -> Exec {
    // `copy` has the two ends of the pipe of a capped program.
    let child = |shell: &mut Shell, copy: Option<(Option<RawFd>, OwnedFd)>| {
        trap::set_interactive(shell, false);
        if shell.traps.get(&sys::SIGINT).is_some_and(|action| !action.is_empty()) {
            sys::set_disposition(sys::SIGINT, sys::Disposition::Default);
        }
        sys::end_if_interrupted();
        // A script with no `#!` runs in this process: it must not hold the end that is closed
        // at the cap.
        let write = copy.map(|(read, write)| {
            read.into_iter().for_each(sys::close);
            write
        });
        if let Err(result) = redir::apply(shell, src, redirects, false) {
            return child_status(result);
        }
        // No redirection of a capped command changed descriptor 1.
        if let Some(Err(err)) = write.map(|pipe| sys::move_fd(pipe, 1)) {
            report(src, offset, format_args!("pipe: {err}"));
            return 2;
        }
        exec_external(src, offset, program)
    };
    // The process of `$!` becomes its program: no process is left to write its trace line or to
    // end it.
    let becomes = replace && sh.async_pid == sys::pid();
    // After the end of the run no command gets a group: the `SIGKILL` of the run reaches it here.
    let over = RUN_END.get().is_some_and(|&run| run <= Instant::now());
    let limit = CMD_TIMEOUT.get().filter(|_| program.path.is_some() && !becomes && !over);
    // A command that redirects its standard output is not capped.
    let moved = sh.stdout_moved || sh.redirect_fds.contains(&1);
    let cap = MAX_OUTPUT.get().filter(|&&(_, start)| {
        program.path.is_some() && !becomes && !moved && sys::file_id(1) == start
    });
    let waits = limit.is_some() || cap.is_some();
    let command = || {
        let argv: Vec<_> = program.argv.iter().map(|a| a.to_string_lossy()).collect();
        argv.join(" ")
    };
    if replace && program.path.is_some() && !becomes && (waits || has_trace()) {
        let run = RUN_END.get().copied().filter(|_| !over);
        let own = limit.map(|&time| Instant::now() + time);
        let end = own.into_iter().chain(run).min();
        let by_run = end == run;
        let piped = cap.map(|&(bytes, _)| {
            let (read, write) = sys::pipe()?;
            // A redirection of the command must not take the number of the write end.
            let write = redir::copy_above(write.as_raw_fd(), &sh.redirect_fds)?;
            io::Result::Ok((sys::Capped::new(read, bytes), write))
        });
        let (mut output, write) = match piped.transpose() {
            Ok(piped) => piped.unzip(),
            Err(err) => {
                report(src, offset, format_args!("pipe: {err}"));
                return Ok(2);
            }
        };
        let read = output.as_ref().and_then(sys::Capped::fd);
        let copy = write.map(|write| (read, write));
        let mut ended = match end {
            None => {
                let wait = || give_up_pipes(false, read);
                sys::stand_in(|| child(sh, copy), wait, output.as_mut()).map(Some)
            }
            Some(end) => {
                // This process ends its program before the run kills this process.
                // The margin lets a stage write its trace line before the run kills the shell.
                let last = run.map(|run| run + GRACE.saturating_sub(Duration::from_millis(500)));
                let grace =
                    last.map_or(GRACE, |last| GRACE.min(last.saturating_duration_since(end)));
                let wait = || give_up_pipes(true, read);
                sys::run_until(end, grace, || child(sh, copy), wait, output.as_mut())
            }
        };
        if let Some(mut output) = output {
            // Output that is left at the deadline is lost: the command timed out.
            if output.drain(end) {
                ended = Ok(None);
            }
            if let Some(err) = &output.failed {
                report(src, offset, format_args!("--max-output: {}", sys::error_text(err)));
            }
            if output.cut {
                let status = ended.as_ref().map_or(0, |done| done.map_or(124, Change::status));
                let at = position(src, offset);
                report_limit("limit", at, &command(), status, &output.message());
            }
        }
        return match ended {
            Ok(Some(change)) => {
                if let Change::Killed(number) = change {
                    end_line(src, offset, Some(change.status()));
                    sys::end_by(number);
                }
                Ok(change.status())
            }
            Ok(None) => {
                // The shell that has the run timeout reports it, after it reads the mark.
                match RUN_MARK.get().filter(|_| by_run) {
                    Some(fd) => sys::mark(fd.as_fd()),
                    None => report_timeout(position(src, offset), &command()),
                }
                Ok(124)
            }
            Err(err) => fork_failed(sh, src, offset, &err),
        };
    }
    if replace {
        let status = child(sh, None);
        return Ok(not_found(sh, program, status));
    }
    let group = jobs::group(sh, 0, true);
    // With a command timeout or a cap, one more process waits for the program.
    let started = sys::spawn(group, || {
        if waits {
            child_status(run_program(sh, src, offset, program, redirects, true))
        } else {
            child(sh, None)
        }
    });
    match started {
        Ok(started) => {
            // Not the expanded words: one can be a secret.
            let end = sh.command_end;
            let text = || src.get(offset..end).map(str::to_owned);
            let status = wait_foreground(sh, src, offset, text, vec![started]).pop();
            Ok(not_found(sh, program, status.unwrap_or(2)))
        }
        Err(err) => fork_failed(sh, src, offset, &err),
    }
}

/// Runs the `not_found` hook, after the message, when no program matched the command.
fn not_found(sh: &mut Shell, program: &Program, status: u8) -> u8 {
    if status == 127 && program.path.is_none() {
        // `--agent` is never interactive.
        if sh.options.interactive && !sh.options.restricted {
            let names = assist::commands(sh, "");
            if let Some(near) = assist::closest(&names, &program.name()) {
                let text = format!("psh: did you mean '{near}'?\n");
                drop(io::stderr().write_all(&lines_for(2, text.as_bytes())));
            }
        }
        let text = |arg: &CString| arg.to_string_lossy().into_owned();
        let args: Vec<String> = program.argv.iter().skip(1).map(text).collect();
        // An `os.exit` in the hook has no way out of here; the next hook or command sees it.
        let _ = lua::fire(sh, "not_found", (program.name(), args));
    }
    status
}

/// Sets and exports the variables of `assignments` for one command (XCU 2.9.1.1). Gives the
/// variables as they were before, to put back after the command. Arrays and elements are not
/// assigned, as they are not exported.
fn assign_temporary(sh: &mut Shell, src: &str, assignments: &[&Assignment]) -> Result<Saved, Flow> {
    let mut saved = Vec::with_capacity(assignments.len());
    for assignment in assignments {
        array::check_posix(sh, src, assignment)?;
        let AssignmentValue::Word(word) = &assignment.value else { continue };
        if !assignment.is_scalar() {
            continue;
        }
        let name = assignment.name.as_bytes();
        let value = expand_assignment(sh, src, word)?.into_bytes();
        let old = sh.vars.get(name).cloned();
        // An array is hidden, not changed. Only the stored value: a computed one is never stored.
        if let Some(var) = sh.vars.get_mut(name).filter(|var| !var.readonly) {
            let first = var.value.as_ref().and_then(|stored| stored.get(&Key::Index(0)));
            var.value = first.map(|first| Value::Scalar(first.to_vec()));
        }
        if let Err(err) = sh.set_element(name, None, assignment.append, value) {
            sh.restore_var(name, old);
            return Err(array::refused(src, assignment, &err));
        }
        if let Some(var) = sh.vars.get_mut(name) {
            var.exported = true;
        }
        // One entry for a name, with what it was before the first assignment.
        if saved.iter().all(|(seen, _)| seen != name) {
            saved.push((name.to_vec(), old));
        }
    }
    Ok(saved)
}

/// Sets the variables of `assignments`, in order (XCU 2.9.1.1). An assignment to a read-only
/// variable ends the shell, as in dash. The status is 1 when a subscript is bad.
fn assign(sh: &mut Shell, src: &str, assignments: &[&Assignment]) -> Exec {
    for assignment in assignments {
        let items = array::expand_value(sh, src, assignment)?;
        if !array::store(sh, src, assignment, items, false)? {
            return Ok(1);
        }
    }
    Ok(0)
}

/// An external command, made before the fork, so that the child allocates nothing for the exec.
/// `path` is `None` when the command search finds nothing. `restricted` and `pure` are the modes of
/// the shell, which a script that runs in a new shell keeps.
pub(crate) struct Program {
    path: Option<CString>,
    argv: Vec<CString>,
    envp: Vec<CString>,
    restricted: bool,
    pure: bool,
}

impl Program {
    /// The command name, for messages.
    fn name(&self) -> String {
        let name = self.argv.first().map_or(&[][..], |arg| arg.to_bytes());
        String::from_utf8_lossy(name).into_owned()
    }
}

/// The program for the command `argv`, with the exported variables of `sh`.
pub(crate) fn program(sh: &mut Shell, argv: &[Vec<u8>]) -> Program {
    let path = argv.first().and_then(|name| search(sh, name));
    program_at(sh, argv, path)
}

/// The program at `path` for the command `argv`; `argv[0]` stays the name that the user wrote.
pub(crate) fn program_at(sh: &Shell, argv: &[Vec<u8>], path: Option<PathBuf>) -> Program {
    Program {
        path: path.map(|path| c_string(path.as_os_str().as_bytes())),
        argv: argv.iter().map(|arg| c_string(arg)).collect(),
        envp: policy::program_environment().unwrap_or_else(|| sh.environment()),
        restricted: sh.options.restricted,
        pure: sh.options.pure,
    }
}

/// Replaces the process with `program`. Gives the exit status when that fails: 127 when the
/// program is not found, else 126 (XCU 2.8.2). A file that is not in an executable format runs as
/// a shell script (XCU 2.9.1.4).
pub(crate) fn exec_external(src: &str, offset: usize, program: &Program) -> u8 {
    let Some(path) = &program.path else {
        report(src, offset, format_args!("{}: not found", program.name()));
        return 127;
    };
    // No process is left to write the lines of the commands that run now.
    while end_line(src, offset, None) {}
    let err = match policy::seal() {
        Ok(()) => sys::exec(path, &program.argv, &program.envp),
        Err(err) => err,
    };
    if sys::is_noexec(&err) {
        return run_as_script(src, offset, path, program);
    }
    let more = policy::why_denied(&err, path);
    report(src, offset, format_args!("{}: {}{more}", program.name(), sys::error_text(&err)));
    if err.kind() == io::ErrorKind::NotFound { 127 } else { 126 }
}

/// Runs the file `path` as a shell script in a new shell, with the arguments of `program` as `$0`
/// and the positional parameters, and its environment (XCU 2.9.1.4). A file that is not text is
/// not a script: status 126.
fn run_as_script(src: &str, offset: usize, path: &CStr, program: &Program) -> u8 {
    let name = program.name();
    // The script runs on the stack of this process, below the script that started it.
    if sys::stack_is_low() {
        return child_status(too_deep(src, offset, name.as_bytes(), ""));
    }
    let bytes = |args: &[CString]| args.iter().map(|arg| arg.to_bytes().to_vec()).collect();
    match sys::read_file(OsStr::from_bytes(path.to_bytes())).map(String::from_utf8) {
        Ok(Ok(text)) => {
            let mut sh = Shell {
                pid: sys::pid(),
                name: name.clone().into_bytes(),
                positional: bytes(program.argv.get(1..).unwrap_or_default()),
                ..Shell::default()
            };
            sh.import_env(program.envp.iter().map(|entry| entry.to_bytes()));
            sh.set_user_ids();
            // Restricted mode also reads no startup file.
            sh.options.restricted = program.restricted;
            sh.options.pure = program.pure || program.restricted;
            // The script replaces the process: it never returns to an interactive shell that
            // called `exec`, and has no part of the time of a hook.
            sys::set_deadline(None);
            sys::exit(script::run(&mut sh, &text))
        }
        Ok(Err(_)) => {
            report(src, offset, format_args!("{name}: cannot execute binary file"));
            126
        }
        Err(err) => {
            report(src, offset, format_args!("{name}: {}", sys::error_text(&err)));
            126
        }
    }
}

/// The bytes up to the first NUL, which ends a C string.
fn c_string(bytes: &[u8]) -> CString {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    CString::new(bytes.get(..end).unwrap_or_default()).unwrap_or_default()
}

/// The file `name` in each folder of `dirs` (a `PATH` value); an empty entry is the current folder.
pub(crate) fn candidates<'a>(dirs: &'a [u8], name: &'a [u8]) -> impl Iterator<Item = PathBuf> + 'a {
    dirs.split(|&b| b == b':').map(move |dir| {
        let dir = if dir.is_empty() { b".".as_slice() } else { dir };
        Path::new(OsStr::from_bytes(dir)).join(OsStr::from_bytes(name))
    })
}

/// Finds the program for the command `name` (XCU 2.9.1.4). A name with a slash is a path. Else
/// the first executable file in a `PATH` folder, or the first file that is not executable, so
/// that the exec gives status 126.
pub(crate) fn search(sh: &mut Shell, name: &[u8]) -> Option<PathBuf> {
    if name.contains(&b'/') {
        return Some(PathBuf::from(OsStr::from_bytes(name)));
    }
    // A hashed program that is gone or not executable is dropped, and the search starts again.
    if let Some(path) = sh.hash.get(name) {
        if sys::is_executable(path) {
            return Some(path.clone());
        }
        drop(sh.hash.remove(name));
    }
    let dirs = sh.var(b"PATH").unwrap_or(sys::default_path());
    let mut found = None;
    let mut not_executable = None;
    for candidate in candidates(dirs, name) {
        if sys::is_executable(&candidate) {
            found = Some(candidate);
            break;
        }
        if not_executable.is_none() && sys::is_regular(&candidate) {
            not_executable = Some(candidate);
        }
    }
    if let Some(path) = &found {
        drop(sh.hash.insert(name.to_vec(), path.clone()));
    }
    found.or(not_executable)
}

/// Waits for the processes of a foreground job and gives the status of each; with job control
/// through the job table (XCU 2.11). `command` is the text of the last one, for the message of a limit
/// that ended it.
fn wait_foreground(
    sh: &mut Shell,
    src: &str,
    offset: usize,
    command: impl Fn() -> Option<String>,
    children: Vec<sys::Child>,
) -> Vec<u8> {
    if children.is_empty() {
        return Vec::new();
    }
    let changes: Vec<Change> = if sh.job_control {
        let pids: Vec<i32> = children.iter().map(sys::Child::id).collect();
        drop(children);
        let index = jobs::add(sh, &pids, sh.job_text.clone(), false);
        // A command that read the terminal before the job had it is stopped.
        jobs::foreground(sh, index, pids.len() > 1)
    } else {
        children.iter().map(|child| wait(sh, src, offset, child)).collect()
    };
    if let Some(&change @ Change::Killed(number @ (sys::SIGXFSZ | sys::SIGXCPU))) = changes.last()
        && let Some(command) = command()
    {
        let line = command.lines().next().unwrap_or_default();
        let size = Resource::RLIMIT_FSIZE;
        let text = match limits::of_session(size).filter(|_| number == sys::SIGXFSZ) {
            Some((most, _)) => format!("file over {most}{}", sys::hint(size)),
            None => sys::signal_text(number),
        };
        write_report(position(src, offset), change.status(), format_args!("{line}: {text}"));
    }
    changes.into_iter().map(Change::status).collect()
}

fn wait(sh: &mut Shell, src: &str, offset: usize, child: &sys::Child) -> Change {
    trap::pass_interrupt(sh.options.interactive, child.id());
    sys::wait_with(child, || sh.prompt.kill_due()).unwrap_or_else(|err| {
        report(src, offset, format_args!("wait: {err}"));
        Change::Exited(2)
    })
}

/// The end of a command that got no process, after the traps of the signals that came in the wait for one.
/// A shell that is not interactive ends, as in bash.
pub(crate) fn fork_failed<T>(
    sh: &mut Shell,
    src: &str,
    offset: usize,
    err: &io::Error,
) -> Result<T, Flow> {
    let at = position(src, offset);
    let number = err.raw_os_error();
    // The only line of the session, so it comes before a trap that can exit. The other shells write none.
    if number.is_none() && err.kind() != io::ErrorKind::WouldBlock {
        write_report(at, 254, format_args!("{err}{}", sys::hint(Resource::RLIMIT_NPROC)));
    }
    trap::run_pending(sh)?;
    if number.is_some() {
        write_report(at, 254, format_args!("fork: {}", sys::plain_text(err)));
    }
    Err(Flow::Fatal(254))
}
