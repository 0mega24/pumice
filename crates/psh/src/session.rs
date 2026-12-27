//! The mark of a session: all that the shell starts inherits it, however it leaves the shell. It finds the
//! processes to end at the limit of `--limits pids=N` and at the end of `--timeout`.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::io;
use std::sync::OnceLock;
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime};

use crate::builtin::limits::{host_tasks, of_session};
use crate::redir;
use crate::shell::report_limit;
use crate::sys::{self, Resource};

/// The soft limit of the locks of a file, which Linux does not use since 2.4: the PID of the shell and
/// a part of the time of its start. Without [`sys::LOOKS`].
struct Mark {
    value: u64,
    first: i32,
    start: Instant,
}

static MARK: OnceLock<Mark> = OnceLock::new();

/// How often a shell that waits looks for the limit.
const TICK: Duration = Duration::from_millis(250);

/// The longest time that a process watches what a run left, and that the end of a session takes.
const LONGEST: Duration = Duration::from_secs(30);

thread_local! {
    /// The shells that this one comes from. They end by themselves at the limit, with their status.
    static ANCESTORS: RefCell<Vec<i32>> = const { RefCell::new(Vec::new()) };

    /// The next look for the limit; only in the shell itself.
    static NEXT: Cell<Option<Instant>> = const { Cell::new(None) };

    /// The shell saw the limit in a wait, and the command that runs did not report it yet.
    static MET: Cell<bool> = const { Cell::new(false) };
}

/// Marks the shell, which `looks` for the limit of processes or not. The mark of a shell that lives and looks stays:
/// its session has this shell too.
pub(crate) fn mark(looks: bool) {
    let looks_now = |old: u64| {
        let first = i32::try_from(old.rotate_right(32) & u64::from(u32::MAX));
        old & sys::LOOKS != 0 && first.is_ok_and(|first| sys::soft_locks(first) == Some(old))
    };
    let first = sys::pid();
    if sys::soft_locks(first).is_some_and(looks_now) {
        return;
    }
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default();
    let pid = u64::from(first.unsigned_abs()).rotate_left(32);
    let value = pid.wrapping_add(now.subsec_nanos().into());
    if set(value.wrapping_add(if looks { sys::LOOKS } else { 0 })) {
        let _first = MARK.set(Mark { value, first, start: Instant::now() });
    }
}

/// Sets the mark of this process, and of all that it starts from now on.
fn set(value: u64) -> bool {
    let locks = Resource::RLIMIT_LOCKS;
    sys::limits(locks).is_ok_and(|(_, hard)| sys::set_limits(locks, Some(value), hard).is_ok())
}

pub(crate) fn add_ancestor(pid: i32) {
    ANCESTORS.with_borrow_mut(|all| all.push(pid));
    NEXT.set(None);
}

/// From now on this process looks for the limit in its waits.
pub(crate) fn watch() {
    if let (Some(_), Some(_)) = (MARK.get(), of_session(Resource::RLIMIT_NPROC)) {
        NEXT.set(Instant::now().checked_add(TICK));
        // Without the pipe each wait looks each 2 ms.
        drop(psh_editor::open_wake(redir::high));
    }
}

/// Looks for the limit when it is time, and ends the session there. Gives the time of the next look.
pub(crate) fn look() -> Option<Instant> {
    let next = NEXT.get()?;
    if !is_past(next) {
        return Some(next);
    }
    if is_full() {
        MET.set(stop());
    }
    NEXT.set(Instant::now().checked_add(TICK));
    NEXT.get()
}

/// The error of the limit that a wait saw, once.
pub(crate) fn take_met() -> Option<io::Error> {
    MET.take().then(|| sys::session_limit(true, true))
}

/// Ends the session. False when another shell met the limit before: it writes the line.
fn stop() -> bool {
    let first = sys::meet_limit();
    sleep(if first { Duration::ZERO } else { Duration::from_secs(1) });
    end();
    first
}

/// The machine has as many tasks as the limit permits, and enough of them are of this session. Not a fork that
/// fails: a bomb leaves a place free most of the time. The kernel counts only the tasks of the user, so this is no
/// proof that a fork fails. A bomb alone has all of the number, and 90 % find it.
fn is_full() -> bool {
    of_session(Resource::RLIMIT_NPROC)
        .is_some_and(|(_, most)| host_tasks().is_some_and(|tasks| tasks >= most))
        && has(|most| most - most / 10)
}

/// At least half of the permitted number are of this session, and a fork failed. With less, another session fills
/// the machine.
pub(crate) fn has_half() -> bool {
    has(|most| most.div_ceil(2))
}

/// The session has the part of the permitted number that `part` gives.
fn has(part: impl Fn(usize) -> usize) -> bool {
    let most = of_session(Resource::RLIMIT_NPROC).and_then(|(most, _)| most.parse().ok());
    let (Some(least), Some(mark)) = (most.map(part), MARK.get()) else { return false };
    // Only the mark: with more calls for each one, a tight loop has the processor for many seconds more. One that ended
    // counts until its parent reaps it, and a thread can count, as for the kernel.
    ids(mark).filter(|&pid| sys::has_mark(pid, mark.value)).take(least).count() == least
}

/// Sends the signal `number` to each process of the session but this shell and its ancestors; with `near`, only to
/// those in the same kernel session. Gives the ID of each one, and whether it still runs.
fn marked(near: bool, number: i32) -> impl Iterator<Item = (i32, bool)> {
    unseen(HashSet::new(), near, number)
}

