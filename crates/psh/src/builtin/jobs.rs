//! The job table, and `jobs`, `fg`, `bg`, `wait` and `kill` (XCU 2.9.3.1, 2.11, `jobs`, `fg`, `bg`,
//! `wait`, `kill`). Messages and statuses are those of dash.

use std::io::Write;
use std::ops::ControlFlow;
use std::os::fd::{AsFd, AsRawFd};

use super::{options, trap, write_out};
use crate::bytes::lines_for;
use crate::redir::{copy_above, high};
use crate::shell::{Exec, Flow, Job, Shell, Terminal, report, report_line};
use crate::sys::{self, Change, Waited};

/// The highest signal number plus one, as dash counts it on Linux.
const NSIG: i32 = 65;

const KILL_USAGE: &str = "kill: Usage: kill [-s sigspec | -signum | -sigspec] [pid | job]... or\n\
                          kill -l [exitstatus]";

/// Turns job control on or off after `-m` changed (XCU 2.11). The shell takes its controlling
/// terminal, also when its standard streams are files. An interactive shell that can not take it
/// gives up job control; a script and a subshell have job control without a terminal (dash).
pub(crate) fn monitor(sh: &mut Shell) {
    sh.job_control = sh.options.monitor;
    if !sh.job_control {
        release(sh);
        return;
    }
    let tty = match sys::open_file(b"/dev/tty", sys::Open::Read) {
        Ok(fd) => high(fd).ok(),
        Err(_) => sys::is_tty(2).then(|| copy_above(2, &[]).ok()).flatten(),
    };
    let found = tty.is_some();
    sh.terminal = tty.filter(|_| sh.pid == sys::pid()).and_then(|fd| {
        let group = sys::take_terminal(fd.as_fd(), sh.options.interactive)?;
        let mode = sys::tty_mode(fd.as_fd());
        Some(Terminal { fd, group, mode })
    });
    if found && sh.terminal.is_none() && sh.options.interactive {
        report_line(0, "can't access tty; job control turned off");
        (sh.options.monitor, sh.job_control) = (false, false);
    }
}

/// Gives the terminal back to the group that had it before job control, and joins that group.
pub(crate) fn release(sh: &mut Shell) {
    if let Some(terminal) = sh.terminal.take() {
        sys::release_terminal(terminal.fd.as_fd(), terminal.group);
    }
}

/// The process group of the next child of a job, with job control: `first` is the first process
/// of the job, 0 for the first one. A job in the `foreground` gets the terminal.
pub(crate) fn group(sh: &Shell, first: i32, foreground: bool) -> Option<sys::Group> {
    let tty = sh.terminal.as_ref().filter(|_| foreground).map(|t| t.fd.as_raw_fd());
    sh.job_control.then_some(sys::Group { id: first, tty })
}

/// Adds a job and gives its index. A job in the `background` becomes the current job.
pub(crate) fn add(sh: &mut Shell, pids: &[i32], text: String, background: bool) -> usize {
    // The kernel gave these pids to new processes.
    for pid in pids {
        sh.reported.remove(pid);
    }
    // One of the first `len + 1` numbers is free.
    let number = (1..=sh.jobs.len() + 1).find(|&n| sh.jobs.iter().all(|job| job.number != n));
    let number = number.unwrap_or(0);
    let pgid = pids.first().copied().unwrap_or(0);
    let procs = pids.iter().map(|&pid| (pid, None)).collect();
    sh.jobs.push(Job { number, pgid, procs, changed: false, waited: false, text });
    if background {
        make_current(sh, number);
    }
    sh.jobs.len() - 1
}

