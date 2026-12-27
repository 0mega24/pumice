//! System calls. The only module that uses `nix` or `unsafe`.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::{Cell, RefCell};
use std::ffi::{CStr, CString, OsStr, c_char, c_int};
use std::fs::File;
use std::io::{self, IoSlice, Write};
use std::num::NonZeroUsize;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, IntoRawFd, OwnedFd, RawFd};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use nix::errno::Errno;
use nix::fcntl::{FcntlArg, FdFlag, OFlag, fcntl, open};
pub(crate) use nix::libc::{
    SIGCHLD, SIGCONT, SIGHUP, SIGINT, SIGKILL, SIGPIPE, SIGQUIT, SIGSTOP, SIGTERM, SIGTSTP,
    SIGTTIN, SIGTTOU, SIGXCPU, SIGXFSZ,
};
use nix::mount::{MsFlags, mount};
use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
use nix::sched::CloneFlags;
use nix::sys::mman::{MapFlags, ProtFlags, mmap_anonymous};
pub(crate) use nix::sys::resource::Resource;
use nix::sys::resource::{RLIM_INFINITY, UsageWho, getrlimit, getrusage, setrlimit};
use nix::sys::signal::{SaFlags, SigAction, SigHandler, SigSet, Signal, sigaction, signal};
use nix::sys::socket::sockopt::PeerCredentials;
use nix::sys::socket::{AddressFamily, SockFlag, SockType, UnixAddr, connect, getsockopt, socket};
use nix::sys::stat::Mode;
use nix::sys::stat::{SFlag, fstat, stat};
pub(crate) use nix::sys::termios::Termios;
use nix::sys::termios::{SetArg, tcgetattr, tcsetattr};
use nix::sys::uio::pread;
use nix::sys::wait::{WaitPidFlag, WaitStatus, waitpid};
use nix::unistd::{
    AccessFlags, ForkResult, Group as UserGroup, Pid, User, Whence, access, execve, fork,
    getgrouplist, getpgid, getpgrp, getsid, isatty, lseek, pipe2, read, setpgid, setsid, tcgetpgrp,
    tcsetpgrp, write,
};

use psh_syntax::{STACK_RAN_OUT, stack_address};

use crate::builtin::limits::of_session;
use crate::session;

/// The allocator of the system, which ends the shell when it has no memory. The standard library would
/// abort, with a text of its own and a core file, and has no stable hook for that.
struct Memory;

#[global_allocator]
static MEMORY: Memory = Memory;

/// True while the caller of an allocation handles a failure.
static MAY_FAIL: AtomicBool = AtomicBool::new(false);

#[expect(unsafe_code, unsafe_op_in_unsafe_fn, reason = "each call goes on as it came")]
// SAFETY: `System` gets each call as it came, and its result goes back.
unsafe impl GlobalAlloc for Memory {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        given(System.alloc(layout))
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        given(System.alloc_zeroed(layout))
    }

    unsafe fn realloc(&self, old: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        given(System.realloc(old, layout, size))
    }

    unsafe fn dealloc(&self, old: *mut u8, layout: Layout) {
        System.dealloc(old, layout);
    }
}

fn given(memory: *mut u8) -> *mut u8 {
    if memory.is_null() && !MAY_FAIL.load(Ordering::Relaxed) {
        out_of_memory();
    }
    memory
}

/// Runs `body`, which handles an allocation that fails.
pub(crate) fn may_fail<T>(body: impl FnOnce() -> T) -> T {
    let outer = MAY_FAIL.swap(true, Ordering::Relaxed);
    let result = body();
    MAY_FAIL.store(outer, Ordering::Relaxed);
    result
}

/// Reads the file `path`. One that is too large for the memory is an error, not the end of the shell.
pub(crate) fn read_file(path: impl AsRef<Path>) -> io::Result<Vec<u8>> {
    may_fail(|| std::fs::read(path))
}

/// Ends the process with status 2. Nothing here allocates, and no `EXIT` trap runs: it could.
#[cold]
fn out_of_memory() -> ! {
    psh_editor::restore_terminal();
    let (start, end) = if crate::shell::JSON_ERRORS.load(Ordering::Relaxed) {
        (
            "{\"col\":0,\"command\":\"\",\"kind\":\"limit\",\"line\":0,\"message\":\"",
            "\",\"status\":2,\"type\":\"error\"}\n",
        )
    } else {
        ("psh: ", "\n")
    };
    let hint = hint(Resource::RLIMIT_DATA);
    let parts = [start, "out of memory", hint, end].map(|part| IoSlice::new(part.as_bytes()));
    drop(io::stderr().write_vectored(&parts));
    #[expect(unsafe_code, reason = "std has no exit that runs no other code")]
    // SAFETY: _exit() only ends the process.
    unsafe {
        nix::libc::_exit(2)
    }
}

#[derive(Debug)]
#[must_use = "a child must be waited for"]
pub(crate) struct Child(Pid);

impl Child {
    /// The process ID of the child.
    pub(crate) const fn id(&self) -> i32 {
        self.0.as_raw()
    }
}

/// The process ID of the shell.
pub(crate) fn pid() -> i32 {
    nix::unistd::getpid().as_raw()
}

/// The process ID of the parent of the shell.
pub(crate) fn ppid() -> i32 {
    nix::unistd::getppid().as_raw()
}

/// Makes the environment of the process again from the variables that `kept` names. An entry with no
/// name or no `=` goes too, and so does the text that `/proc/PID/environ` shows. No other entry is
/// copied, so that none stays in the memory of the shell.
pub(crate) fn keep_env(kept: impl Fn(&OsStr) -> bool) {
    #[expect(unsafe_code, reason = "libc names it for glibc only")]
    unsafe extern "C" {
        static mut environ: *const *mut c_char;
    }
    let mut pairs = Vec::new();
    #[expect(unsafe_code, reason = "a change of the environment is unsafe with a second thread")]
    // SAFETY: the shell calls this at startup, when the process has a single thread. `environ` is
    // null or a list of C strings with a null at its end, and the process can write each of them.
    unsafe {
        let mut next = environ;
        while !next.is_null() && !(*next).is_null() {
            let entry = CStr::from_ptr(*next).to_bytes();
            let size = entry.len();
            let mut parts = entry.splitn(2, |&b| b == b'=').map(OsStr::from_bytes);
            if let (Some(name), Some(value)) = (parts.next(), parts.next())
                && !name.is_empty()
                && kept(name)
            {
                pairs.push((name.to_owned(), value.to_owned()));
            }
            (*next).write_bytes(0, size);
            next = next.add(1);
        }
        nix::libc::clearenv();
        for (name, value) in pairs {
            std::env::set_var(name, value);
        }
    }
}

/// True when the process has the variable `name`. `std` copies the value, and the copy stays in the
/// memory of the shell.
pub(crate) fn has_env(name: &CStr) -> bool {
    #[expect(unsafe_code, reason = "std has no look at a variable without a copy")]
    // SAFETY: `name` is a C string, and no other thread changes the environment.
    let value = unsafe { nix::libc::getenv(name.as_ptr()) };
    !value.is_null()
}

/// Closes the descriptors from `first` to `last`, or changes them as `flags` says.
fn close_range(first: RawFd, last: RawFd, flags: nix::libc::c_uint) -> io::Result<()> {
    #[expect(unsafe_code, reason = "nix has no close_range(), and libc has none for musl")]
    // SAFETY: the call takes numbers only. `close_inherited` says why no owner loses its descriptor.
    let done = unsafe { nix::libc::syscall(nix::libc::SYS_close_range, first, last, flags) };
    Ok(Errno::result(done).map(drop)?)
}

/// Closes each descriptor but the standard streams, before the shell opens one. Only the standard
/// library can own one then: `/dev/urandom`, where `getrandom` is refused. It read its keys from it
/// already, and reads it again only for a new thread.
pub(crate) fn close_inherited() -> io::Result<()> {
    close_range(3, RawFd::MAX, 0)
}

/// Marks each descriptor above 2 that is not in `kept` close-on-exec.
pub(crate) fn close_on_exec(mut kept: Vec<RawFd>) -> io::Result<()> {
    const CLOSE_RANGE_CLOEXEC: nix::libc::c_uint = 4;
    kept.sort_unstable();
    let mut first = 3;
    for fd in kept {
        if first < fd {
            close_range(first, fd - 1, CLOSE_RANGE_CLOEXEC)?;
        }
        first = first.max(fd + 1);
    }
    close_range(first, RawFd::MAX, CLOSE_RANGE_CLOEXEC)
}

/// The real and the effective user ID of the shell.
pub(crate) fn user_ids() -> [u32; 2] {
    [nix::unistd::getuid().as_raw(), nix::unistd::geteuid().as_raw()]
}

/// Moves the process into a new user namespace, where its effective user and group keep their
/// numbers, and there into a new network namespace (`net`) and a new mount namespace with an
/// empty `/tmp` (`tmp`). The process must have one thread.
pub(crate) fn unshare(net: bool, tmp: bool) -> io::Result<()> {
    let (user, group) = (nix::unistd::geteuid(), nix::unistd::getegid());
    let mut spaces = CloneFlags::CLONE_NEWUSER;
    spaces.set(CloneFlags::CLONE_NEWNET, net);
    spaces.set(CloneFlags::CLONE_NEWNS, tmp);
    nix::sched::unshare(spaces)?;
    // The kernel takes a group map from a process with no privilege only after `deny`.
    std::fs::write("/proc/self/setgroups", "deny")?;
    std::fs::write("/proc/self/uid_map", format!("{user} {user} 1"))?;
    std::fs::write("/proc/self/gid_map", format!("{group} {group} 1"))?;
    if tmp {
        // A mount on a shared `/tmp` can show outside the namespace.
        let private = MsFlags::MS_REC.union(MsFlags::MS_PRIVATE);
        mount(None::<&str>, "/", None::<&str>, private, None::<&str>)?;
        let (kind, flags) = (Some("tmpfs"), MsFlags::MS_NOSUID.union(MsFlags::MS_NODEV));
        // The limits keep the files from taking all memory.
        let limits = Some("mode=1777,size=256m,nr_inodes=64k");
        mount(kind, "/tmp", kind, flags, limits)?;
    }
    Ok(())
}

/// The path of the current folder, from `getcwd`.
pub(crate) fn cwd() -> Option<Vec<u8>> {
    nix::unistd::getcwd().ok().map(|path| path.into_os_string().into_vec())
}

/// True when `path` is an absolute path with no `.` or `..` part that names the current folder.
pub(crate) fn is_cwd(path: &[u8]) -> bool {
    let logical = path.starts_with(b"/")
        && !path.split(|&b| b == b'/').any(|part| part == b"." || part == b"..");
    logical
        && match (stat(Path::new(OsStr::from_bytes(path))), stat(".")) {
            (Ok(given), Ok(current)) => {
                given.st_dev == current.st_dev && given.st_ino == current.st_ino
            }
            _ => false,
        }
}

/// True when SIGPIPE was ignored when the process started. The Rust runtime ignores SIGPIPE
/// before `main`, so a function in `.init_array`, which runs before it, reads it.
static PIPE_IGNORED: AtomicBool = AtomicBool::new(false);

