//! `trap` and the trap actions (XCU 2.11, 2.12, `trap`).

use std::collections::HashMap;

use crate::builtin::vars::quote;
use crate::builtin::write_out;
use crate::shell::{Exec, Flow, Shell, child_status, report};
use crate::sys::{self, Disposition};
use crate::{bytes, ipc, policy, script};

/// `trap [action condition...]`: with no operand, writes the traps as commands that set them
/// again. An action of `-`, a single operand, or a first operand that is the number of a condition
/// (XCU `trap`) resets the conditions; an empty action ignores them. A bad condition stops with
/// status 1, as in dash.
pub(super) fn trap(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    let (print, args) = match args.split_first() {
        Some((first, rest)) if first == b"-p" => (true, rest),
        _ => (false, args),
    };
    let args = match args.split_first() {
        Some((first, rest)) if first == b"--" => rest,
        _ => args,
    };
    let Some((first, rest)) = args.split_first() else {
        return list(sh, src, offset, print, args);
    };
    if print {
        return list(sh, src, offset, print, args);
    }
    // A name is an action here, also the name of a condition.
    let numbered = first.iter().all(u8::is_ascii_digit) && sys::signal_number(first).is_some();
    let (action, conditions) = if rest.is_empty() || numbered {
        (None, args)
    } else {
        (Some(first).filter(|action| *action != b"-"), rest)
    };
    if action.is_some_and(|action| !action.is_empty())
        && policy::forbid(sh, src, offset, "trap with an action")
    {
        return 1;
    }
    for condition in conditions {
        let Some(number) = number(sh, condition) else {
            let shown = String::from_utf8_lossy(condition);
            report(src, offset, format_args!("trap: {shown}: bad trap"));
            return 1;
        };
        sys::forget_start(number);
        let disposition = match action {
            None => {
                drop(sh.traps.remove(&number));
                drop(sh.parent_traps.remove(&number));
                let interactive = INTERACTIVE.iter().find(|&&(n, _)| n == number);
                // A shell that holds the terminal ignores the stop signals (XCU 2.11).
                let stop = sh.terminal.is_some() && JOB_SIGNALS.contains(&number);
                // With a socket, the shell catches `SIGHUP` to remove its file.
                let hup = number == sys::SIGHUP && sh.ipc.is_open();
                let other = match (stop, hup) {
                    (true, _) => Disposition::Ignore,
                    (false, true) => Disposition::Catch,
                    (false, false) => Disposition::Default,
                };
                interactive.filter(|_| sh.options.interactive).map_or(other, |i| i.1)
            }
            Some(action) => {
                drop(sh.parent_traps.remove(&number));
                drop(sh.traps.insert(number, action.clone()));
                if action.is_empty() { Disposition::Ignore } else { Disposition::Catch }
            }
        };
        if number != 0 {
            sys::set_disposition(number, disposition);
        }
    }
    0
}

/// The number of the condition `name`. Out of posix mode it can start with `SIG`, as in bash and zsh.
fn number(sh: &Shell, name: &[u8]) -> Option<i32> {
    let plain = name.strip_prefix(b"SIG").filter(|_| !sh.options.posix);
    sys::signal_number(plain.unwrap_or(name))
}

/// Puts back the traps `old` at the end of a function (`setopt localtraps`).
pub(crate) fn restore(sh: &mut Shell, old: &HashMap<i32, Vec<u8>>) {
    for number in std::iter::once(0).chain(sys::signals().map(|(number, _)| number)) {
        if old.get(&number) != sh.traps.get(&number) {
            let action = old.get(&number).map_or(&b"-"[..], Vec::as_slice);
            let args = [b"--", action, number.to_string().as_bytes()].map(<[u8]>::to_vec);
            trap(sh, "", 0, &args);
        }
    }
}

/// Writes `trap -- 'action' NAME` in signal number order: for the `names`, or for each trap, or
/// with `-p` and no names for each condition, a default one as `-`. A subshell still lists the
/// traps of its parent (XCU `trap`).
fn list(sh: &Shell, src: &str, offset: usize, print: bool, names: &[Vec<u8>]) -> u8 {
    let mut numbers = Vec::new();
    for name in names {
        let Some(number) = number(sh, name) else {
            let shown = String::from_utf8_lossy(name);
            report(src, offset, format_args!("trap: {shown}: bad trap"));
            return 1;
        };
        numbers.push(number);
    }
    if names.is_empty() {
        numbers = if print {
            std::iter::once(0).chain(sys::signals().map(|(number, _)| number)).collect()
        } else {
            sh.traps.keys().chain(sh.parent_traps.keys()).copied().collect()
        };
        numbers.sort_unstable();
        numbers.dedup();
    }
    let mut text = Vec::new();
    for number in numbers {
        let action = sh.traps.get(&number).or_else(|| sh.parent_traps.get(&number));
        let Some(name) = sys::signal_name(number) else { continue };
        if action.is_none() && !print {
            continue;
        }
        text.extend_from_slice(b"trap -- ");
        match action {
            Some(action) => quote(action, &mut text),
            None => text.push(b'-'),
        }
        text.push(b' ');
        text.extend_from_slice(name.as_bytes());
        text.push(b'\n');
    }
    write_out(src, offset, "trap", &text)
}