/// Waits for the job at `index` in the foreground, after SIGCONT with `resume` (XCU 2.11). Then
/// the shell takes the terminal back, with its own mode when a signal stopped or ended the job,
/// so that a stopped editor leaves no raw mode. SIGINT that ended the job stops an interactive
/// shell that has no trap for it too, as in dash. Gives the status of each process.
pub(crate) fn foreground(sh: &mut Shell, index: usize, resume: bool) -> Vec<Change> {
    let Some(job) = sh.jobs.get_mut(index) else {
        return Vec::new();
    };
    if let Some(terminal) = &sh.terminal {
        sys::set_foreground(terminal.fd.as_fd(), job.pgid);
    }
    if resume {
        drop(sys::kill_group(job.pgid, sys::SIGCONT));
    }
    let group = job.pgid;
    trap::pass_interrupt(sh.options.interactive, -group);
    for (pid, change) in job.procs.iter_mut().filter(|(_, change)| change.is_none()) {
        *change = Some(loop {
            let until = sh.prompt.kill_due();
            match sys::await_pid(*pid, true, Some(group), until) {
                Waited::Changed(new) => break new,
                Waited::NotChild => break Change::Exited(127),
                Waited::Running | Waited::Interrupted => sh.ipc.hang_up(&sh.traps),
            }
        });
    }
    let statuses = job.procs.iter().filter_map(|&(_, change)| change).collect();
    let state = state(job);
    let number = job.number;
    if !matches!(state, Some(Change::Stopped(_))) {
        sys::end_group(group);
    }
    if let Some(terminal) = &mut sh.terminal {
        let tty = terminal.fd.as_fd();
        sys::set_foreground(tty, sys::pid());
        match (state, &terminal.mode) {
            (Some(Change::Exited(_)), _) => terminal.mode = sys::tty_mode(tty),
            (_, Some(mode)) => sys::set_tty_mode(tty, mode),
            (_, None) => {}
        }
    }
    match state {
        Some(Change::Stopped(_)) => {
            make_current(sh, number);
            let text = show(sh, &[index], None);
            // A report that can not be written has nowhere else to go.
            drop(std::io::stderr().write_all(&lines_for(2, &[b"\n", text.as_slice()].concat())));
        }
        Some(Change::Killed(sys::SIGINT))
            if sh.options.interactive && !sh.traps.contains_key(&sys::SIGINT) =>
        {
            remove(sh, index);
            drop(std::io::stderr().write_all(b"\n"));
            drop(sys::kill(sys::pid(), sys::SIGINT));
        }
        _ => remove(sh, index),
    }
    statuses
}

/// Reports the jobs that changed since the last report, and removes the ones that ended (XCU 2.11
/// `-m`). Runs before a prompt, and at once with `set -b`.
pub(crate) fn notify(sh: &mut Shell) {
    if !sh.job_control {
        return;
    }
    update(sh);
    let changed: Vec<usize> =
        sh.jobs.iter().enumerate().filter(|(_, job)| job.changed).map(|(i, _)| i).collect();
    let done = changed
        .iter()
        .filter_map(|&index| sh.jobs.get(index))
        .filter(|job| ended(job) && !job.waited);
    sh.reported.extend(done.flat_map(|job| &job.procs).filter_map(|&(pid, c)| Some((pid, c?))));
    let text = show(sh, &changed, None);
    drop(std::io::stderr().write_all(&lines_for(2, &text)));
}

/// Warns and gives true when a job is stopped, unless the last command warned already (dash):
/// then `exit` and the end of input do not end the shell.
pub(crate) fn warn_stopped(sh: &mut Shell) -> bool {
    let stopped = sh.jobs.iter().any(|job| matches!(state(job), Some(Change::Stopped(_))));
    if !sh.job_control || !stopped || sh.exit_warning > 0 {
        return false;
    }
    sh.exit_warning = 2;
    drop(std::io::stderr().write_all(b"You have stopped jobs.\n"));
    true
}

/// Reads the changes of the jobs without waiting.
fn update(sh: &mut Shell) {
    let stops = sh.job_control;
    for job in &mut sh.jobs {
        for (pid, change) in &mut job.procs {
            if matches!(change, None | Some(Change::Stopped(_)))
                && let Waited::Changed(new) = sys::wait_pid(*pid, false, stops)
            {
                *change = Some(new);
                job.changed = true;
            }
        }
    }
}

/// The text of the current job when it runs, else of the newest job that runs.
pub(crate) fn running(sh: &mut Shell) -> Option<&str> {
    update(sh);
    let runs = || sh.jobs.iter().filter(|job| state(job).is_none());
    let current = runs().find(|job| Some(job.number) == sh.current);
    current.or_else(|| runs().next_back()).map(|job| job.text.as_str())
}

/// The state of `job`: `None` while a process runs, else the first stop or the end of the last
/// process.
fn state(job: &Job) -> Option<Change> {
    if job.procs.iter().any(|(_, change)| change.is_none()) {
        return None;
    }
    let stopped =
        job.procs.iter().find_map(|&(_, c)| c.filter(|c| matches!(c, Change::Stopped(_))));
    stopped.or_else(|| job.procs.last().and_then(|&(_, change)| change))
}