#[used]
#[expect(unsafe_code, reason = "a function that runs before the Rust runtime starts")]
#[unsafe(link_section = ".init_array")]
static READ_PIPE_DISPOSITION: extern "C" fn() = read_pipe_disposition;

extern "C" fn read_pipe_disposition() {
    PIPE_IGNORED.store(is_ignored(libc_signal(Signal::SIGPIPE)), Ordering::Relaxed);
}

/// The stack that shell code leaves for the rest: a message, the action of a trap, the parser, libc.
const STACK_RESERVE: usize = if cfg!(debug_assertions) { 1_048_576 } else { 262_144 };

thread_local! {
    /// The lowest address where shell code goes one level deeper. The first look finds it.
    static STACK_LIMIT: Cell<usize> = const { Cell::new(usize::MAX) };

    /// The most that the stack of the main thread can grow; 0 on another thread.
    static MAIN_STACK: Cell<usize> = const { Cell::new(0) };
}

/// True when the stack has no room for one more level of shell code. The command that runs then ends with
/// [`crate::shell::Flow::TooDeep`], whatever the caller makes of it.
#[inline]
pub(crate) fn stack_is_low() -> bool {
    // The limit can be higher now (`ulimit -s`).
    let low = || (..STACK_LIMIT.get()).contains(&stack_address());
    low() && {
        find_stack_limit();
        STACK_RAN_OUT.set(low());
        STACK_RAN_OUT.get()
    }
}

/// Sets the limits for the stack that this thread has now.
fn find_stack_limit() {
    let (end, size) = match MAIN_STACK.get() {
        0 => thread_stack(),
        most => {
            let size = soft_stack_limit().min(most);
            #[expect(unsafe_code, reason = "nix has no getauxval()")]
            // SAFETY: getauxval() only reads the values that the kernel gave at the start.
            let top = unsafe { nix::libc::getauxval(nix::libc::AT_EXECFN) };
            // The path of the program is the first thing on the stack, above the environment.
            (usize::try_from(top).unwrap_or(0).saturating_sub(size), size)
        }
    };
    // A small stack gives half: JSON of 128 levels needs 90 KiB.
    let reserve = STACK_RESERVE.min(size / 2);
    STACK_LIMIT.set(end + reserve);
    psh_syntax::set_stack_limit(end + reserve / 2);
}

fn soft_stack_limit() -> usize {
    let soft = limits(Resource::RLIMIT_STACK).ok().and_then(|(soft, _)| soft);
    soft.and_then(|soft| usize::try_from(soft).ok()).unwrap_or(usize::MAX)
}

/// The lowest address and the size of the stack of another thread. Zeros, no limit, when not known.
fn thread_stack() -> (usize, usize) {
    let mut attr = std::mem::MaybeUninit::uninit();
    let (mut end, mut size) = (std::ptr::null_mut(), 0);
    #[expect(unsafe_code, reason = "nix has no pthread_getattr_np()")]
    // SAFETY: `attr` is read only after pthread_getattr_np() has filled it, and is destroyed once. The
    // other pointers are to locals.
    unsafe {
        if nix::libc::pthread_getattr_np(nix::libc::pthread_self(), attr.as_mut_ptr()) == 0 {
            nix::libc::pthread_attr_getstack(attr.as_ptr(), &raw mut end, &raw mut size);
            nix::libc::pthread_attr_destroy(attr.as_mut_ptr());
        }
    }
    (end.addr(), size)
}

/// Prepares the main thread: finds its stack and sets the signal dispositions that the shell needs.
pub(crate) fn init() {
    // The kernel keeps room below the stack for the limit of the start, and at least 128 MiB, so a
    // script can raise a smaller limit to that. With no limit, 1 GiB still ends before the memory.
    MAIN_STACK.set(soft_stack_limit().clamp(120 << 20, 1 << 30));
    find_stack_limit();
    // A shell and the commands it starts get the SIGPIPE disposition that the shell got, so that
    // a writer to a closed pipe stops, unless the parent ignored SIGPIPE (XCU 2.11).
    let pipe =
        if PIPE_IGNORED.load(Ordering::Relaxed) { SigHandler::SigIgn } else { SigHandler::SigDfl };
    set_signal(Signal::SIGPIPE, pipe);
    // With SIGCHLD ignored, the kernel reaps children at once and waitpid() can not give their
    // status.
    set_signal(Signal::SIGCHLD, SigHandler::SigDfl);
    // The Rust runtime catches these to report a stack overflow, so `kill -s SEGV $$` would not
    // end the shell.
    set_signal(Signal::SIGSEGV, SigHandler::SigDfl);
    set_signal(Signal::SIGBUS, SigHandler::SigDfl);
    // A built-in that writes past `ulimit -f` gets an error. Read first: this changes what it reads.
    PROGRAMS_IGNORE_XFSZ.store(ignored_at_start(SIGXFSZ), Ordering::Relaxed);
    set_signal(Signal::SIGXFSZ, SigHandler::SigIgn);
}

/// True when the programs of the shell ignore SIGXFSZ, as the shell itself always does without a trap.
static PROGRAMS_IGNORE_XFSZ: AtomicBool = AtomicBool::new(false);

/// Makes the process ignore SIGINT and SIGQUIT, as an asynchronous list does when job control is
/// off (XCU 2.11).
pub(crate) fn ignore_interrupts() {
    for (number, sig) in [(SIGINT, Signal::SIGINT), (SIGQUIT, Signal::SIGQUIT)] {
        // Reads what the parent left before the shell changes it: only that stays fixed, so a
        // `trap` of the list can still reset the signal.
        note_start(number);
        set_signal(sig, SigHandler::SigIgn);
    }
}

fn set_signal(sig: Signal, handler: SigHandler) {
    #[expect(unsafe_code, reason = "signal() is unsafe because a handler can be any function")]
    // SAFETY: the handler is SIG_DFL or SIG_IGN, never a function, so no code runs in a signal
    // context.
    // The only error is EINVAL for a signal that can not be caught; these signals can.
    let _ = unsafe { signal(sig, handler) };
}

/// The number of the highest signal, plus one.
const SIGNALS: usize = 65;

/// One flag for each signal number: the signal arrived and its trap has not run yet.
static PENDING: [AtomicBool; SIGNALS] = [const { AtomicBool::new(false) }; SIGNALS];

/// True when a flag of `PENDING` may be set, so that the check between commands is one load.
static ANY_PENDING: AtomicBool = AtomicBool::new(false);

extern "C" fn on_signal(sig: c_int) {
    if let Some(flag) = usize::try_from(sig).ok().and_then(|sig| PENDING.get(sig)) {
        flag.store(true, Ordering::SeqCst);
        ANY_PENDING.store(true, Ordering::SeqCst);
    }
    // Ends the editor's wait for a key.
    psh_editor::wake();
}

/// The time that a hook of `psh.hook` or a function of `psh.async` has, and that a command of the
/// prompt waits for the command of `psh.async`.
pub(crate) const HOOK_LIMIT: Duration = Duration::from_secs(1);

/// The limit of a hook: `HOOK_LIMIT`, or with the feature `test-hooks` the milliseconds in
/// `PSH_TEST_HOOK_LIMIT_MS`, so that rows on a loaded machine do not stop a slow fake program.
pub(crate) fn hook_limit() -> Duration {
    let millis = || std::env::var("PSH_TEST_HOOK_LIMIT_MS").ok()?.parse().ok();
    match cfg!(feature = "test-hooks").then(millis).flatten() {
        Some(millis) => Duration::from_millis(millis),
        None => HOOK_LIMIT,
    }
}

/// How long after the signal that asks a process group to end it gets `SIGKILL`: in a hook, and for
/// the command of an async segment or of `psh.async`.
pub(crate) const GRACE: Duration = Duration::from_millis(500);

thread_local! {
    /// The end of the time of the hook that runs. A child of a fork has none: the signals to its
    /// group end it.
    static DEADLINE: Cell<Option<Instant>> = const { Cell::new(None) };
}

pub(crate) fn deadline() -> Option<Instant> {
    DEADLINE.get()
}

pub(crate) fn set_deadline(end: Option<Instant>) {
    DEADLINE.set(end);
}

/// True when a hook runs and its time is over.
pub(crate) fn time_over() -> bool {
    deadline().is_some_and(|end| end <= Instant::now())
}

/// Takes back a pending SIGINT: the one that the stop of a hook made.
pub(crate) fn clear_interrupt() {
    if let Some(flag) = usize::try_from(SIGINT).ok().and_then(|sig| PENDING.get(sig)) {
        flag.store(false, Ordering::SeqCst);
    }
}

/// Sends the group of a child of a hook the signals that are due: `SIGINT` and `SIGCONT` at the end
/// of the time, or after a Ctrl-C, which does not reach a group that has not the terminal, and
/// `SIGKILL` `GRACE` after the end. Gives when to look again.
fn stop(group: i32, end: Instant) -> Instant {
    let (now, last) = (Instant::now(), end + GRACE);
    if now >= last {
        drop(kill_group(group, SIGKILL));
        // Later than now, so that the wait does not become a loop.
        return now.checked_add(GRACE).unwrap_or(last);
    }
    let over = now >= end;
    if over || is_pending(SIGINT) {
        // A process that stopped gets the signal only after `SIGCONT`.
        for number in [SIGINT, SIGCONT] {
            drop(kill_group(group, number));
        }
    }
    if over { last } else { end }
}

/// When a wait must look again: for the hook that runs, which stops `group`, or at `until`.
fn due(group: Option<i32>, until: Option<Instant>) -> Option<Instant> {
    let hook = deadline().map(|end| group.map_or(end, |group| stop(group, end)));
    hook.into_iter().chain(until).min()
}

/// Sleeps until `end`, or until a signal comes or `input` has bytes. True for the bytes.
fn doze(end: Option<Instant>, input: Option<BorrowedFd<'_>>) -> bool {
    let wake = psh_editor::wake_fd();
    // With no pipe, a signal that comes just before the sleep does not end it: the sleep is short.
    let most = if wake.is_some() { HOOK_LIMIT } else { Duration::from_millis(2) };
    let left = end.map_or(most, |end| end.saturating_duration_since(Instant::now()).min(most));
    let mut fds: Vec<_> =
        input.into_iter().chain(wake).map(|fd| PollFd::new(fd, PollFlags::POLLIN)).collect();
    // Rounded up, so that the last part of a millisecond is not a busy loop.
    let millis = left.as_micros().div_ceil(1000);
    let _ = poll(&mut fds, PollTimeout::try_from(millis).unwrap_or(PollTimeout::MAX));
    let first = fds.first().and_then(PollFd::revents);
    input.is_some() && first.is_some_and(|ready| !ready.is_empty())
}

extern "C" fn on_child(_: c_int) {
    psh_editor::poke();
}

/// Runs `body` with a `SIGCHLD` that ends a sleep. A handler of the shell stays: it ends one too,
/// and marks the signal for its trap.
fn waking_on_child<T>(body: impl FnOnce() -> T) -> T {
    let before = set_action(Signal::SIGCHLD, SigHandler::Handler(on_child));
    if let Some(before) = before.filter(|old| matches!(old.handler(), SigHandler::Handler(_))) {
        put_back(Signal::SIGCHLD, &before);
    }
    let result = body();
    if let Some(before) = before {
        put_back(Signal::SIGCHLD, &before);
    }
    result
}

