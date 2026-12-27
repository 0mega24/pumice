//! Command substitution (XCU 2.6.3).

use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, Read};
use std::os::fd::{AsFd, AsRawFd, OwnedFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use nix::poll::{PollFd, PollFlags, PollTimeout, poll};

use psh_syntax::{
    Command, ListItem, Program, Redirect, RedirectKind, RedirectOp, SimpleItem, Word,
};

use crate::builtin::trap;
use crate::exec::{RUN_END, fork_failed, is_lone_list, run_list};
use crate::expand::expand_single;
use crate::field::Field;
use crate::prompt::Commands;
use crate::script::run_text;
use crate::shell::{Exec, Flow, Shell, deeper, enough_stack, fatal, report};
use crate::sys::{self, Group, Waited};
use crate::{policy, redir};

/// Runs `program` in a child with its standard output on a pipe and gives that output without
/// its trailing newlines. `src` is the text that the spans of `program` point into. The status
/// of the child goes to `sh.subst_status`. With `again`, the child reads that text instead, so that
/// it gets the aliases of now.
pub(crate) fn output(
    sh: &mut Shell,
    src: &str,
    offset: usize,
    (program, again): (&Program, Option<&str>),
) -> Result<Vec<u8>, Flow> {
    // The child goes on lower on the same stack. No code runs after a value that is not right.
    deeper(sh, src, offset, None).and(enough_stack())?;
    if policy::deny(&sh.options, "command substitution") {
        return Err(Flow::Fatal(2));
    }
    let word = lone_input(program).filter(|_| !sh.options.posix);
    let name = word.map(|word| expand_single(sh, src, word)).transpose()?.map(Field::into_bytes);
    // A regular file is read here, with no fork. Another kind can block: a child opens it, so that
    // SIGINT stops it as it stops `$(cat file)`.
    if let Some(name) = name.as_deref().filter(|n| sys::is_regular(Path::new(OsStr::from_bytes(n))))
    {
        sh.subst_status = 0;
        let mut bytes = sys::read_file(OsStr::from_bytes(name)).unwrap_or_else(|err| {
            report(
                src,
                offset,
                format_args!("{}: {}", String::from_utf8_lossy(name), sys::error_text(&err)),
            );
            sh.subst_status = 1;
            Vec::new()
        });
        bytes.truncate(bytes.iter().rposition(|&b| b != b'\n').map_or(0, |last| last + 1));
        return Ok(bytes);
    }
    let (mut bytes, status) = capture(sh, src, offset, |sh| {
        substituted(sh, src, offset, (program, again, name.as_deref()))
    })?;
    sh.subst_status = status;
    let end = bytes.iter().rposition(|&b| b != b'\n').map_or(0, |last| last + 1);
    bytes.truncate(end);
    Ok(bytes)
}

/// Runs `body` in a child with its standard output on a pipe. Gives all of that output, and the
/// status of the child.
pub(crate) fn capture(
    sh: &mut Shell,
    src: &str,
    offset: usize,
    body: impl FnOnce(&mut Shell) -> Exec,
) -> Result<(Vec<u8>, u8), Flow> {
    let (read, write) = sys::pipe().or_else(|err| fail(src, offset, "pipe", &err))?;
    let started = start(sh, src, offset, (write, 1), read.as_raw_fd(), body);
    let child = started.or_else(|err| fork_failed(sh, src, offset, &err))?;
    // The parent reads to the end before it waits: a child that fills the pipe would block.
    let mut bytes = Vec::new();
    let mut output = Output { pipe: File::from(read), group: child.id(), commands: &mut sh.prompt };
    let read_result = sys::may_fail(|| output.read_to_end(&mut bytes));
    drop(output);
    let status = sys::wait_with(&child, || sh.prompt.kill_due())
        .map_or_else(|err| fail(src, offset, "wait", &err), |change| Ok(change.status()))?;
    read_result.or_else(|err| fail(src, offset, "read", &err))?;
    Ok((bytes, status))
}

/// The output of a command substitution. In a hook it ends with the time of the hook, and while it
/// comes, the ended async commands get their `SIGKILL`.
struct Output<'a> {
    pipe: File,
    group: i32,
    commands: &'a mut Commands,
}

impl Read for Output<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        loop {
            let until = self.commands.kill_due();
            match sys::await_input(self.pipe.as_fd(), Some(self.group), until) {
                Some(true) => return self.pipe.read(buf),
                Some(false) => {}
                None => return Ok(0),
            }
        }
    }
}

/// The file of `$(<file)`: a program that is one `<word` and nothing else. POSIX leaves
/// such a command unspecified.
fn lone_input(program: &Program) -> Option<&Word> {
    let [list] = program.commands.as_slice() else { return None };
    let [ListItem { and_or, asynchronous: false, .. }] = list.items.as_slice() else { return None };
    if and_or.first.negated {
        return None;
    }
    let [Command::Simple(command)] = and_or.first.commands.as_slice() else { return None };
    match command.items.as_slice() {
        [
            SimpleItem::Redirect(Redirect {
                fd: None | Some(0),
                kind: RedirectKind::File(op, word),
                ..
            }),
        ] if *op == RedirectOp::Input && and_or.rest.is_empty() => Some(word),
        _ => None,
    }
}

