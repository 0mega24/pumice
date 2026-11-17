//! System calls. The only module that uses `nix` or `unsafe`.

use std::ffi::{CStr, CString};
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, IntoRawFd, OwnedFd, RawFd};
use std::path::Path;

use nix::errno::Errno;
use nix::fcntl::{FcntlArg, FdFlag, OFlag, fcntl};
use nix::sys::signal::{SigHandler, Signal, signal};
use nix::sys::stat::{SFlag, stat};
use nix::sys::wait::{WaitStatus, waitpid};
use nix::unistd::{AccessFlags, ForkResult, Pid, access, execv, fork, isatty, pipe2, read};

/// A child process that has not been waited for.
#[derive(Debug)]
#[must_use = "a child must be waited for"]
pub(crate) struct Child(Pid);

/// Sets the signal dispositions that the shell needs at startup.
pub(crate) fn init() {
    // The Rust runtime ignores SIGPIPE before `main`. A shell and the commands it starts must get
    // the default action, so that a writer to a closed pipe stops.
    set_signal(Signal::SIGPIPE, SigHandler::SigDfl);
}

/// Makes the process ignore SIGINT and SIGQUIT, as an asynchronous list does when job control is
/// off (XCU 2.11).
pub(crate) fn ignore_interrupts() {
    set_signal(Signal::SIGINT, SigHandler::SigIgn);
    set_signal(Signal::SIGQUIT, SigHandler::SigIgn);
}

fn set_signal(sig: Signal, handler: SigHandler) {
    #[expect(
        unsafe_code,
        reason = "signal() is unsafe because a handler can be any function"
    )]
    // SAFETY: the handler is SIG_DFL or SIG_IGN, never a function, so no code runs in a signal
    // context.
    // The only error is EINVAL for a signal that can not be caught; these signals can.
    let _ = unsafe { signal(sig, handler) };
}

/// Starts a child process that runs `body` and exits with the status it returns.
pub(crate) fn spawn(body: impl FnOnce() -> u8) -> io::Result<Child> {
    #[expect(
        unsafe_code,
        reason = "fork() is unsafe in a process with more than one thread"
    )]
    // SAFETY: the shell has one thread, so the child gets a consistent copy of all memory and
    // locks.
    match unsafe { fork() }.map_err(io::Error::from)? {
        ForkResult::Parent { child } => Ok(Child(child)),
        ForkResult::Child => exit(body()),
    }
}

/// Waits for `child` to end. Gives its exit status, or 128 plus the signal number that ended it.
pub(crate) fn wait(child: &Child) -> io::Result<u8> {
    loop {
        match waitpid(child.0, None) {
            Ok(WaitStatus::Exited(_, code)) => return Ok(u8::try_from(code & 0xff).unwrap_or(1)),
            Ok(WaitStatus::Signaled(_, sig, _)) => return Ok(signal_status(sig)),
            Ok(_) | Err(Errno::EINTR) => {}
            Err(err) => return Err(err.into()),
        }
    }
}

fn signal_status(sig: Signal) -> u8 {
    #[expect(
        clippy::as_conversions,
        reason = "Signal is a repr(i32) enum of the signal numbers"
    )]
    let number = sig as i32;
    u8::try_from(number.saturating_add(128)).unwrap_or(u8::MAX)
}

/// Ends the process with `status`.
pub(crate) fn exit(status: u8) -> ! {
    #[expect(clippy::exit, reason = "the shell process and its children end here")]
    std::process::exit(i32::from(status))
}

/// Replaces the process with the program at `path`. Gives the error when that fails.
pub(crate) fn exec(path: &CStr, argv: &[CString]) -> io::Error {
    match execv::<CString>(path, argv) {
        Ok(never) => match never {},
        Err(err) => err.into(),
    }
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
    #[expect(
        unsafe_code,
        reason = "dup2 onto a number that can be an open descriptor"
    )]
    // SAFETY: the shell owns its descriptors by number; replacing `target` is what the caller
    // asks for, and nothing else holds an owned handle to it.
    let new = unsafe { nix::unistd::dup2_raw(&fd, target) }.map_err(io::Error::from)?;
    let _kept: RawFd = new.into_raw_fd();
    Ok(())
}

/// Closes the descriptor `fd`, if it is open.
pub(crate) fn close(fd: RawFd) {
    #[expect(unsafe_code, reason = "takes ownership of a descriptor by number")]
    // SAFETY: the caller gives a descriptor that no `OwnedFd` in this process refers to, or one
    // whose `OwnedFd` is never used again.
    drop(unsafe { OwnedFd::from_raw_fd(fd) });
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

/// True when the error says that the file is not in an executable format.
pub(crate) fn is_noexec(err: &io::Error) -> bool {
    err.raw_os_error().map(Errno::from_raw) == Some(Errno::ENOEXEC)
}

/// The description of `err` without its number, as `strerror()` gives it.
pub(crate) fn error_text(err: &io::Error) -> String {
    err.raw_os_error().map_or_else(
        || err.to_string(),
        |code| Errno::from_raw(code).desc().to_owned(),
    )
}

/// True when standard input is a terminal.
pub(crate) fn stdin_is_terminal() -> bool {
    isatty(io::stdin()).unwrap_or(false)
}

/// Reads at most `buf.len()` bytes from standard input, with no buffer of the shell in between, so
/// that a command that runs next gets the bytes that were not read. Gives 0 at the end of input.
pub(crate) fn read_stdin(buf: &mut [u8]) -> io::Result<usize> {
    loop {
        match read(io::stdin(), buf) {
            Err(Errno::EINTR) => {}
            result => return result.map_err(io::Error::from),
        }
    }
}