/// Sets the action of `sig`, which ends a `waitpid` with EINTR (no `SA_RESTART`). Gives the old one, or `None`
/// for a signal that keeps its action (SIGKILL, SIGSTOP).
fn set_action(sig: Signal, handler: SigHandler) -> Option<SigAction> {
    let action = SigAction::new(handler, SaFlags::empty(), SigSet::empty());
    #[expect(unsafe_code, reason = "sigaction() is unsafe because a handler can be any function")]
    // SAFETY: each handler of this module only stores to atomics or writes to a pipe, which is
    // async-signal-safe.
    unsafe { sigaction(sig, &action) }.ok()
}

/// Puts back an action that `sigaction` gave.
fn put_back(sig: Signal, old: &SigAction) {
    #[expect(unsafe_code, reason = "sigaction() is unsafe because a handler can be any function")]
    // SAFETY: the old action was in place before; it is put back as it was.
    let _ = unsafe { sigaction(sig, old) };
}

/// Ends what is left of the `group` of a program that was waited for, when the time of the hook is
/// over: its leader can end on `SIGINT` while another process ignores it. That one has until `GRACE`
/// after the end.
pub(crate) fn end_group(group: i32) {
    let Some(end) = deadline().filter(|&end| end <= Instant::now()) else { return };
    while kill_group(group, 0).is_ok() {
        // A zombie keeps the group, so there is no wait for an empty one after this.
        if Instant::now() >= end + GRACE {
            drop(kill_group(group, SIGKILL));
            return;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// Looks for a change of the child `pid`, and blocks as `waitpid` does. In a hook, or with a time
/// `until`, it does not block: with no change it stops the `group` of a hook when that is due, sleeps
/// until a signal comes or a time is due, and gives `Running`.
pub(crate) fn await_pid(
    pid: i32,
    stops: bool,
    group: Option<i32>,
    until: Option<Instant>,
) -> Waited {
    if deadline().is_none() && until.is_none() {
        return wait_pid(pid, true, stops);
    }
    waking_on_child(|| {
        // Emptied before the look: a signal that comes after it ends the sleep.
        psh_editor::drain();
        let waited = wait_pid(pid, false, stops);
        crate::shell::pause("wait");
        if waited == Waited::Running {
            doze(due(group, until), None);
        } else if pending_signal().is_some() {
            // The editor can wait for a byte that was emptied.
            psh_editor::wake();
        }
        waited
    })
}

/// As `await_pid`, for the input `fd`: true when a read does not block. `None` when the input of a
/// stopped group does not end: a process outside of the group holds it.
pub(crate) fn await_input(
    fd: BorrowedFd<'_>,
    group: Option<i32>,
    until: Option<Instant>,
) -> Option<bool> {
    let end = deadline();
    if end.is_none() && until.is_none() {
        return Some(true);
    }
    if group.is_some() && end.is_some_and(|end| end + GRACE * 2 <= Instant::now()) {
        return None;
    }
    psh_editor::drain();
    Some(doze(due(group, until), Some(fd)))
}

/// What the shell does when a signal arrives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Disposition {
    Default,
    Ignore,

    /// The handler marks the signal as pending; the shell runs its trap later. No `SA_RESTART`,
    /// so that a `waitpid` stops with EINTR.
    Catch,
}

/// One flag for each signal number: the shell has read the disposition that the signal had when
/// the shell started.
static SEEN: [AtomicBool; SIGNALS] = [const { AtomicBool::new(false) }; SIGNALS];

/// One flag for each signal number: the signal was ignored when the shell started, so it stays
/// ignored (XCU 2.11).
static FIXED: [AtomicBool; SIGNALS] = [const { AtomicBool::new(false) }; SIGNALS];

/// True in an interactive shell: it can trap and reset a signal that was ignored when it started;
/// only a non-interactive shell keeps it ignored (the rule of yash).
static INTERACTIVE_SHELL: AtomicBool = AtomicBool::new(false);

pub(crate) fn set_interactive_shell(on: bool) {
    INTERACTIVE_SHELL.store(on, Ordering::Relaxed);
}

/// True in an interactive shell and in its subshells.
pub(crate) fn is_interactive_shell() -> bool {
    INTERACTIVE_SHELL.load(Ordering::Relaxed)
}

/// Reads the disposition that the signal `number` had when the shell started, once. True when it
/// was ignored.
fn ignored_at_start(number: i32) -> bool {
    let index = usize::try_from(number).unwrap_or(0);
    let (Some(seen), Some(fixed)) = (SEEN.get(index), FIXED.get(index)) else {
        return false;
    };
    if !seen.swap(true, Ordering::Relaxed) && is_ignored(number) {
        fixed.store(true, Ordering::Relaxed);
    }
    fixed.load(Ordering::Relaxed)
}

/// True when the signal `number` was ignored at the start and stays ignored: only a shell that is
/// not interactive keeps it.
fn note_start(number: i32) -> bool {
    ignored_at_start(number) && !INTERACTIVE_SHELL.load(Ordering::Relaxed)
}

/// The interactive shell reset the signal `number` with `trap`: a child gets the default action
/// for it, not the disposition of the start.
pub(crate) fn forget_start(number: i32) {
    // Read the start state first: a later read would see this reset.
    if ignored_at_start(number)
        && INTERACTIVE_SHELL.load(Ordering::Relaxed)
        && let Some(fixed) = usize::try_from(number).ok().and_then(|index| FIXED.get(index))
    {
        fixed.store(false, Ordering::Relaxed);
    }
}

/// Gives the signal `number` the disposition that the shell got at its start, as a child of an
/// interactive shell has it (XCU 2.11).
pub(crate) fn set_start_disposition(number: i32) {
    let disposition =
        if ignored_at_start(number) { Disposition::Ignore } else { Disposition::Default };
    set_disposition(number, disposition);
}

/// Sets what the process does when the signal `number` arrives. Nothing happens for a number that
/// is not a signal, a signal that can not be caught, or a signal that was ignored when the shell
/// started. The first call for a signal reads that disposition, so the shell must not change a
/// signal in another way before, except through [`ignore_interrupts`].
pub(crate) fn set_disposition(number: i32, disposition: Disposition) {
    let Ok(sig) = Signal::try_from(number) else {
        return;
    };
    if note_start(number) {
        return;
    }
    if sig == Signal::SIGXFSZ {
        PROGRAMS_IGNORE_XFSZ.store(disposition == Disposition::Ignore, Ordering::Relaxed);
    }
    let handler = match disposition {
        Disposition::Default if sig != Signal::SIGXFSZ => SigHandler::SigDfl,
        Disposition::Default | Disposition::Ignore => SigHandler::SigIgn,
        Disposition::Catch => SigHandler::Handler(on_signal),
    };
    let _old = set_action(sig, handler);
}

/// Runs `body` with the signals `numbers` ignored, then puts back the actions that they had.
pub(crate) fn ignoring<T>(numbers: &[i32], body: impl FnOnce() -> T) -> T {
    let signals = numbers.iter().filter_map(|&number| Signal::try_from(number).ok());
    let changed: Vec<(Signal, SigAction)> =
        signals.filter_map(|sig| Some((sig, set_action(sig, SigHandler::SigIgn)?))).collect();
    let result = body();
    for (sig, old) in changed {
        put_back(sig, &old);
    }
    result
}

/// True when the process ignores the signal `number`. Reads the disposition by setting `SIG_IGN`
/// and putting back the old one: a signal that arrives in between is lost, not fatal.
pub(crate) fn is_ignored(number: i32) -> bool {
    let Ok(sig) = Signal::try_from(number) else {
        return false;
    };
    let Some(old) = set_action(sig, SigHandler::SigIgn) else {
        return false;
    };
    put_back(sig, &old);
    matches!(old.handler(), SigHandler::SigIgn)
}

/// Takes the lowest signal number that arrived since the last call, or `None`.
pub(crate) fn take_signal() -> Option<i32> {
    if !ANY_PENDING.swap(false, Ordering::SeqCst) {
        return None;
    }
    let found = PENDING.iter().position(|flag| flag.swap(false, Ordering::SeqCst));
    if found.is_some() {
        // Others may still be pending; the next call looks again.
        ANY_PENDING.store(true, Ordering::SeqCst);
    }
    found.and_then(|number| i32::try_from(number).ok())
}

/// The lowest signal number that is pending, left pending, or `None`.
pub(crate) fn pending_signal() -> Option<i32> {
    let found = PENDING.iter().position(|flag| flag.load(Ordering::SeqCst))?;
    i32::try_from(found).ok()
}

/// True when the signal `number` is pending.
pub(crate) fn is_pending(number: i32) -> bool {
    let flag = usize::try_from(number).ok().and_then(|index| PENDING.get(index));
    flag.is_some_and(|flag| flag.load(Ordering::SeqCst))
}

const fn libc_signal(sig: Signal) -> i32 {
    #[expect(clippy::as_conversions, reason = "Signal is a repr(i32) enum of the signal numbers")]
    let number = sig as i32;
    number
}

/// The signals by number, with their names without `SIG`, in number order.
pub(crate) fn signals() -> impl Iterator<Item = (i32, &'static str)> {
    Signal::iterator().map(|sig| {
        let name = sig.as_str();
        (libc_signal(sig), name.strip_prefix("SIG").unwrap_or(name))
    })
}

/// The number of the signal `name`: a number, or a name without `SIG` in any case, as dash reads
/// it. `EXIT` is 0.
pub(crate) fn signal_number(name: &[u8]) -> Option<i32> {
    if !name.is_empty() && name.iter().all(u8::is_ascii_digit) {
        let number = std::str::from_utf8(name).ok()?.parse().ok()?;
        return (number == 0 || Signal::try_from(number).is_ok()).then_some(number);
    }
    if name.eq_ignore_ascii_case(b"EXIT") {
        return Some(0);
    }
    signals().find(|(_, known)| known.as_bytes().eq_ignore_ascii_case(name)).map(|(n, _)| n)
}

/// The name of the signal `number` without `SIG`; `EXIT` for 0.
pub(crate) fn signal_name(number: i32) -> Option<&'static str> {
    if number == 0 {
        return Some("EXIT");
    }
    signals().find(|&(n, _)| n == number).map(|(_, name)| name)
}

/// The process group of a new child of a job with job control (XCU 2.11).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Group {
    /// The group to join; 0 makes a new group that the child leads.
    pub(crate) id: i32,

    /// The terminal that the group gets, for a job in the foreground.
    pub(crate) tty: Option<RawFd>,
}

thread_local! {
    /// The children that a failed fork reaped and that no wait has asked for.
    static REAPED: RefCell<Vec<(i32, Change)>> = const { RefCell::new(Vec::new()) };
}