/// Writes the file `name` to standard output; the status of the child.
fn copy_file(src: &str, offset: usize, name: &[u8]) -> u8 {
    let copy = || {
        let mut file = File::from(sys::open_file(name, sys::Open::Read)?);
        let mut buf = [0; 8192];
        loop {
            match file.read(&mut buf)? {
                0 => return Ok(()),
                size => sys::write_stdout(buf.get(..size).unwrap_or_default())?,
            }
        }
    };
    copy().map_or_else(
        |err: io::Error| {
            let shown = String::from_utf8_lossy(name);
            report(src, offset, format_args!("{shown}: {}", sys::error_text(&err)));
            1
        },
        |()| 0,
    )
}

/// Runs `body` in a child that has the pipe end `end` at the number `target`, and that closes the
/// other end `other`.
fn start(
    sh: &mut Shell,
    src: &str,
    offset: usize,
    (end, target): (OwnedFd, RawFd),
    other: RawFd,
    body: impl FnOnce(&mut Shell) -> Exec,
) -> io::Result<sys::Child> {
    sys::spawn(None, || {
        sys::close(other);
        if let Err(err) = sys::move_fd(end, target) {
            report(src, offset, format_args!("pipe: {}", sys::error_text(&err)));
            return 2;
        }
        trap::in_child(sh, body)
    })
}

/// What the child of a substitution runs: the text `again`, the copy of the file `file`, or
/// `program`.
fn substituted(
    sh: &mut Shell,
    src: &str,
    offset: usize,
    (program, again, file): (&Program, Option<&str>, Option<&[u8]>),
) -> Exec {
    if let Some(text) = again {
        return run_text(sh, text.to_owned());
    }
    if let Some(name) = file {
        return Ok(copy_file(src, offset, name));
    }
    // One simple command is replaced by its program, so that its `$PPID` is the shell.
    sh.exec_last = matches!(program.commands.as_slice(), [list] if is_lone_list(list));
    program.commands.iter().try_fold(0, |_, list| run_list(sh, src, list))
}

/// Starts `program` in a child and gives the name of a pipe from it (`Input`) or to it. The shell
/// closes its end when the command that has the name ends.
pub(crate) fn process(
    sh: &mut Shell,
    src: &str,
    offset: usize,
    op: RedirectOp,
    program: (&Program, Option<&str>),
) -> Result<Vec<u8>, Flow> {
    deeper(sh, src, offset, None).and(enough_stack())?;
    if policy::deny(&sh.options, "process substitution") {
        return Err(Flow::Fatal(2));
    }
    if sh.options.posix {
        report(src, offset, "process substitution is off in posix mode");
        return Err(Flow::Fatal(2));
    }
    let (read, write) = sys::pipe().or_else(|err| fail(src, offset, "pipe", &err))?;
    let (own, end) = if op == RedirectOp::Input { (read, (write, 1)) } else { (write, (read, 0)) };
    let copy = redir::copy_above(own.as_raw_fd(), &sh.redirect_fds);
    let copy = copy.or_else(|err| fail(src, offset, "pipe", &err))?;
    drop(own);
    let fd = copy.as_raw_fd();
    let started = start(sh, src, offset, end, fd, |sh| {
        substituted(sh, src, offset, (program.0, program.1, None))
    });
    let child = started.or_else(|err| fork_failed(sh, src, offset, &err))?;
    sh.process_pids.push(child.id());
    sh.last_bg = Some(child.id());
    // Not close-on-exec, so that the command can open the name.
    sys::move_fd(copy, fd).or_else(|err| fail(src, offset, "pipe", &err))?;
    sh.process_fds.push(fd);
    Ok(format!("/dev/fd/{fd}").into_bytes())
}

/// The output of `code`, which runs in a child with a process group of its own (none with
/// `--timeout`). A SIGINT that the shell has not handled kills the group, also the processes that
/// ignore it, and ends the wait.
pub(crate) fn helper(sh: &mut Shell, code: String) -> io::Result<Vec<u8>> {
    if policy::deny(&sh.options, "a command string") {
        return Ok(Vec::new());
    }
    let (read, write) = sys::pipe()?;
    let read_raw = read.as_raw_fd();
    // With `--timeout` the child stays in the group of the run, which the end of the run reaches.
    let group = RUN_END.get().is_none().then_some(Group { id: 0, tty: None });
    let child = sys::spawn(group, || {
        sys::close(read_raw);
        if sys::move_fd(write, 1).is_err() {
            return 2;
        }
        trap::in_child(sh, |sh| run_text(sh, code))
    })?;
    let mut read = Some(File::from(read));
    let mut bytes = Vec::new();
    loop {
        if sys::is_pending(sys::SIGINT) || sys::time_over() {
            // The group can be gone: then there is only the child to reap.
            drop(sys::kill_group(child.id(), sys::SIGKILL));
            let _status = sys::wait(&child)?;
            return Ok(bytes);
        }
        let Some(pipe) = &mut read else {
            if !matches!(sys::wait_pid(child.id(), false, false), Waited::Running) {
                return Ok(bytes);
            }
            let _ = poll(&mut [], PollTimeout::from(1_u8));
            continue;
        };
        let mut fds = [PollFd::new(pipe.as_fd(), PollFlags::POLLIN)];
        // A signal that comes just before the wait does not end it: the next round sees it.
        if poll(&mut fds, PollTimeout::from(20_u8)).is_ok_and(|ready| ready > 0) {
            let mut buf = [0; 4096];
            let size = pipe.read(&mut buf)?;
            bytes.extend_from_slice(buf.get(..size).unwrap_or_default());
            if size == 0 {
                read = None;
            }
        }
    }
}

fn fail<T>(src: &str, offset: usize, what: &str, err: &io::Error) -> Result<T, Flow> {
    fatal(src, offset, format_args!("{what}: {}", sys::error_text(err)))
}