/// Runs the actions of the signals that arrived. `$?` is the same after each action as before
/// it. An `exit` or `return` in an action goes up to the caller. While an action runs, a new
/// signal waits for the loop of the outer call: nested actions would overflow the stack in a storm.
pub(crate) fn run_pending(sh: &mut Shell) -> Result<(), Flow> {
    sh.ipc.hang_up(&sh.traps);
    // The end of a time limit stops the code, and no trap runs.
    if sys::time_over() {
        return Err(Flow::Error(130));
    }
    if sh.trap_status.is_some() {
        return Ok(());
    }
    while let Some(number) = sys::take_signal() {
        let Some(action) = sh.traps.get(&number).filter(|action| !action.is_empty()) else {
            // An interactive shell gives up the rest of the command line, as dash does.
            if number == sys::SIGINT && sh.options.interactive {
                return Err(Flow::Error(130));
            }
            continue;
        };
        let text = bytes::encode(action).into_owned();
        let status = sh.status;
        run_action(sh, text, status)?;
        sh.status = status;
    }
    Ok(())
}

/// Runs a trap action; `exit` and `return` with no operand in it give `status`.
fn run_action(sh: &mut Shell, text: String, status: u8) -> Exec {
    let outer = sh.trap_status.replace(status);
    let result = script::run_text(sh, text);
    sh.trap_status = outer;
    result
}

/// Runs `body` as the shell of a new child process: a subshell, a command substitution, an
/// asynchronous list or a command of a pipeline (XCU 2.12). Caught signals get their default
/// action again; ignored ones stay ignored. `trap` with no operand still lists the traps of the
/// parent (XCU 2.12). A `break` does not reach the loops of the parent. Gives the exit status of
/// the child, after its `EXIT` trap.
pub(crate) fn in_child(sh: &mut Shell, body: impl FnOnce(&mut Shell) -> Exec) -> u8 {
    set_interactive(sh, false);
    // The commands of the prompt are the parent's: a wait of the child leaves them alone. The number stays:
    // `chpwd` also runs in a child of the prompt, as in zsh.
    let prompts = std::mem::take(&mut sh.prompt).number;
    sh.prompt.number = prompts;
    sh.options.interactive = false;
    sh.parent_traps.clone_from(&sh.traps);
    sh.loop_depth = 0;
    sh.traps.retain(|&number, action| {
        if action.is_empty() {
            return true;
        }
        if number != 0 {
            sys::set_disposition(number, Disposition::Default);
        }
        false
    });
    sys::end_if_interrupted();
    sh.jobs.clear();
    sh.reported.clear();
    (sh.current, sh.previous) = (None, None);
    sh.job_control = false;
    sh.terminal = None;
    sh.trap_status = None;
    // A command of a child is no data command of the stage that expands it.
    #[cfg(feature = "data")]
    {
        sh.stage = None;
    }
    let result = body(sh);
    exit(sh, result)
}

/// The exit status of a shell that ends with `result`, after the `EXIT` trap runs, once. In the
/// action `$?` is that status; an `exit` in the action gives a new one.
pub(crate) fn exit(sh: &mut Shell, result: Exec) -> u8 {
    let status = child_status(result);
    let Some(action) = sh.traps.remove(&0).filter(|action| !action.is_empty()) else {
        return status;
    };
    sh.status = status;
    if sh.pid == sys::pid() {
        sys::exempt_from_limit();
    }
    match run_action(sh, bytes::encode(&action).into_owned(), status) {
        Ok(_) => status,
        flow => child_status(flow),
    }
}

/// Sends a pending SIGINT on to the new child `pid`, or with a minus to its group. The terminal sent it to the shell
/// just before the child started or got the terminal, and the shell reads it only after its wait for the child.
pub(crate) fn pass_interrupt(interactive: bool, pid: i32) {
    if interactive && sys::is_pending(sys::SIGINT) {
        drop(sys::kill(pid, sys::SIGINT));
    }
}

/// The dispositions of an interactive shell for the signals that have no trap: SIGINT is caught,
/// so that it stops the command line, and SIGQUIT and SIGTERM are ignored (XCU 2.11).
const INTERACTIVE: [(i32, Disposition); 3] = [
    (sys::SIGINT, Disposition::Catch),
    (sys::SIGQUIT, Disposition::Ignore),
    (sys::SIGTERM, Disposition::Ignore),
];

/// The stop signals of job control.
const JOB_SIGNALS: [i32; 3] = [sys::SIGTSTP, sys::SIGTTIN, sys::SIGTTOU];

/// In an interactive shell, sets the signals of `INTERACTIVE` that have no trap to their
/// interactive disposition (`on`), or back to the one of the start for a child (XCU 2.11).
pub(crate) fn set_interactive(sh: &mut Shell, on: bool) {
    // A child, also one that runs a script with no exec, has no part in the socket.
    if !on {
        ipc::close(sh);
    }
    // A child of a shell with job control got the job signals of the start; an `ignore` trap
    // still holds for it.
    for number in JOB_SIGNALS {
        if !on && sh.traps.get(&number).is_some_and(Vec::is_empty) {
            sys::set_disposition(number, Disposition::Ignore);
        }
    }
    if !sh.options.interactive {
        return;
    }
    for (number, disposition) in INTERACTIVE {
        if sh.traps.contains_key(&number) {
            continue;
        }
        if on {
            sys::set_disposition(number, disposition);
        } else {
            sys::set_start_disposition(number);
        }
    }
}