/// Forks. With no room for a process it tries again for about 1 s, so that a short peak does not end a
/// script. Ctrl-C and the end of the time of a hook end that. A child that `joins` a group reaps no other:
/// the group of a leader that ended is there until its reaping.
fn fork_or_wait(joins: bool) -> io::Result<ForkResult> {
    let mut wait = 1;
    loop {
        if is_over_limit() {
            return Err(session_limit(false, false));
        }
        let forked = try_fork();
        let stops = is_pending(SIGINT) || time_over();
        match forked {
            Err(Errno::EAGAIN | Errno::ENOMEM) if wait <= 512 && !stops => {}
            Err(Errno::EAGAIN) if !stops => return look_for_limit(),
            // The only way for a fork that worked: one more round would be a fork bomb.
            _ => return forked.map_err(io::Error::from),
        }
        // A child that ended counts as a process until it is reaped.
        while !joins && let (Some(pid), Waited::Changed(change)) = reap(-1, WaitPidFlag::WNOHANG) {
            REAPED.with_borrow_mut(|reaped| reaped.push((pid, change)));
        }
        // A caught signal costs no try. In short steps, so that one just before a `poll` is seen.
        let end = Instant::now() + Duration::from_millis(wait);
        while end.checked_duration_since(Instant::now()).is_some()
            && !is_pending(SIGINT)
            && !is_over_limit()
        {
            let _ = poll(&mut [], PollTimeout::from(1_u8));
        }
        wait *= 2;
    }
}

/// The state of the limit of processes. The shell shares it with all that it forks: one writes the message, and
/// none starts a process after that. Else the rest of a fork bomb fills each place that gets free.
static LIMIT_STATE: OnceLock<&'static AtomicU8> = OnceLock::new();

/// The states: the limit was not met, a shell looks whether it was, and the session is over.
const FREE: u8 = 0;
const LOOKING: u8 = 1;
const OVER: u8 = 2;

/// The shell that runs the `EXIT` trap of the session, which can start programs.
static EXEMPT: AtomicI32 = AtomicI32::new(0);

/// Makes the memory of [`LIMIT_STATE`]. Without it each shell ends alone.
pub(crate) fn share_limit() {
    let access = ProtFlags::PROT_READ.union(ProtFlags::PROT_WRITE);
    #[expect(unsafe_code, reason = "std has no memory that a fork shares")]
    // SAFETY: a new page of zeros, which is a valid `AtomicU8`, and nothing unmaps it.
    let page = unsafe {
        mmap_anonymous(None, NonZeroUsize::MIN, access, MapFlags::MAP_SHARED)
            .map(|page| page.cast::<AtomicU8>().as_ref())
    };
    let _first = page.map(|page| LIMIT_STATE.set(page));
}

/// Ends the session at its limit. False when a shell of the session did it before.
pub(crate) fn meet_limit() -> bool {
    LIMIT_STATE.get().is_some_and(|state| state.swap(OVER, Ordering::Relaxed) != OVER)
}

fn is_over() -> bool {
    LIMIT_STATE.get().is_some_and(|state| state.load(Ordering::Relaxed) == OVER)
}

fn is_over_limit() -> bool {
    is_over() && EXEMPT.load(Ordering::Relaxed) != pid()
}

/// Lets the shell itself, not one of its children, start programs after the end of the session.
pub(crate) fn exempt_from_limit() {
    EXEMPT.store(pid(), Ordering::Relaxed);
}

/// The next input at the prompt, and the hooks after one, start processes again.
pub(crate) fn reset_limit() {
    if let Some(state) = LIMIT_STATE.get() {
        state.store(FREE, Ordering::Relaxed);
    }
}

/// The error of a fork at the limit of the session: of the kind `WouldBlock` for a shell that is not the `first`,
/// which writes it. Its kind is `QuotaExceeded` when it `ends` all of the session, else `Other`. Only these errors
/// of a fork have no number.
pub(crate) fn session_limit(first: bool, ends: bool) -> io::Error {
    let kind = match (first, ends) {
        (false, _) => io::ErrorKind::WouldBlock,
        (true, true) => io::ErrorKind::QuotaExceeded,
        (true, false) => io::ErrorKind::Other,
    };
    let most = of_session(Resource::RLIMIT_NPROC).map_or("the permitted", |(most, _)| most);
    let all = if ends { ", so psh ends all that the session started" } else { "" };
    io::Error::new(kind, format!("limit: more than {most} new processes of this user{all}"))
}

/// Waits until no other shell looks, and takes its place. False when the session is over. A shell that was killed
/// while it looked holds the others for 1 s.
fn may_look(state: &AtomicU8) -> bool {
    for _ in 0..1000 {
        match state.compare_exchange(FREE, LOOKING, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => return true,
            Err(OVER) => return false,
            Err(_) => drop(poll(&mut [], PollTimeout::from(1_u8))),
        }
    }
    true
}

/// After the last try of a fork: finds whether the limit of the session was the cause. It was when a fork works only
/// with the soft limit raised to the hard one. Else another limit was, such as that of a cgroup. One process at a
/// time looks, so that a bomb gets no more room.
fn look_for_limit() -> io::Result<ForkResult> {
    let resource = Resource::RLIMIT_NPROC;
    let Some(state) = LIMIT_STATE.get().filter(|_| of_session(resource).is_some()) else {
        return Err(Errno::EAGAIN.into());
    };
    if !may_look(state) {
        return Err(session_limit(false, false));
    }
    crate::shell::pause("look");
    let raised = || {
        let (soft, hard) = limits(resource).ok()?;
        set_limits(resource, hard, hard).ok()?;
        let proof = try_fork();
        drop(set_limits(resource, soft, hard));
        match proof.ok()? {
            ForkResult::Child => exit(0),
            ForkResult::Parent { child } => wait(&Child(child)).ok(),
        }
    };
    // The room can be back, and then this is the child that the caller asked for.
    let mut forked = try_fork();
    if matches!(forked, Err(Errno::EAGAIN)) && raised().is_some() {
        // A place that got free just before the raised fork is no proof.
        // Counted before the others know: they end then.
        let ends = session::has_half();
        forked = try_fork();
        if matches!(forked, Err(Errno::EAGAIN)) {
            return Err(session_limit(meet_limit(), ends));
        }
    }
    // The child does it too, perhaps while a third shell looks. Then two look, and still only one writes the line.
    let _ = state.compare_exchange(LOOKING, FREE, Ordering::Relaxed, Ordering::Relaxed);
    forked.map_err(io::Error::from)
}

fn try_fork() -> nix::Result<ForkResult> {
    if fork_is_refused() {
        return Err(Errno::EAGAIN);
    }
    #[expect(unsafe_code, reason = "fork() is unsafe in a process with more than one thread")]
    // SAFETY: the shell has one thread (the IPC client has more, and never forks), so the child
    // gets a consistent copy of all memory and locks. The child allocates: it applies the
    // redirections, runs the interpreter and writes messages. That is sound only with one thread.
    unsafe {
        fork()
    }
}

/// With the feature `test-hooks`, the forks from the first to the last number in
/// `PSH_TEST_FORK_FAILS` fail. A child counts on from its parent.
fn fork_is_refused() -> bool {
    static FORKS: AtomicUsize = AtomicUsize::new(0);
    let named = || {
        let number = FORKS.fetch_add(1, Ordering::Relaxed) + 1;
        let ranges = std::env::var("PSH_TEST_FORK_FAILS").ok()?;
        ranges.split(',').find_map(|range| {
            let (first, last) = range.split_once('-')?;
            (first.parse().ok()?..=last.parse().ok()?).contains(&number).then_some(())
        })
    };
    cfg!(feature = "test-hooks") && named().is_some()
}

/// Starts a child process that runs `body` and exits with the status it returns. With a `group`,
/// the child joins it and the stop signals get their default action.
pub(crate) fn spawn(group: Option<Group>, body: impl FnOnce() -> u8) -> io::Result<Child> {
    // In a hook each child leads a group, so that the signals of the stop reach all that it starts.
    let group = group.or_else(|| deadline().map(|_| Group { id: 0, tty: None }));
    #[cfg(debug_assertions)]
    assert!(
        // No descriptor to look with (EMFILE) is no proof of a second thread.
        std::fs::read_dir("/proc/self/task").map_or(true, |tasks| tasks.count() == 1),
        "fork with more than one thread"
    );
    let parent = pid();
    match fork_or_wait(group.is_some_and(|group| group.id != 0))? {
        ForkResult::Parent { child } => {
            // The kernel gave this ID to a new process.
            REAPED.with_borrow_mut(|reaped| reaped.retain(|&(pid, _)| pid != child.as_raw()));
            // Both sides set the group, so that it exists before the child runs a program and
            // before the next child of the job joins it. The one that comes second fails.
            if let Some(group) = group {
                let _ = setpgid(child, Pid::from_raw(group.id));
            }
            Ok(Child(child))
        }
        ForkResult::Child => {
            session::add_ancestor(parent);
            set_deadline(None);
            psh_editor::forget_terminal();
            crate::shell::pause("fork");
            if let Some(group) = group {
                let _ = setpgid(Pid::from_raw(0), Pid::from_raw(group.id));
                if let Some(fd) = group.tty {
                    #[expect(unsafe_code, reason = "borrows a descriptor by number")]
                    // SAFETY: the shell keeps the terminal descriptor open while it has children.
                    let tty = unsafe { BorrowedFd::borrow_raw(fd) };
                    set_foreground(tty, getpgrp().as_raw());
                }
                job_signals(false);
            }
            exit(body())
        }
    }
}

/// Ignores the job control stop signals, or gives them the disposition that the shell got at its
/// start (XCU 2.11).
fn job_signals(ignore: bool) {
    for (number, sig) in
        [(SIGTSTP, Signal::SIGTSTP), (SIGTTIN, Signal::SIGTTIN), (SIGTTOU, Signal::SIGTTOU)]
    {
        // Read first: `ignore` changes the disposition that this reads.
        let kept = ignored_at_start(number);
        let handler = if ignore || kept { SigHandler::SigIgn } else { SigHandler::SigDfl };
        set_signal(sig, handler);
    }
}

/// Puts the shell in the foreground of `tty` in a group of its own (XCU 2.11). A shell in the
/// background that may `stop` does so until it is moved there. Gives the group that had the
/// terminal, or `None` when the shell can not have it.
pub(crate) fn take_terminal(tty: BorrowedFd<'_>, stop: bool) -> Option<i32> {
    let before = getpgrp();
    // SIGTTIN does not stop a shell that ignores it, or one in an orphaned group, so this ends.
    let tries = if stop { 10 } else { 0 };
    for _ in 0..tries {
        if tcgetpgrp(tty).ok()? == before {
            break;
        }
        let _ = nix::sys::signal::killpg(before, Signal::SIGTTIN);
    }
    if tcgetpgrp(tty).ok()? != before {
        return None;
    }
    job_signals(true);
    // EPERM for a session leader, which leads its group already.
    let _ = setpgid(Pid::from_raw(0), Pid::from_raw(0));
    set_foreground(tty, getpgrp().as_raw());
    Some(before.as_raw())
}

/// Undoes [`take_terminal`].
pub(crate) fn release_terminal(tty: BorrowedFd<'_>, group: i32) {
    // The group can be gone: then the shell stays in its own.
    let _ = setpgid(Pid::from_raw(0), Pid::from_raw(group));
    set_foreground(tty, group);
    job_signals(false);
}

