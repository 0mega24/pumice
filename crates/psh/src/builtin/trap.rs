//! `trap` and the trap actions (XCU 2.11, 2.12, `trap`).

use crate::builtin::vars::quote;
use crate::builtin::write_out;
use crate::script;
use crate::shell::{Exec, Shell, child_status, report};
use crate::sys::{self, Disposition};

/// `trap [action condition...]`: with no operand, writes the traps as commands that set them
/// again. An action of `-`, or a first operand that is a condition, resets the conditions; an
/// empty action ignores them. A bad condition stops with status 1, as in dash.
pub(super) fn trap(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    let args = match args.split_first() {
        Some((first, rest)) if first == b"--" => rest,
        _ => args,
    };
    let Some((first, rest)) = args.split_first() else {
        return list(sh, src, offset);
    };
    let (action, conditions) = if rest.is_empty() || sys::signal_number(first).is_some() {
        (None, args)
    } else {
        (Some(first).filter(|action| *action != b"-"), rest)
    };
    for condition in conditions {
        let Some(number) = sys::signal_number(condition) else {
            let shown = String::from_utf8_lossy(condition);
            report(src, offset, format_args!("trap: {shown}: bad trap"));
            return 1;
        };
        let disposition = match action {
            None => {
                drop(sh.traps.remove(&number));
                Disposition::Default
            }
            Some(action) => {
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

/// Writes `trap -- 'action' NAME` for each trap, in signal number order.
fn list(sh: &Shell, src: &str, offset: usize) -> u8 {
    let mut numbers: Vec<i32> = sh.traps.keys().copied().collect();
    numbers.sort_unstable();
    let mut text = Vec::new();
    for number in numbers {
        let (Some(action), Some(name)) = (sh.traps.get(&number), sys::signal_name(number)) else {
            continue;
        };
        text.extend_from_slice(b"trap -- ");
        quote(action, &mut text);
        text.push(b' ');
        text.extend_from_slice(name.as_bytes());
        text.push(b'\n');
    }
    write_out(src, offset, "trap", &text)
}

/// Runs the actions of the signals that arrived. `$?` is the same after each action as before
/// it. An `exit` or `return` in an action goes up to the caller.
pub(crate) fn run_pending(sh: &mut Shell) -> Result<(), crate::shell::Flow> {
    while let Some(number) = sys::take_signal() {
        let Some(action) = sh.traps.get(&number).filter(|action| !action.is_empty()) else {
            continue;
        };
        let text = String::from_utf8_lossy(action).into_owned();
        let status = sh.status;
        script::run_text(sh, text)?;
        sh.status = status;
    }
    Ok(())
}

/// Runs `body` as the shell of a new child process: a subshell, a command substitution, an
/// asynchronous list or a command of a pipeline (XCU 2.12). Caught signals get their default
/// action again; ignored ones stay ignored. Gives the exit status of the child, after its `EXIT`
/// trap.
pub(crate) fn in_child(sh: &mut Shell, body: impl FnOnce(&mut Shell) -> Exec) -> u8 {
    sh.traps.retain(|&number, action| {
        if action.is_empty() {
            return true;
        }
        if number != 0 {
            sys::set_disposition(number, Disposition::Default);
        }
        false
    });
    sh.jobs.clear();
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
    match script::run_text(sh, String::from_utf8_lossy(&action).into_owned()) {
        Ok(_) => status,
        flow => child_status(flow),
    }
}