/// The first word of each job, for `compgen`: of the running or stopped ones, or of all (`job`).
pub(super) fn names(sh: &Shell, which: &str) -> Vec<Vec<u8>> {
    let listed = sh.jobs.iter().filter(|job| match state(job) {
        None => which != "stopped",
        Some(Change::Stopped(_)) => which != "running",
        Some(_) => which == "job",
    });
    let word = |job: &Job| job.text.split_whitespace().next().unwrap_or_default().into();
    listed.map(word).collect()
}

fn ended(job: &Job) -> bool {
    matches!(state(job), Some(Change::Exited(_) | Change::Killed(_)))
}

/// The lines of `jobs` for the jobs at `indexes`, in increasing order; `format` is `l` or `p`.
/// The jobs that ended leave the table (dash).
fn show(sh: &mut Shell, indexes: &[usize], format: Option<u8>) -> Vec<u8> {
    let mut text = Vec::new();
    for job in indexes.iter().filter_map(|&index| sh.jobs.get(index)) {
        let mark = match Some(job.number) {
            n if n == sh.current => '+',
            n if n == sh.previous => '-',
            _ => ' ',
        };
        let state = match state(job) {
            None => "Running".to_owned(),
            Some(Change::Exited(0)) => "Done".to_owned(),
            Some(Change::Exited(status)) => format!("Done({status})"),
            Some(Change::Killed(number) | Change::Stopped(number)) => sys::signal_text(number),
        };
        let pgid = if format == Some(b'l') { format!("{} ", job.pgid) } else { String::new() };
        let head = format!("[{}] {mark} {pgid}{state}", job.number);
        let line = if format == Some(b'p') {
            format!("{}\n", job.pgid)
        } else {
            format!("{head:<32} {}\n", job.text)
        };
        text.extend_from_slice(line.as_bytes());
    }
    for &index in indexes.iter().rev() {
        let Some(job) = sh.jobs.get_mut(index) else { continue };
        job.changed = false;
        if ended(job) {
            remove(sh, index);
        }
    }
    text
}

fn make_current(sh: &mut Shell, number: usize) {
    if sh.current != Some(number) {
        sh.previous = sh.current.replace(number);
    }
}

/// Removes the job at `index`. A free current or previous slot gets a stopped job first (XCU
/// `jobs`), else the newest.
fn remove(sh: &mut Shell, index: usize) {
    if index >= sh.jobs.len() {
        return;
    }
    let number = Some(sh.jobs.remove(index).number);
    if sh.current == number {
        sh.current = sh.previous.take();
    }
    if sh.previous == number {
        sh.previous = None;
    }
    let pick = |shell: &Shell| {
        let taken = [shell.current, shell.previous];
        let free = shell.jobs.iter().filter(|j| !taken.contains(&Some(j.number)));
        free.max_by_key(|job| matches!(state(job), Some(Change::Stopped(_)))).map(|job| job.number)
    };
    if sh.current.is_none() {
        sh.current = pick(sh);
    }
    if sh.previous.is_none() {
        sh.previous = pick(sh);
    }
}

/// The index of the job that `id` names (XBD 3.204): `%%`, `%+` or `None` (the current job),
/// `%-`, `%n`, `%text` (the command starts with it) or `%?text` (the command contains it).
/// Reports the error, as dash words it, when there is no such job.
fn find(sh: &Shell, src: &str, offset: usize, name: &str, id: Option<&[u8]>) -> Option<usize> {
    let id = String::from_utf8_lossy(id.unwrap_or(b"%%"));
    let by_number =
        |number: Option<usize>| sh.jobs.iter().position(|job| Some(job.number) == number);
    let matching = |found: &dyn Fn(&Job) -> bool| {
        let mut all = sh.jobs.iter().enumerate().filter(|(_, job)| found(job)).map(|(i, _)| i);
        (all.next(), all.next())
    };
    let found = match &*id {
        "%%" | "%+" | "%" => {
            let found = by_number(sh.current);
            if found.is_none() {
                report(src, offset, format_args!("{name}: No current job"));
            }
            return found;
        }
        "%-" => (by_number(sh.previous), None),
        _ => match id.strip_prefix('%') {
            Some(text) if text.bytes().all(|b| b.is_ascii_digit()) => {
                (by_number(text.parse().ok()), None)
            }
            Some(text) => match text.strip_prefix('?') {
                Some(part) => matching(&|job| job.text.contains(part)),
                None => matching(&|job| job.text.starts_with(text)),
            },
            None => (None, None),
        },
    };
    match found {
        (Some(index), None) => Some(index),
        (Some(_), Some(_)) => {
            report(src, offset, format_args!("{name}: {id}: ambiguous"));
            None
        }
        (None, _) => {
            report(src, offset, format_args!("{name}: No such job: {id}"));
            None
        }
    }
}