/// SIGTTOU is blocked: a trap can give it its default action, which would stop a shell in the
/// background here.
pub(crate) fn set_foreground(tty: BorrowedFd<'_>, group: i32) {
    let mut stop = SigSet::empty();
    stop.add(Signal::SIGTTOU);
    let _ = stop.thread_block();
    // A group that is gone leaves the terminal where it is; nothing else can be done.
    let _ = tcsetpgrp(tty, Pid::from_raw(group));
    let _ = stop.thread_unblock();
}

pub(crate) fn tty_mode(tty: BorrowedFd<'_>) -> Option<Termios> {
    tcgetattr(tty).ok()
}

pub(crate) fn set_tty_mode(tty: BorrowedFd<'_>, mode: &Termios) {
    // A terminal that can not be set has nothing else to try.
    let _ = tcsetattr(tty, SetArg::TCSADRAIN, mode);
}

/// The `strsignal` text of the signal `number`, as `jobs` shows it.
pub(crate) fn signal_text(number: i32) -> String {
    #[expect(unsafe_code, reason = "nix has no strsignal")]
    // SAFETY: strsignal gives a string that stays valid until the next call; it is copied here.
    let text = unsafe {
        let text = nix::libc::strsignal(number);
        (!text.is_null()).then(|| CStr::from_ptr(text).to_string_lossy().into_owned())
    };
    text.unwrap_or_else(|| number.to_string())
}

/// Waits for `child` to end. Gives its exit status, or 128 plus the signal number that ended it.
pub(crate) fn wait(child: &Child) -> io::Result<u8> {
    wait_with(child, || None).map(Change::status)
}

/// As `wait`. `until` gives the time to look again, for the other work of the caller.
pub(crate) fn wait_with(
    child: &Child,
    mut until: impl FnMut() -> Option<Instant>,
) -> io::Result<Change> {
    loop {
        match await_pid(child.id(), false, Some(child.id()), until()) {
            Waited::Changed(change) => {
                end_group(child.id());
                return Ok(change);
            }
            Waited::Running | Waited::Interrupted => {}
            Waited::NotChild => return Err(Errno::ECHILD.into()),
        }
    }
}

/// A change of state of a child process: its exit status, or the signal that ended or stopped it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Change {
    Exited(u8),
    Killed(i32),
    Stopped(i32),
}

impl Change {
    pub(crate) fn status(self) -> u8 {
        match self {
            Self::Exited(status) => status,
            Self::Killed(number) | Self::Stopped(number) => {
                u8::try_from(number.saturating_add(128)).unwrap_or(u8::MAX)
            }
        }
    }
}

/// How the wait for one process ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Waited {
    /// The process ended or stopped.
    Changed(Change),

    /// With no wait: the process has not changed.
    Running,

    /// A signal with a handler arrived first; the caller runs its trap.
    Interrupted,

    /// The process is not a child of this shell.
    NotChild,
}

/// Waits for the child process `pid` to end, or to stop when `stops` is true: with job control
/// only, as without it `wait` waits through a stop (XCU `wait`). With `block` false, gives
/// `Running` at once when it has not changed. Unlike `wait`, it gives EINTR to the caller.
pub(crate) fn wait_pid(pid: i32, block: bool, stops: bool) -> Waited {
    let mut flags = WaitPidFlag::empty();
    if stops {
        flags = flags.union(WaitPidFlag::WUNTRACED);
    }
    if !block {
        flags = flags.union(WaitPidFlag::WNOHANG);
    }
    let reaped = REAPED.with_borrow_mut(|reaped| {
        reaped.iter().position(|&(known, _)| known == pid).map(|index| reaped.swap_remove(index))
    });
    reaped.map_or_else(|| reap(pid, flags).1, |(_, change)| Waited::Changed(change))
}

/// The child that `waitpid` gives, and its change.
fn reap(pid: i32, flags: WaitPidFlag) -> (Option<i32>, Waited) {
    let found = waitpid(Pid::from_raw(pid), Some(flags));
    let waited = match found {
        Ok(WaitStatus::Exited(_, code)) => {
            Waited::Changed(Change::Exited(u8::try_from(code).unwrap_or(1)))
        }
        Ok(WaitStatus::Signaled(_, sig, _)) => Waited::Changed(Change::Killed(libc_signal(sig))),
        // The end of the session stops each process before it ends it: that is no stop of a user.
        Ok(WaitStatus::Stopped(..)) if is_over() => Waited::Running,
        Ok(WaitStatus::Stopped(_, sig)) => Waited::Changed(Change::Stopped(libc_signal(sig))),
        Ok(_) => Waited::Running,
        Err(Errno::EINTR) => Waited::Interrupted,
        Err(_) => Waited::NotChild,
    };
    (found.ok().and_then(|status| status.pid()).map(Pid::as_raw), waited)
}

/// The standard output of a program under `--max-output`: the shell copies it from a pipe to its
/// own standard output, up to the cap.
pub(crate) struct Capped {
    /// The read end; `None` after the end of the output, the cut or a failed write.
    pipe: Option<OwnedFd>,

    cap: u64,
    left: u64,

    /// The output that passed does not end with a newline.
    mid_line: bool,

    /// The output was longer than the cap.
    pub(crate) cut: bool,

    /// Why the output could not be written, unless its reader is gone.
    pub(crate) failed: Option<io::Error>,
}

impl Capped {
    pub(crate) const fn new(pipe: OwnedFd, cap: u64) -> Self {
        Self { pipe: Some(pipe), cap, left: cap, mid_line: false, cut: false, failed: None }
    }

    /// The descriptor of the read end.
    pub(crate) fn fd(&self) -> Option<RawFd> {
        self.pipe.as_ref().map(AsRawFd::as_raw_fd)
    }

    /// The text of the marker and of the error of a cut.
    pub(crate) fn message(&self) -> String {
        format!("output cut at {} bytes", self.cap)
    }

    /// Copies the output that the pipe holds after the program ended, until `deadline`. True when
    /// some is left then: the caller drops it. A process that still has the other end gets
    /// `SIGPIPE` on its next write after this value is dropped.
    // shortcut: with no deadline, a fast writer that outlives the program holds the shell until
    // the cap.
    pub(crate) fn drain(&mut self, deadline: Option<Instant>) -> bool {
        let holds = |pipe: &OwnedFd| {
            let mut found = [PollFd::new(pipe.as_fd(), PollFlags::POLLIN)];
            let _ = poll(&mut found, PollTimeout::ZERO);
            // Not for the end of the output alone, which sets `POLLHUP`.
            found.iter().any(|fd| fd.revents().is_some_and(|got| got.contains(PollFlags::POLLIN)))
        };
        while self.pipe.as_ref().is_some_and(holds) {
            if deadline.is_some_and(|end| end <= Instant::now()) {
                return true;
            }
            self.copy(PollTimeout::from(10_u8), PollTimeout::ZERO);
        }
        false
    }

    /// Copies one piece: waits at most `room` for standard output, so that a reader that stalls
    /// does not stop a timeout, then at most `data` for the program.
    fn copy(&mut self, room: PollTimeout, data: PollTimeout) {
        let ready = |fd: BorrowedFd<'_>, events, wait| {
            poll(&mut [PollFd::new(fd, events)], wait).is_ok_and(|found| found > 0)
        };
        let Some(pipe) = &self.pipe else {
            let _ = poll(&mut [], data);
            return;
        };
        if !ready(io::stdout().as_fd(), PollFlags::POLLOUT, room)
            || !ready(pipe.as_fd(), PollFlags::POLLIN, data)
        {
            return;
        }
        // With the marker, one write of at most `PIPE_BUF` bytes: it does not block.
        let mut piece = vec![0; 4000];
        let read = read_fd(pipe, &mut piece).unwrap_or(0);
        piece.truncate(read.min(usize::try_from(self.left).unwrap_or(usize::MAX)));
        self.left -= u64::try_from(piece.len()).unwrap_or(self.left);
        if let Some(&last) = piece.last() {
            self.mid_line = last != b'\n';
        }
        self.cut = read > piece.len();
        if self.cut {
            let newline = if self.mid_line { "\n" } else { "" };
            piece.extend(format!("{newline}psh: {}\n", self.message()).into_bytes());
        }
        let written = ignoring(&[SIGPIPE], || write_stdout(&piece));
        if read == 0 || self.cut || written.is_err() {
            self.pipe = None;
        }
        self.failed = written.err().filter(|err| err.kind() != io::ErrorKind::BrokenPipe);
    }
}

/// Waits a moment for a child to change, and copies the output of a capped one meanwhile.
fn pause(output: Option<&mut Capped>) {
    // A signal that comes just before the sleep does not end it: the next round sees it.
    let moment = PollTimeout::from(10_u8);
    match output {
        Some(output) => output.copy(moment, moment),
        None => drop(poll(&mut [], moment)),
    }
}

/// Starts `body` in a child, and waits for it in the place of a shell that its program would have
/// replaced. The signals that a user sends to stop or end a job are the program's alone: this
/// process ignores them, and stops and continues when the child does. `meanwhile` runs before the
/// wait, which copies `output`.
pub(crate) fn stand_in(
    body: impl FnOnce() -> u8,
    meanwhile: impl FnOnce(),
    mut output: Option<&mut Capped>,
) -> io::Result<Change> {
    let numbers = [SIGHUP, SIGINT, SIGQUIT, SIGTERM, SIGTSTP, SIGTTIN, SIGTTOU];
    // Blocked over the fork, so that none arrives before this process ignores it.
    let blocked: SigSet =
        numbers.iter().filter_map(|&number| Signal::try_from(number).ok()).collect();
    blocked.thread_block()?;
    let started = spawn(None, || {
        unblock_signals();
        body()
    });
    let ended = started.map(|child| {
        ignoring(&numbers, || {
            unblock_signals();
            meanwhile();
            loop {
                match wait_pid(child.id(), output.is_none(), true) {
                    Waited::Changed(Change::Stopped(_)) => {
                        // Stops here until a `SIGCONT`, which the child may not have got.
                        drop(kill(pid(), SIGSTOP));
                        drop(kill(child.id(), SIGCONT));
                    }
                    Waited::Changed(change) => break change,
                    Waited::NotChild => break Change::Exited(127),
                    Waited::Running => pause(output.as_deref_mut()),
                    Waited::Interrupted => {}
                }
            }
        })
    });
    unblock_signals();
    ended
}