/// As [`marked`], but not to the processes `seen`.
fn unseen(seen: HashSet<i32>, near: bool, number: i32) -> impl Iterator<Item = (i32, bool)> {
    let me = sys::pid();
    let kept = ANCESTORS.with_borrow(Clone::clone);
    let others =
        move |pid: &i32| *pid != 1 && *pid != me && !kept.contains(pid) && !seen.contains(pid);
    MARK.get().into_iter().flat_map(move |mark| {
        ids(mark).filter(others.clone()).filter_map(move |pid| {
            // A program that took the place of the shell. Its parent is not of the session, and could take a stop
            // for one of a user.
            let stops = pid == mark.first && number == sys::SIGSTOP;
            let number = if stops { sys::SIGKILL } else { number };
            Some((pid, sys::signal_marked(pid, mark.value, near, number)?))
        })
    })
}

/// The IDs that a process of the session can have: the range since its start when it is small, else those of `/proc`.
fn ids(mark: &Mark) -> Box<dyn Iterator<Item = i32>> {
    let number = |path: &str| {
        let text = std::fs::read_to_string(path).ok()?;
        text.split_whitespace().next_back()?.parse::<i32>().ok()
    };
    let last = number("/proc/loadavg")
        .filter(|last| last.checked_sub(mark.first).is_some_and(|way| (1..10_000).contains(&way)));
    // The numbers start again after the highest. No machine makes 100 processes in 1 ms.
    let turn = |most: i32| mark.start + Duration::from_micros(10) * most.unsigned_abs();
    let turned = number("/proc/sys/kernel/pid_max").is_none_or(|most| is_past(turn(most)));
    if let (Some(last), false) = (last, turned) {
        return Box::new(mark.first..=last);
    }
    let all = std::fs::read_dir("/proc").into_iter().flatten().flatten();
    Box::new(all.filter_map(|entry| entry.file_name().to_str()?.parse().ok()))
}

/// Ends all processes of the session but this shell and its ancestors.
pub(crate) fn end() {
    end_marked(false);
}

/// First each process stops, until three looks find no new one: a fork that runs while its process gets the signal
/// makes one more, and that one goes on. So the bomb can not fill the places that `SIGKILL` makes free.
fn end_marked(near: bool) {
    let until = Instant::now() + LONGEST;
    let mut seen = HashSet::new();
    // A process that waits for a device does not end.
    while !is_past(until) {
        let mut quiet = 0;
        while quiet != 3 && !is_past(until) {
            // To stop one again takes time that a tight loop uses to grow.
            let new: Vec<i32> = unseen(seen.clone(), near, sys::SIGSTOP).map(|one| one.0).collect();
            quiet = if new.is_empty() { quiet + 1 } else { 0 };
            seen.extend(new);
            sleep(Duration::from_millis(2));
        }
        let killed = marked(near, sys::SIGKILL).inspect(|_| crate::shell::pause("kill"));
        if killed.filter(|one| one.1).count() == 0 {
            return;
        }
    }
}

fn is_past(time: Instant) -> bool {
    time.checked_duration_since(Instant::now()).is_none()
}

/// The end of the time of the run: `SIGTERM` for the processes that did not leave the kernel session of the shell, but
/// not for the `group` of the run, which gets its own. A server that left with `setsid` can be one that other work uses.
pub(crate) fn terminate(group: i32) {
    let known: HashSet<i32> =
        MARK.get().into_iter().flat_map(ids).filter(|&pid| sys::group_of(pid) == group).collect();
    // A process that stopped gets the signal only after `SIGCONT`.
    for number in [sys::SIGTERM, sys::SIGCONT] {
        unseen(known.clone(), true, number).for_each(drop);
    }
}

/// Waits `until` the processes that got `SIGTERM` ended, then ends them.
pub(crate) fn time_out(until: Instant) {
    while marked(true, 0).any(|one| one.1) {
        if is_past(until) {
            return end_marked(true);
        }
        sleep(Duration::from_millis(10));
    }
}

fn is_left() -> bool {
    marked(false, 0).any(|one| one.1)
}

/// Starts a process that ends the session at its limit when the shell does not look: for a while, and only as long as
/// a process of the session is left.
fn keep() {
    sys::detach(|| {
        let until = Instant::now() + LONGEST;
        while !is_past(until) && is_left() {
            if is_full() {
                return end();
            }
            sleep(Duration::from_millis(100));
        }
    });
}

/// Before a program takes the place of the shell. Only the shell itself has a next look, not one of its children.
pub(crate) fn hand_over() {
    if let (Some(_), Some(mark)) = (NEXT.get(), MARK.get()) {
        keep();
        // The program does not look: a psh below it makes a mark of its own.
        set(mark.value);
    }
}

/// The end of the shell. True when the processes that it leaves fill the limit now.
pub(crate) fn leave() -> bool {
    let (Some(_), true) = (of_session(Resource::RLIMIT_NPROC), is_left()) else { return false };
    if !is_full() {
        keep();
        return false;
    }
    if stop() {
        let text = sys::session_limit(true, true).to_string() + sys::hint(Resource::RLIMIT_NPROC);
        report_limit("limit", (0, 0), "", 254, &text);
    }
    true
}
