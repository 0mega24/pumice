//! `wait` and `kill` (XCU 2.9.3.1, `wait`, `kill`). Messages and statuses are those of dash.

use std::ops::ControlFlow;

use super::{options, trap, write_out};
use crate::shell::{Exec, Flow, Shell, report, unsupported};
use crate::sys::{self, Waited};

/// The highest signal number plus one, as dash counts it on Linux.
const NSIG: i32 = 65;

const KILL_USAGE: &str = "kill: Usage: kill [-s sigspec | -signum | -sigspec] [pid | job]... or\n\
                          kill -l [exitstatus]";

/// `wait [pid...]`: with no operand waits for every background process and gives 0. With
/// operands gives the status of the last one that is a background process of this shell, else 127. A trapped signal that arrives stops the wait with 128 plus its number, after
/// its trap runs.
pub(super) fn wait(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> Exec {
    let Some((_, operands)) = options(src, offset, "wait", args, b"") else {
        return Ok(2);
    };
    if operands.is_empty() {
        for index in 0..sh.jobs.len() {
            if let ControlFlow::Break(signal) = wait_job(sh, index)? {
                return Ok(signal);
            }
        }
        return Ok(0);
    }
    // An unknown pid counts as a process that exited with 127 (XCU `wait`).
    let mut status = 127;
    for operand in operands {
        let Some(pid) = parse_number(operand) else {
            report(src, offset, format_args!("wait: Illegal number: {}", lossy(operand)));
            return Ok(2);
        };
        let Some(index) = sh.jobs.iter().position(|job| job.pid == pid) else {
            status = 127;
            continue;
        };
        match wait_job(sh, index)? {
            ControlFlow::Continue(done) => status = done,
            ControlFlow::Break(signal) => return Ok(signal),
        }
    }
    Ok(status)
}

/// Waits for the job at `index`. Gives its status, or `Break` with 128 plus the number of the
/// signal that stopped the wait, after the trap of that signal ran.
fn wait_job(sh: &mut Shell, index: usize) -> Result<ControlFlow<u8, u8>, Flow> {
    let Some(job) = sh.jobs.get(index).copied() else {
        return Ok(ControlFlow::Continue(127));
    };
    if let Some(status) = job.status {
        return Ok(ControlFlow::Continue(status));
    }
    loop {
        // A signal that arrived before the wait would not stop it, so look first. A signal that
        // arrives between this check and the system call is still missed.
        let signal = sys::pending_signal();
        let waited = if signal.is_some() { Waited::Interrupted } else { sys::wait_pid(job.pid) };
        match waited {
            Waited::Status(status) => {
                if let Some(entry) = sh.jobs.get_mut(index) {
                    entry.status = Some(status);
                }
                return Ok(ControlFlow::Continue(status));
            }
            Waited::NotChild => return Ok(ControlFlow::Continue(127)),
            Waited::Interrupted => {
                let Some(number) = signal.or_else(sys::pending_signal) else {
                    continue;
                };
                trap::run_pending(sh)?;
                return Ok(ControlFlow::Break(u8::try_from(128 + number).unwrap_or(u8::MAX)));
            }
        }
    }
}

/// `kill [-s name | -name | -number] pid...` and `kill -l [status]`.
pub(super) fn kill(src: &str, offset: usize, args: &[Vec<u8>]) -> Exec {
    let usage = || {
        report(src, offset, KILL_USAGE);
        Ok(2)
    };
    if args.is_empty() {
        return usage();
    }
    let mut number = 15;
    let mut list = false;
    let mut rest = args;
    if let Some(signal) = args.first().and_then(|arg| arg.strip_prefix(b"-")).and_then(decode) {
        number = signal;
        rest = args.get(1..).unwrap_or_default();
    } else {
        // The same letters as `nextopt("ls:")` in dash, over each argument that starts with `-`.
        while let Some((arg, tail)) = rest.split_first() {
            if arg == b"--" {
                rest = tail;
                break;
            }
            let Some(letters) = arg.strip_prefix(b"-").filter(|letters| !letters.is_empty()) else {
                break;
            };
            rest = tail;
            for (at, &letter) in letters.iter().enumerate() {
                match letter {
                    b'l' => list = true,
                    b's' => {
                        let given = letters.get(at + 1..).filter(|name| !name.is_empty());
                        let Some(name) = given.or_else(|| {
                            let (name, after) = rest.split_first()?;
                            rest = after;
                            Some(name.as_slice())
                        }) else {
                            report(src, offset, "kill: No arg for -s option");
                            return Ok(2);
                        };
                        let Some(signal) = decode(name) else {
                            let name = lossy(name);
                            report(
                                src,
                                offset,
                                format_args!("kill: invalid signal number or name: {name}"),
                            );
                            return Ok(2);
                        };
                        number = signal;
                        break;
                    }
                    other => {
                        let other = char::from(other);
                        report(src, offset, format_args!("kill: Illegal option -{other}"));
                        return Ok(2);
                    }
                }
            }
        }
    }
    if list {
        return Ok(list_signals(src, offset, rest.first()));
    }
    if rest.is_empty() {
        return usage();
    }
    let mut status = 0;
    for operand in rest {
        if operand.starts_with(b"%") {
            return unsupported(src, offset, "kill: job operands");
        }
        let Some(pid) = parse_number(operand) else {
            report(src, offset, format_args!("kill: Illegal number: {}", lossy(operand)));
            return Ok(2);
        };
        if let Err(err) = sys::kill(pid, number) {
            report(src, offset, format_args!("kill: {}\n", sys::error_text(&err)));
            status = 1;
        }
    }
    Ok(status)
}

/// `kill -l`: all names, or the name of the signal that gave the exit status `operand`.
fn list_signals(src: &str, offset: usize, operand: Option<&Vec<u8>>) -> u8 {
    let mut text = Vec::new();
    let Some(operand) = operand else {
        for number in 0..NSIG {
            text.extend_from_slice(label(number).as_bytes());
            text.push(b'\n');
        }
        return write_out(src, offset, "kill", &text);
    };
    let Some(status) = parse_number(operand) else {
        report(src, offset, format_args!("kill: Illegal number: {}", lossy(operand)));
        return 2;
    };
    let number = match status {
        1..NSIG => status,
        129..=192 => status - 128,
        _ => {
            let shown = lossy(operand);
            report(
                src,
                offset,
                format_args!("kill: invalid signal number or exit status: {shown}"),
            );
            return 2;
        }
    };
    text.extend_from_slice(label(number).as_bytes());
    text.push(b'\n');
    write_out(src, offset, "kill", &text)
}

/// The name that dash lists for a signal number: 0, 16, 32 and 33 have none on Linux.
fn label(number: i32) -> String {
    match number {
        0 | 16 | 32 | 33 => number.to_string(),
        34 => "RTMIN".to_owned(),
        35..=49 => format!("RTMIN+{}", number - 34),
        50..=63 => format!("RTMAX-{}", 64 - number),
        64 => "RTMAX".to_owned(),
        _ => sys::signal_name(number).map_or_else(|| number.to_string(), str::to_owned),
    }
}

/// The signal number of `-s` or `-name` in `kill`: a number up to 64, or a name. `EXIT` is not a
/// signal here.
fn decode(arg: &[u8]) -> Option<i32> {
    if let Some(number) = parse_number(arg) {
        return (number < NSIG).then_some(number);
    }
    if arg.eq_ignore_ascii_case(b"EXIT") {
        return None;
    }
    sys::signal_number(arg)
}

/// The value of a non-empty run of decimal digits.
fn parse_number(arg: &[u8]) -> Option<i32> {
    if !arg.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(arg).ok()?.parse().ok()
}

fn lossy(arg: &[u8]) -> std::borrow::Cow<'_, str> {
    String::from_utf8_lossy(arg)
}