/// Starts `body` in a child that leads a new process group, and waits for it until `deadline`.
/// Then the group gets `SIGTERM`, and `SIGKILL` after `grace` if a process of it is left: gives
/// `None`. `late` gets the group at the deadline. A signal that ends this process goes to the group in its place.
/// `meanwhile` runs before the wait, which copies `output`. The caller must end soon after: its signals stay caught.
pub(crate) fn run_until(
    deadline: Instant,
    grace: Duration,
    late: impl Fn(i32),
    body: impl FnOnce() -> u8,
    meanwhile: impl FnOnce(),
    mut output: Option<&mut Capped>,
) -> io::Result<Option<Change>> {
    let forwarded = [SIGHUP, SIGINT, SIGQUIT, SIGTERM];
    // Blocked over the fork, so that none arrives before this process catches it.
    let blocked: SigSet =
        forwarded.iter().filter_map(|&number| Signal::try_from(number).ok()).collect();
    blocked.thread_block()?;
    // shortcut: the group is not in the foreground of a terminal, as with `timeout(1)`: a program
    // that reads the terminal stops until the deadline.
    let child = spawn(Some(Group { id: 0, tty: None }), || {
        unblock_signals();
        body()
    })
    .inspect_err(|_| unblock_signals())?;
    // `SIGCHLD` ends the sleep below.
    for number in forwarded.into_iter().chain([SIGCHLD]) {
        set_disposition(number, Disposition::Catch);
    }
    unblock_signals();
    meanwhile();
    let group = child.id();
    let (mut ended, mut kill_at) = (None, None);
    loop {
        if let Waited::Changed(change) = wait_pid(child.id(), false, false) {
            ended = Some(change);
        }
        let now = Instant::now();
        match kill_at {
            // Also an end that is seen late. The ID of a reaped leader can be of another group.
            None if ended.is_some() => return Ok(ended),
            None if now >= deadline => {
                // A stopped process gets the signal only after `SIGCONT`.
                for number in [SIGTERM, SIGCONT] {
                    drop(kill_group(group, number));
                }
                late(group);
                kill_at = Some(now + grace);
            }
            Some(_) if ended.is_some() && kill_group(group, 0).is_err() => return Ok(None),
            Some(at) if now >= at => {
                drop(kill_group(group, SIGKILL));
                // Fails when the child was reaped before.
                drop(wait(&child));
                return Ok(None);
            }
            _ => {}
        }
        while let Some(number) = take_signal() {
            if number != SIGCHLD {
                drop(kill_group(group, number));
            }
        }
        pause(output.as_deref_mut());
    }
}

/// Ends the process by the signal `number`, so that its parent sees the end that its program had.
/// Returns when the signal does not end it.
pub(crate) fn end_by(number: i32) {
    // The program dumped its core; one of the shell must not replace it.
    if let Ok((_, hard)) = getrlimit(Resource::RLIMIT_CORE) {
        let _ = setrlimit(Resource::RLIMIT_CORE, 0, hard);
    }
    if let Ok(sig) = Signal::try_from(number) {
        set_signal(sig, SigHandler::SigDfl);
    }
    drop(kill(pid(), number));
}

/// Holds back the signal `number` until `unblock_signals`.
pub(crate) fn block_signal(number: i32) {
    // The only error is for a bad argument.
    let _ = Signal::try_from(number).map(|sig| SigSet::from(sig).thread_block());
}

/// Lets all signals through: a parent can start the shell with some blocked.
pub(crate) fn unblock_signals() {
    // The only error is for a bad argument.
    let _ = SigSet::empty().thread_set_mask();
}

/// Sends the signal `number` to the process `pid`; 0 only tests that it exists.
pub(crate) fn kill(pid: i32, number: i32) -> io::Result<()> {
    #[expect(unsafe_code, reason = "kill() takes numbers that nix has no type for (RTMIN..RTMAX)")]
    // SAFETY: kill() reads no memory of the process; a bad number or pid is an error.
    if unsafe { nix::libc::kill(pid, number) } == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

/// As [`kill`], for each process of `group`. A job with no process has the group 0, and 0 and -1 would name
/// the group of the shell and every process.
pub(crate) fn kill_group(group: i32, number: i32) -> io::Result<()> {
    if group > 1 { kill(-group, number) } else { Err(Errno::ESRCH.into()) }
}

/// The process group of the process `pid`, or 0.
pub(crate) fn group_of(pid: i32) -> i32 {
    getpgid(Some(Pid::from_raw(pid))).map_or(0, Pid::as_raw)
}

/// In a mark: its shell looks for the limit of processes. The nanoseconds below need 30 bits.
pub(crate) const LOOKS: u64 = 0x8000_0000;

/// True when the process `pid` has the `mark`, with [`LOOKS`] or not.
pub(crate) fn has_mark(pid: i32, mark: u64) -> bool {
    soft_locks(pid).is_some_and(|found| found & !LOOKS == mark)
}

/// The soft limit of locks of the process `pid`.
pub(crate) fn soft_locks(pid: i32) -> Option<u64> {
    // `RLIMIT_LOCKS` on each target; its type in libc is not the same on each.
    const LOCKS: c_int = 10;
    let mut found = [0_u64; 2];
    let old = std::ptr::null::<u64>();
    #[expect(unsafe_code, reason = "nix has no prlimit()")]
    // SAFETY: the kernel writes the two numbers of `rlimit64` to `found`, and reads no memory.
    let done = unsafe {
        nix::libc::syscall(nix::libc::SYS_prlimit64, pid, LOCKS, old, found.as_mut_ptr())
    };
    (done == 0).then_some(found[0])
}

/// Sends the signal `number` to the process `pid` when it has the `mark` and, with `near`, is in the kernel session of
/// the shell. Gives whether it still runs, or `None` when it is not such a process.
pub(crate) fn signal_marked(pid: i32, mark: u64, near: bool, number: i32) -> Option<bool> {
    use nix::libc::{SYS_pidfd_open, SYS_pidfd_send_signal, syscall};
    // Most processes are of others, and this call is the cheapest.
    if !has_mark(pid, mark) {
        return None;
    }
    #[expect(unsafe_code, reason = "nix has no pidfd_open()")]
    // SAFETY: the call takes numbers, and gives a new descriptor that nothing else owns.
    let process = unsafe {
        let fd = RawFd::try_from(syscall(SYS_pidfd_open, pid, 0)).ok().filter(|&fd| fd >= 0)?;
        OwnedFd::from_raw_fd(fd)
    };
    // The process can have ended before the descriptor, which stays with the one that has the ID now.
    if !has_mark(pid, mark) || near && getsid(Some(Pid::from_raw(pid))) != getsid(None) {
        return None;
    }
    let no_info = std::ptr::null::<nix::libc::siginfo_t>();
    #[expect(unsafe_code, reason = "nix has no pidfd_send_signal()")]
    // SAFETY: the call takes numbers and a null pointer, and reads no memory. It fails for a process that is gone.
    let _sent = unsafe { syscall(SYS_pidfd_send_signal, process.as_raw_fd(), number, no_info, 0) };
    // Readable from the end of the process on, also before its parent reaps it.
    Some(!marked(process.as_fd()))
}

/// Forks a process that runs `body` apart from the shell: with its own session and no descriptor, folder or mark. It
/// is no child of the shell: a program that takes its place can wait for all of its children.
pub(crate) fn detach(body: impl FnOnce()) {
    match try_fork() {
        Ok(ForkResult::Parent { child }) => return drop(wait(&Child(child))),
        Ok(ForkResult::Child) => {}
        Err(_) => return,
    }
    let _ = setsid();
    if !matches!(try_fork(), Ok(ForkResult::Child)) {
        exit(0)
    }
    let _ = chdir(Path::new("/"));
    drop(close_range(0, RawFd::MAX, 0));
    for sig in [Signal::SIGHUP, Signal::SIGINT, Signal::SIGQUIT, Signal::SIGTERM] {
        set_signal(sig, SigHandler::SigDfl);
    }
    if let Ok((_, hard)) = limits(Resource::RLIMIT_LOCKS) {
        drop(set_limits(Resource::RLIMIT_LOCKS, hard, hard));
    }
    body();
    exit(0)
}

/// The standard search path (`confstr(_CS_PATH)`), used when `PATH` is unset and by `command -p`.
/// Hosts such as NixOS keep the standard utilities elsewhere than `/bin`.
pub(crate) fn default_path() -> &'static [u8] {
    static PATH: OnceLock<Vec<u8>> = OnceLock::new();
    PATH.get_or_init(|| {
        #[expect(unsafe_code, reason = "nix has no confstr without its `feature` module")]
        // SAFETY: a null buffer with length 0 only returns the needed size; the second call
        // writes at most `size` bytes into a buffer of that size.
        let value = unsafe {
            let size = nix::libc::confstr(nix::libc::_CS_PATH, std::ptr::null_mut(), 0);
            let mut buf = vec![0u8; size];
            nix::libc::confstr(nix::libc::_CS_PATH, buf.as_mut_ptr().cast(), size);
            buf.pop();
            buf
        };
        if value.is_empty() { b"/usr/bin:/bin".to_vec() } else { value }
    })
}

pub(crate) fn exit(status: u8) -> ! {
    #[expect(clippy::exit, reason = "the shell process and its children end here")]
    std::process::exit(i32::from(status))
}

/// Replaces the process with the program at `path`, with the environment `envp`. Gives the error
/// when that fails.
pub(crate) fn exec(path: &CStr, argv: &[CString], envp: &[CString]) -> io::Error {
    // After an error the shell goes on, or runs the file as a script.
    let Err(err) = as_program(|| execve(path, argv, envp));
    err.into()
}

/// Runs `body`, which starts a program, with the action of SIGXFSZ that programs get.
pub(crate) fn as_program<T>(body: impl FnOnce() -> T) -> T {
    let ignored = PROGRAMS_IGNORE_XFSZ.load(Ordering::Relaxed);
    let before = if ignored { None } else { set_action(Signal::SIGXFSZ, SigHandler::SigDfl) };
    let result = body();
    if let Some(before) = before {
        put_back(Signal::SIGXFSZ, &before);
    }
    result
}

/// Writes one byte to `fd`: a mark that `marked` finds. A failure leaves no mark.
pub(crate) fn mark(fd: BorrowedFd<'_>) {
    let _written = write(fd, b"1");
}

/// True when `fd` holds a byte, which it does not wait for.
pub(crate) fn marked(fd: BorrowedFd<'_>) -> bool {
    let mut found = [PollFd::new(fd, PollFlags::POLLIN)];
    poll(&mut found, PollTimeout::ZERO).is_ok_and(|ready| ready > 0)
}

/// Gives a pipe: the read end and the write end. Both are close-on-exec.
pub(crate) fn pipe() -> io::Result<(OwnedFd, OwnedFd)> {
    pipe2(OFlag::O_CLOEXEC).map_err(io::Error::from)
}

/// Makes `fd` the file descriptor `target`, which is then not close-on-exec, and closes `fd`.
pub(crate) fn move_fd(fd: OwnedFd, target: RawFd) -> io::Result<()> {
    if fd.as_raw_fd() == target {
        let _flags = fcntl(&fd, FcntlArg::F_SETFD(FdFlag::empty())).map_err(io::Error::from)?;
        let _kept: RawFd = fd.into_raw_fd();
        return Ok(());
    }
    dup_to(fd.as_raw_fd(), target)
}

/// How `open` opens a file. The mode of a new file is 0666 minus the umask. `ReadWrite` creates a
/// missing file. `Truncate` creates a missing file and empties an existing one. `Exclusive` creates
/// the file and fails when it exists. `Existing` empties an existing file. `Append` writes at the
/// end and creates a missing file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Open {
    Read,
    ReadWrite,
    Truncate,
    Exclusive,
    Existing,
    Append,
}