/// `jobs [-l | -p] [job_id...]`: writes the state of the jobs, or of all of them (XCU `jobs`).
pub(super) fn jobs(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    let Some((letters, operands)) = options(src, offset, "jobs", args, b"lp") else {
        return 2;
    };
    update(sh);
    let found = operands.iter().map(|id| find(sh, src, offset, "jobs", Some(id))).collect();
    let Some(mut indexes): Option<Vec<usize>> = found else {
        return 2;
    };
    if operands.is_empty() {
        indexes = (0..sh.jobs.len()).collect();
    }
    indexes.sort_unstable();
    indexes.dedup();
    let text = show(sh, &indexes, letters.last().copied());
    write_out(src, offset, "jobs", &lines_for(1, &text))
}

/// `fg [job_id]` and `bg [job_id...]`: continues the job, by default the current one, in the
/// foreground and waits for it, or in the background (XCU `fg`, `bg`). Without job control they
/// fail.
pub(super) fn resume(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>], fg: bool) -> u8 {
    let name = if fg { "fg" } else { "bg" };
    if !sh.job_control {
        report(src, offset, format_args!("{name}: no job control"));
        return 2;
    }
    let mut ids: Vec<Option<&[u8]>> = args.iter().map(|arg| Some(arg.as_slice())).collect();
    if ids.is_empty() {
        ids.push(None);
    }
    for id in ids {
        let Some(index) = find(sh, src, offset, name, id) else {
            return 2;
        };
        let Some(job) = sh.jobs.get_mut(index) else { continue };
        for (_, change) in &mut job.procs {
            if matches!(change, Some(Change::Stopped(_))) {
                *change = None;
            }
        }
        let (number, pgid, last) = (job.number, job.pgid, job.procs.last().map(|p| p.0));
        let line =
            if fg { format!("{}\n", job.text) } else { format!("[{number}] {}\n", job.text) };
        // The job gets the terminal before the line shows, so that a key typed after it goes to
        // the job.
        if let Some(terminal) = sh.terminal.as_ref().filter(|_| fg) {
            sys::set_foreground(terminal.fd.as_fd(), pgid);
        }
        let written = write_out(src, offset, name, &lines_for(1, line.as_bytes()));
        make_current(sh, number);
        if fg {
            return foreground(sh, index, true).last().map_or(written, |change| change.status());
        }
        drop(sys::kill_group(pgid, sys::SIGCONT));
        // `$!` names the last process of a job that `bg` starts again (XCU 2.5.2).
        sh.last_bg = last;
    }
    0
}

/// `wait [pid | job_id...]`: with no operand waits for every background job and gives 0. With
/// operands gives the status of the last one, or 127 for a process that is not a child of the
/// shell. A trapped signal that arrives stops the wait with 128 plus its number, after its trap
/// runs.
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
        // The process substitutions too, as in bash.
        for pid in sh.process_pids.clone() {
            if let Err(signal) = wait_substitution(sh, pid)? {
                return Ok(signal);
            }
        }
        sh.reported.clear();
        return Ok(0);
    }
    let mut status = 127;
    for operand in operands {
        let (index, pid) = if operand.starts_with(b"%") {
            let Some(index) = find(sh, src, offset, "wait", Some(operand)) else {
                return Ok(2);
            };
            (index, None)
        } else {
            let Some(pid) = parse_number(operand) else {
                report(src, offset, format_args!("wait: Illegal number: {}", lossy(operand)));
                return Ok(2);
            };
            // An unknown pid counts as a process that exited with 127 (XCU `wait`).
            let found = sh.jobs.iter().position(|job| job.procs.iter().any(|&(p, _)| p == pid));
            let Some(index) = found else {
                // A process substitution that still runs.
                if sh.process_pids.contains(&pid) {
                    match wait_substitution(sh, pid)? {
                        Ok(change) => status = change.status(),
                        Err(signal) => return Ok(signal),
                    }
                    continue;
                }
                status = sh.reported.remove(&pid).map_or(127, Change::status);
                continue;
            };
            (index, Some(pid))
        };
        if let ControlFlow::Break(signal) = wait_job(sh, index)? {
            return Ok(signal);
        }
        let procs = sh.jobs.get(index).map_or(&[][..], |job| job.procs.as_slice());
        let change = match pid {
            Some(pid) => procs.iter().find(|&&(p, _)| p == pid),
            None => procs.last(),
        };
        status = change.and_then(|&(_, change)| change).map_or(127, Change::status);
    }
    Ok(status)
}