/// Opens the file `path`. The descriptor is close-on-exec.
pub(crate) fn open_file(path: &[u8], how: Open) -> io::Result<OwnedFd> {
    let flags = match how {
        Open::Read => OFlag::O_RDONLY,
        Open::ReadWrite => OFlag::O_RDWR.union(OFlag::O_CREAT),
        Open::Truncate => OFlag::O_WRONLY.union(OFlag::O_CREAT).union(OFlag::O_TRUNC),
        Open::Exclusive => OFlag::O_WRONLY.union(OFlag::O_CREAT).union(OFlag::O_EXCL),
        Open::Existing => OFlag::O_WRONLY.union(OFlag::O_TRUNC),
        Open::Append => OFlag::O_WRONLY.union(OFlag::O_CREAT).union(OFlag::O_APPEND),
    };
    let path = Path::new(OsStr::from_bytes(path));
    open(path, flags.union(OFlag::O_CLOEXEC), Mode::from_bits_truncate(0o666))
        .map_err(io::Error::from)
}

/// Gives a copy of `fd` at a number of `min` or more. The copy is close-on-exec.
pub(crate) fn dup_above(fd: RawFd, min: RawFd) -> io::Result<OwnedFd> {
    // SAFETY: the borrow ends with this call; a closed `fd` makes fcntl fail with EBADF.
    #[expect(unsafe_code, reason = "borrows a descriptor by number")]
    let borrowed = unsafe { BorrowedFd::borrow_raw(fd) };
    let copy = fcntl(borrowed, FcntlArg::F_DUPFD_CLOEXEC(min)).map_err(io::Error::from)?;
    #[expect(unsafe_code, reason = "takes ownership of the new descriptor")]
    // SAFETY: fcntl just made `copy`, and nothing else refers to it.
    Ok(unsafe { OwnedFd::from_raw_fd(copy) })
}

/// Makes `target` a copy of the open descriptor `from`; `target` is then not close-on-exec. An
/// error (EBADF) when `from` is not open.
pub(crate) fn dup_to(from: RawFd, target: RawFd) -> io::Result<()> {
    #[expect(unsafe_code, reason = "borrows a descriptor by number")]
    // SAFETY: the borrow ends with this call; a closed `from` makes dup3 fail with EBADF.
    let borrowed = unsafe { BorrowedFd::borrow_raw(from) };
    if from == target {
        return fcntl(borrowed, FcntlArg::F_GETFD).map(drop).map_err(io::Error::from);
    }
    #[expect(unsafe_code, reason = "dup3 onto a number that can be an open descriptor")]
    // SAFETY: the shell owns its descriptors by number; replacing `target` is what the caller
    // asks for, and nothing else holds an owned handle to it.
    let new = unsafe { nix::unistd::dup3_raw(borrowed, target, OFlag::empty()) }
        .map_err(io::Error::from)?;
    let _kept: RawFd = new.into_raw_fd();
    Ok(())
}

/// False when `fd` is open for reading only and `output` is true, or for writing only and
/// `output` is false: a duplication from it is an error (XCU 2.7.6, 2.7.5). A closed `fd` is left
/// to the duplication, which fails.
pub(crate) fn allows_dup(fd: RawFd, output: bool) -> bool {
    #[expect(unsafe_code, reason = "borrows a descriptor by number")]
    // SAFETY: the borrow ends with this call; a closed `fd` makes fcntl fail with EBADF.
    let borrowed = unsafe { BorrowedFd::borrow_raw(fd) };
    let Ok(flags) = fcntl(borrowed, FcntlArg::F_GETFL) else {
        return true;
    };
    let mode = OFlag::from_bits_truncate(flags).intersection(OFlag::O_ACCMODE);
    mode != if output { OFlag::O_RDONLY } else { OFlag::O_WRONLY }
}

/// Gives a file with no name in `std::env::temp_dir()`, open for reading and writing. `O_TMPFILE`
/// gives it no name at any time, so no error path can leave a file behind.
pub(crate) fn tmpfile() -> io::Result<File> {
    let fd = open(
        &std::env::temp_dir(),
        OFlag::O_TMPFILE.union(OFlag::O_RDWR).union(OFlag::O_CLOEXEC),
        Mode::from_bits_truncate(0o600),
    )
    .map_err(io::Error::from)?;
    Ok(File::from(fd))
}

/// Closes the descriptor `fd`. Nothing happens when it is not open.
pub(crate) fn close(fd: RawFd) {
    // EBADF for a descriptor that is not open is the answer the caller wants.
    let _ = nix::unistd::close(fd);
}

/// True when `path` is a regular file that the process may execute.
pub(crate) fn is_executable(path: &Path) -> bool {
    is_regular(path) && access(path, AccessFlags::X_OK).is_ok()
}

/// True when `path` is a regular file.
pub(crate) fn is_regular(path: &Path) -> bool {
    stat(path)
        .is_ok_and(|st| SFlag::from_bits_truncate(st.st_mode) & SFlag::S_IFMT == SFlag::S_IFREG)
}

/// A file test of `test`: `op` is the letter of `-b -c -d -e -f -g -h -k -L -O -G -p -r -s -S -u -w
/// -x`. A file that does not exist fails every test.
pub(crate) fn file_test(op: u8, path: &[u8]) -> bool {
    use nix::sys::stat::{Mode, lstat};

    let path = Path::new(OsStr::from_bytes(path));
    let access_flag = match op {
        b'r' => Some(AccessFlags::R_OK),
        b'w' => Some(AccessFlags::W_OK),
        b'x' => Some(AccessFlags::X_OK),
        _ => None,
    };
    if let Some(flag) = access_flag {
        return access(path, flag).is_ok();
    }
    let Ok(st) = (if matches!(op, b'h' | b'L') { lstat(path) } else { stat(path) }) else {
        return false;
    };
    let kind = SFlag::from_bits_truncate(st.st_mode) & SFlag::S_IFMT;
    let has = |bit| Mode::from_bits_truncate(st.st_mode).contains(bit);
    match op {
        b'e' => true,
        b'b' => kind == SFlag::S_IFBLK,
        b'c' => kind == SFlag::S_IFCHR,
        b'd' => kind == SFlag::S_IFDIR,
        b'f' => kind == SFlag::S_IFREG,
        b'p' => kind == SFlag::S_IFIFO,
        b'S' => kind == SFlag::S_IFSOCK,
        b'h' | b'L' => kind == SFlag::S_IFLNK,
        b's' => st.st_size > 0,
        b'u' => has(Mode::S_ISUID),
        b'g' => has(Mode::S_ISGID),
        b'k' => has(Mode::S_ISVTX),
        b'O' => st.st_uid == nix::unistd::geteuid().as_raw(),
        b'G' => st.st_gid == nix::unistd::getegid().as_raw(),
        _ => false,
    }
}

/// The file comparison `op` of `test`: `-nt` (newer), `-ot` (older) or `-ef` (same file). A file
/// that does not exist is older than one that does.
pub(crate) fn file_cmp(op: &[u8], left: &[u8], right: &[u8]) -> bool {
    type Stat = Option<nix::sys::stat::FileStat>;
    fn newer(x: &Stat, y: &Stat) -> bool {
        match (x, y) {
            (Some(x), Some(y)) => (x.st_mtime, x.st_mtime_nsec) > (y.st_mtime, y.st_mtime_nsec),
            (Some(_), None) => true,
            _ => false,
        }
    }
    let stat_of = |path: &[u8]| stat(Path::new(OsStr::from_bytes(path))).ok();
    let (left, right) = (stat_of(left), stat_of(right));
    match op {
        b"-nt" => newer(&left, &right),
        b"-ot" => newer(&right, &left),
        _ => {
            matches!((left, right), (Some(l), Some(r)) if l.st_dev == r.st_dev && l.st_ino == r.st_ino)
        }
    }
}

/// The first match of the POSIX extended regular expression `pattern` in `text`: the whole match and
/// then its groups, which are empty when they match nothing. Empty when there is no match, and
/// `None` when `pattern` is bad. A NUL ends both. With `fold` it matches without case.
pub(crate) fn regex_match(pattern: &[u8], text: &[u8], fold: bool) -> Option<Vec<Vec<u8>>> {
    let until_nul = |bytes: &[u8]| CString::new(bytes.split(|b| *b == 0).next()?).ok();
    let (pattern, subject) = (until_nul(pattern)?, until_nul(text)?);
    let mut regex = std::mem::MaybeUninit::<nix::libc::regex_t>::uninit();
    let none = nix::libc::regmatch_t { rm_so: -1, rm_eo: -1 };
    let mut matches = Vec::new();
    #[expect(unsafe_code, reason = "nix has no regular expressions")]
    // SAFETY: both strings end with a NUL. `regex` is read only after regcomp has set it, and freed
    // one time. The libc crate hides `re_nsub`, the number of groups: it is the first word of the
    // `regex_t` of musl and the seventh of that of glibc, which both are part of the ABI. regexec
    // writes at most `matches.len()` items.
    let status = unsafe {
        // The two flags are separate bits, so their sum has both.
        let flags = nix::libc::REG_EXTENDED + if fold { nix::libc::REG_ICASE } else { 0 };
        if nix::libc::regcomp(regex.as_mut_ptr(), pattern.as_ptr(), flags) != 0 {
            return None;
        }
        let word = if cfg!(target_env = "musl") { 0 } else { 6 };
        matches.resize(regex.as_ptr().cast::<usize>().add(word).read() + 1, none);
        let (len, out) = (matches.len(), matches.as_mut_ptr());
        let status = nix::libc::regexec(regex.as_ptr(), subject.as_ptr(), len, out, 0);
        nix::libc::regfree(regex.as_mut_ptr());
        status
    };
    if status != 0 {
        return Some(Vec::new());
    }
    let group = |m: &nix::libc::regmatch_t| {
        let range = usize::try_from(m.rm_so).ok()?..usize::try_from(m.rm_eo).ok()?;
        Some(text.get(range)?.to_vec())
    };
    Some(matches.iter().map(|m| group(m).unwrap_or_default()).collect())
}

/// The device and inode of the file of the descriptor `fd`, or `None` when it is not open.
pub(crate) fn file_id(fd: RawFd) -> Option<(u64, u64)> {
    #[expect(unsafe_code, reason = "borrows a descriptor by number")]
    // SAFETY: the borrow ends with this call; a closed `fd` makes fstat fail with EBADF.
    let borrowed = unsafe { BorrowedFd::borrow_raw(fd) };
    fstat(borrowed).ok().map(|found| (found.st_dev, found.st_ino))
}

/// True when descriptor `fd` is a terminal.
pub(crate) fn is_tty(fd: RawFd) -> bool {
    #[expect(unsafe_code, reason = "borrows a descriptor by number")]
    // SAFETY: the borrow ends with this call; a closed `fd` makes isatty fail with EBADF.
    let borrowed = unsafe { BorrowedFd::borrow_raw(fd) };
    isatty(borrowed).unwrap_or(false)
}

/// True when the error says that the file is not in an executable format.
pub(crate) fn is_noexec(err: &io::Error) -> bool {
    err.raw_os_error().map(Errno::from_raw) == Some(Errno::ENOEXEC)
}

/// The description of `err` without its number, as `strerror()` gives it, and the option for a limit of the session.
pub(crate) fn error_text(err: &io::Error) -> String {
    let kind = err.kind();
    let hint = if kind == io::ErrorKind::FileTooLarge {
        hint(Resource::RLIMIT_FSIZE)
    } else if kind == io::ErrorKind::OutOfMemory {
        hint(Resource::RLIMIT_DATA)
    } else {
        ""
    };
    plain_text(err) + hint
}

/// [`error_text`] for an error that no limit of memory or file size causes.
pub(crate) fn plain_text(err: &io::Error) -> String {
    let text = |code| match Errno::from_raw(code).desc() {
        // The text of libc.
        "Try again" => "Resource temporarily unavailable".to_owned(),
        "Out of memory" => "Cannot allocate memory".to_owned(),
        text => text.to_owned(),
    };
    err.raw_os_error().map_or_else(|| err.to_string(), text)
}

/// Set when the text of an error got a hint, for the kind `limit` of the report that takes it.
pub(crate) static HINTED: AtomicBool = AtomicBool::new(false);

/// How to change the limit of `resource`, when it is one of `--limits`. Allocates nothing.
pub(crate) fn hint(resource: Resource) -> &'static str {
    if of_session(resource).is_none() {
        return "";
    }
    HINTED.store(true, Ordering::Relaxed);
    if resource == Resource::RLIMIT_NPROC {
        "; --limits pids=N changes it"
    } else if resource == Resource::RLIMIT_DATA {
        "; --limits memory=SIZE changes it"
    } else {
        "; --limits file_size=SIZE changes it"
    }
}

/// The value of `PS1` when it is not set: `# ` for the superuser, `$ ` for others (XCU 2.5.3).
pub(crate) fn default_ps1() -> &'static [u8] {
    if nix::unistd::geteuid().is_root() { b"# " } else { b"$ " }
}

/// The name of the user of the shell, and whether it is the superuser.
pub(crate) fn user() -> (String, bool) {
    let euid = nix::unistd::geteuid();
    let name = User::from_uid(euid).ok().flatten().map(|user| user.name);
    (name.unwrap_or_default(), euid.is_root())
}

/// The name of the real user and the names of its groups, from the user database; none for a user
/// that it does not have.
pub(crate) fn real_user() -> io::Result<(Option<String>, Vec<String>)> {
    let Some(user) = User::from_uid(nix::unistd::getuid())? else {
        return Ok((None, Vec::new()));
    };
    let mut groups = Vec::new();
    for id in getgrouplist(&CString::new(user.name.as_str())?, user.gid)? {
        groups.extend(UserGroup::from_gid(id)?.map(|group| group.name));
    }
    Ok((Some(user.name), groups))
}

/// The path of the terminal on standard input.
pub(crate) fn tty_name() -> Option<String> {
    nix::unistd::ttyname(io::stdin()).ok().map(|path| path.display().to_string())
}

/// The user of the process at the other end of `stream`, as it was at the connect (`SO_PEERCRED`).
pub(crate) fn peer_uid(stream: &UnixStream) -> io::Result<u32> {
    Ok(getsockopt(stream, PeerCredentials)?.uid())
}

/// True when no process listens on the socket file `path`. It does not wait for a listener that is
/// slow to accept.
pub(crate) fn refuses(path: &Path) -> bool {
    let kind = SockFlag::SOCK_CLOEXEC.union(SockFlag::SOCK_NONBLOCK);
    let Ok(client) = socket(AddressFamily::Unix, SockType::Stream, kind, None) else {
        return false;
    };
    let result = UnixAddr::new(path).and_then(|at| connect(client.as_raw_fd(), &at));
    result == Err(Errno::ECONNREFUSED)
}

/// The name of the host.
pub(crate) fn host_name() -> String {
    nix::unistd::gethostname().unwrap_or_default().to_string_lossy().into_owned()
}

/// Reads at most `buf.len()` bytes from `fd`, with no buffer of the shell in between, so that a
/// command that runs next gets the bytes that were not read. Gives 0 at the end of input.
pub(crate) fn read_fd(fd: impl AsFd, buf: &mut [u8]) -> io::Result<usize> {
    loop {
        match read(&fd, buf) {
            Err(Errno::EINTR) => {}
            result => return result.map_err(io::Error::from),
        }
    }
}

/// As [`read_fd`], but a signal that stops the wait gives the error `Interrupted`.
pub(crate) fn read_once(fd: impl AsFd, buf: &mut [u8]) -> io::Result<usize> {
    read(fd, buf).map_err(io::Error::from)
}

/// The most bytes that [`read_until`] takes at once from a file on a disk.
pub(crate) const LINE_BLOCK: usize = 4096;

/// The size of the buffer for [`read_until`]: a block for a file on a disk, else one byte. A file of
/// `/proc` or `/sys` has no blocks: a seek there can make its text again, or do nothing.
pub(crate) fn line_block(fd: BorrowedFd<'_>) -> usize {
    let on_disk = fstat(fd).is_ok_and(|st| {
        st.st_blocks > 0 && SFlag::from_bits_truncate(st.st_mode) & SFlag::S_IFMT == SFlag::S_IFREG
    });
    if on_disk { LINE_BLOCK } else { 1 }
}

/// As [`read_once`], but takes no byte after the first `delim`, so that the rest stays for the next
/// reader of `fd`. A larger buffer than one byte is filled with no move of the offset, which then
/// goes to the end of what was used.
pub(crate) fn read_until(
    fd: BorrowedFd<'_>,
    buf: &mut [u8],
    delim: Option<u8>,
) -> io::Result<usize> {
    let (Some(delim), 2..) = (delim, buf.len()) else { return read_once(fd, buf) };
    let Ok(start) = lseek(fd, 0, Whence::SeekCur) else {
        return read_once(fd, buf.get_mut(..1).unwrap_or_default());
    };
    let read = pread(fd, buf, start)?;
    let used = buf.iter().take(read).position(|&b| b == delim).map_or(read, |at| at + 1);
    let used_bytes = i64::try_from(used).map_err(io::Error::other)?;
    lseek(fd, start + used_bytes, Whence::SeekSet)?;
    Ok(used)
}

/// Writes all of `buf` to descriptor 1. Unlike `io::stdout`, it reports a closed descriptor.
pub(crate) fn write_stdout(mut buf: &[u8]) -> io::Result<()> {
    while !buf.is_empty() {
        match write(io::stdout(), buf) {
            Err(Errno::EINTR) => {}
            Err(err) => return Err(io::Error::from(err)),
            Ok(written) => buf = buf.get(written..).unwrap_or_default(),
        }
    }
    Ok(())
}

/// The home folder of the user `name`, or `None` when there is no such user.
pub(crate) fn home_of(name: &str) -> Option<Vec<u8>> {
    let user = User::from_name(name).ok()??;
    Some(user.dir.into_os_string().into_vec())
}

/// Changes the current folder to `path`.
pub(crate) fn chdir(path: &Path) -> bool {
    nix::unistd::chdir(path).is_ok()
}

/// The file creation mask. `set` is the new mask, or `None` to only read it.
pub(crate) fn umask(set: Option<u32>) -> u32 {
    let old = nix::sys::stat::umask(Mode::from_bits_truncate(set.unwrap_or(0)));
    if set.is_none() {
        let _ = nix::sys::stat::umask(old);
    }
    old.bits()
}

/// The soft and hard limit of `resource`; `None` is no limit.
pub(crate) fn limits(resource: Resource) -> io::Result<(Option<u64>, Option<u64>)> {
    let (soft, hard) = getrlimit(resource).map_err(io::Error::from)?;
    let finite = |limit| (limit != RLIM_INFINITY).then_some(limit);
    Ok((finite(soft), finite(hard)))
}

/// Sets the soft and hard limit of `resource`; `None` is no limit.
pub(crate) fn set_limits(
    resource: Resource,
    soft: Option<u64>,
    hard: Option<u64>,
) -> io::Result<()> {
    setrlimit(resource, soft.unwrap_or(RLIM_INFINITY), hard.unwrap_or(RLIM_INFINITY))
        .map_err(io::Error::from)
        .map(|()| find_stack_limit())
}

/// The user and system time in microseconds of the shell and of its children that were waited for.
pub(crate) fn cpu_times() -> [[i64; 2]; 2] {
    let read = |who| {
        getrusage(who).map_or([0, 0], |usage| {
            let (user, system) = (usage.user_time(), usage.system_time());
            [micros(user.tv_sec(), user.tv_usec()), micros(system.tv_sec(), system.tv_usec())]
        })
    };
    [read(UsageWho::RUSAGE_SELF), read(UsageWho::RUSAGE_CHILDREN)]
}

fn micros(secs: i64, rest: i64) -> i64 {
    secs * 1_000_000 + rest
}

/// True when the error is EINVAL.
pub(crate) fn is_invalid(err: &io::Error) -> bool {
    err.raw_os_error().map(Errno::from_raw) == Some(Errno::EINVAL)
}

/// True when the error says that the descriptor is not open.
pub(crate) fn is_bad_fd(err: &io::Error) -> bool {
    err.raw_os_error().map(Errno::from_raw) == Some(Errno::EBADF)
}

/// `value` as C `printf` writes it with the conversion `%<flags>*.*<conversion>`. A negative
/// `width` fills on the right, a negative `precision` is none. Empty for a letter that is no float
/// conversion, and for a result too long for C.
#[expect(unsafe_code, reason = "Rust formats `%e` and `%g` in another way than C")]
pub(crate) fn format_float(
    flags: &[u8],
    width: i32,
    precision: i32,
    conversion: u8,
    value: f64,
) -> Option<Vec<u8>> {
    let flags = flags.iter().copied().filter(|flag| b"-+ #0".contains(flag));
    let format: Vec<u8> =
        b"%".iter().copied().chain(flags).chain([b'*', b'.', b'*', conversion]).collect();
    let (true, Ok(format)) = (b"eEfFgG".contains(&conversion), CString::new(format)) else {
        return Some(Vec::new());
    };
    let write = |buffer: &mut [u8]| {
        let (start, size) = (buffer.as_mut_ptr().cast(), buffer.len());
        // SAFETY: the format takes two ints and a double, as given: it holds `%`, flags, `*.*` and
        // a float conversion. snprintf writes at most `size` bytes to `start`.
        let len =
            unsafe { nix::libc::snprintf(start, size, format.as_ptr(), width, precision, value) };
        usize::try_from(len).unwrap_or(0)
    };
    let size = write(&mut []) + 1;
    let mut out = Vec::new();
    // The width sizes it: memory that is short is no abort.
    may_fail(|| out.try_reserve_exact(size)).ok()?;
    out.resize(size, 0);
    let len = write(&mut out);
    out.truncate(len);
    Some(out)
}

/// The number at the start of `text` as C `strtod` reads it, the count of the bytes it used, and
/// whether it is too large or too small for a double.
#[expect(unsafe_code, reason = "nix has no safe strtod")]
pub(crate) fn parse_float(text: &[u8]) -> (f64, usize, bool) {
    let Ok(text) = CString::new(text) else { return (0.0, 0, false) };
    let mut end = std::ptr::null_mut();
    Errno::clear();
    // SAFETY: `text` ends with a NUL; strtod sets `end` to a byte of `text`.
    let value = unsafe { nix::libc::strtod(text.as_ptr(), &raw mut end) };
    // A subnormal result sets ERANGE too, but it keeps a value: bash gives no error for it.
    let range = Errno::last() == Errno::ERANGE && (value == 0.0 || value.is_infinite());
    (value, end.addr().saturating_sub(text.as_ptr().addr()), range)
}

#[cfg(test)]
mod tests;