/// Waits for each process of the job at `index` to end or stop, or gives `Break` with 128 plus
/// the number of the signal that stopped the wait, after the trap of that signal ran.
fn wait_job(sh: &mut Shell, index: usize) -> Result<ControlFlow<u8>, Flow> {
    let running: Vec<i32> = sh.jobs.get(index).map_or_else(Vec::new, |job| {
        job.procs.iter().filter(|(_, change)| change.is_none()).map(|&(pid, _)| pid).collect()
    });
    for pid in running {
        let change = match await_change(sh, pid)? {
            Ok(change) => change,
            Err(signal) => return Ok(ControlFlow::Break(signal)),
        };
        if let Some(job) = sh.jobs.get_mut(index) {
            job.changed = true;
            if let Some(entry) = job.procs.iter_mut().find(|(p, _)| *p == pid) {
                entry.1 = Some(change);
            }
        }
    }
    if let Some(job) = sh.jobs.get_mut(index) {
        job.waited = ended(job);
    }
    Ok(ControlFlow::Continue(()))
}

/// Waits for the process substitution `pid`. It stays in the list when a signal stops the wait, for
/// the next `wait`.
fn wait_substitution(sh: &mut Shell, pid: i32) -> Result<Result<Change, u8>, Flow> {
    let done = await_change(sh, pid)?;
    if done.is_ok() {
        sh.process_pids.retain(|&p| p != pid);
    }
    Ok(done)
}

/// Waits for the process `pid` to end or stop. A signal that stops the wait gives `Err` with 128
/// plus its number, after its trap ran.
fn await_change(sh: &mut Shell, pid: i32) -> Result<Result<Change, u8>, Flow> {
    loop {
        // A signal that arrived before the wait would not stop it, so look first. A signal
        // that arrives between this check and the system call is still missed.
        let signal = sys::pending_signal();
        let waited = if signal.is_some() {
            Waited::Interrupted
        } else {
            sys::await_pid(pid, sh.job_control, None, None)
        };
        match waited {
            Waited::Changed(change) => return Ok(Ok(change)),
            Waited::NotChild => return Ok(Ok(Change::Exited(127))),
            // The time of a hook is over: this does not give the status of the wait.
            Waited::Running if sys::time_over() => trap::run_pending(sh)?,
            Waited::Running => {}
            Waited::Interrupted => {
                let Some(number) = signal.or_else(sys::pending_signal) else {
                    continue;
                };
                trap::run_pending(sh)?;
                return Ok(Err(u8::try_from(128 + number).unwrap_or(u8::MAX)));
            }
        }
    }
}

/// `kill [-s name | -name | -number] pid...` and `kill -l [status]`.
pub(super) fn kill(sh: &Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> Exec {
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
        if rest.first().is_some_and(|arg| arg == b"--") {
            rest = rest.get(1..).unwrap_or_default();
        }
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
        // A job gets the signal as a process group, also without job control, as in dash.
        let job = operand.starts_with(b"%").then(|| find(sh, src, offset, "kill", Some(operand)));
        let pid = match job {
            Some(Some(index)) => sh.jobs.get(index).map(|found| -found.pgid),
            Some(None) => return Ok(2),
            // A negative number is a process group (XCU `kill`).
            None => match operand.strip_prefix(b"-") {
                Some(group) => parse_number(group).map(|group| -group),
                None => parse_number(operand),
            },
        };
        let Some(pid) = pid else {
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
