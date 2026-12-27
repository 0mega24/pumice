//! Redirections and here documents (XCU 2.7).

use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::fd::{AsRawFd, OwnedFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use psh_syntax::{Redirect, RedirectKind, RedirectOp, SimpleItem};

use crate::builtin::test::operand;
use crate::exec;
use crate::expand::{expand_body, expand_single};
use crate::shell::{Exec, Flow, Shell, report_ending};
use crate::sys::{self, Open};
use crate::{guard, policy};
use std::sync::atomic::{AtomicBool, Ordering};

/// True while the redirections of a special built-in run: a failure then ends the shell, and its
/// JSON error line says so.
static ENDING: AtomicBool = AtomicBool::new(false);

/// Writes the error of a redirection.
fn report(src: &str, offset: usize, message: impl std::fmt::Display) {
    let status = if ENDING.load(Ordering::Relaxed) { 2 } else { 0 };
    report_ending(src, offset, status, message);
}

/// The lowest descriptor number for a saved copy. It is high, so that the copies do not take the
/// numbers that scripts use (XCU 2.7 promises only 0 to 9; scripts often use 10 to 99).
const SAVE_BASE: RawFd = 100;

/// The lowest number for a saved copy when the descriptor limit is below `SAVE_BASE`.
const SAVE_LOW: RawFd = 10;

/// A redirection that failed; the message is written.
struct Failure;

/// The result of a command whose redirection failed. A failed redirection ends the shell for a
/// special built-in (XCU 2.8.1); else the command does not run and has status 2.
const fn failed(special: bool) -> Exec {
    if special { Err(Flow::Error(2)) } else { Ok(2) }
}

/// A redirection with its word expanded: the file name, or the body of a here-document or
/// here-string.
pub(crate) struct Expanded<'a> {
    redirect: &'a Redirect,
    bytes: Vec<u8>,
}

/// Expands the words of `redirects`, in order, all before the first one is performed, as dash
/// does. A command that forks does this in the shell, so that an expansion with a side effect
/// acts once and in the shell.
pub(crate) fn expand<'a>(
    sh: &mut Shell,
    src: &str,
    redirects: &[&'a Redirect],
) -> Result<Vec<Expanded<'a>>, Flow> {
    sh.redirect_fds = redirects.iter().filter_map(|redirect| target(redirect).ok()).collect();
    redirects
        .iter()
        .map(|&redirect| {
            let bytes = match &redirect.kind {
                RedirectKind::HereDoc(doc) => expand_body(sh, src, &doc.body)?,
                RedirectKind::File(_, word) => expand_single(sh, src, word)?.into_bytes(),
                RedirectKind::HereString(_) if sh.options.posix => {
                    report(src, redirect.span.start, "`<<<` is off in posix mode");
                    return Err(Flow::Fatal(2));
                }
                RedirectKind::HereString(word) => {
                    [operand(sh, src, word)?.into_bytes(), b"\n".to_vec()].concat()
                }
            };
            Ok(Expanded { redirect, bytes })
        })
        .collect()
}

/// The descriptors that a command changes: the number and the saved copy, `None` when the number
/// was closed before. `targets` has every number that a redirection of the command targets.
struct Saver {
    targets: Vec<RawFd>,
    saved: Vec<(RawFd, Option<OwnedFd>)>,
}

impl Saver {
    /// Saves `target`, unless the command saved it before.
    fn save(&mut self, src: &str, offset: usize, target: RawFd) -> Result<(), Failure> {
        if self.saved.iter().any(|(saved, _)| *saved == target) {
            return Ok(());
        }
        let copy = match copy_above(target, &self.targets) {
            Ok(copy) => Some(copy),
            Err(err) if sys::is_bad_fd(&err) => None,
            Err(err) => {
                report(src, offset, format_args!("{}", sys::error_text(&err)));
                return Err(Failure);
            }
        };
        self.saved.push((target, copy));
        Ok(())
    }

    /// True when `fd` is one of the saved copies.
    fn holds(&self, fd: RawFd) -> bool {
        self.saved.iter().any(|(_, copy)| copy.as_ref().is_some_and(|copy| copy.as_raw_fd() == fd))
    }

    /// Puts every descriptor back, the last change first.
    fn restore(self) {
        for (target, copy) in self.saved.into_iter().rev() {
            match copy {
                // The copy is ours; a failure leaves nothing else to try.
                Some(copy) => drop(sys::move_fd(copy, target)),
                None => sys::close(target),
            }
        }
    }
}

/// Performs `redirects` in the current process and keeps them: for a child, and for `exec`.
/// The error is the result that the caller gives.
pub(crate) fn apply(
    sh: &mut Shell,
    src: &str,
    redirects: &[Expanded<'_>],
    special: bool,
) -> Result<(), Exec> {
    if refused(sh, src, redirects) {
        return Err(Ok(1));
    }
    ENDING.store(special, Ordering::Relaxed);
    let done = redirects.iter().try_for_each(|redirect| {
        perform(sh, src, redirect, None).map_err(|Failure| failed(special))
    });
    ENDING.store(false, Ordering::Relaxed);
    done
}

/// True when the guard or restricted mode refuses one of `redirects`: none of them is performed.
pub(crate) fn refused(sh: &Shell, src: &str, redirects: &[Expanded<'_>]) -> bool {
    redirects.iter().any(|one| {
        guard::redirect(sh, src, one.redirect, &one.bytes)
            || policy::redirect(sh, src, one.redirect, &one.bytes)
    })
}

/// Performs `redirects`, runs `body`, and puts the descriptors back.
pub(crate) fn with_saved(
    sh: &mut Shell,
    src: &str,
    redirects: &[Expanded<'_>],
    special: bool,
    body: impl FnOnce(&mut Shell) -> Exec,
) -> Exec {
    if refused(sh, src, redirects) {
        return Ok(1);
    }
    let mut saver = Saver {
        targets: redirects.iter().filter_map(|r| target(r.redirect).ok()).collect(),
        saved: Vec::new(),
    };
    let opened = policy::opened().clone();
    ENDING.store(special, Ordering::Relaxed);
    let performed =
        redirects.iter().try_for_each(|redirect| perform(sh, src, redirect, Some(&mut saver)));
    ENDING.store(false, Ordering::Relaxed);
    let moved = sh.stdout_moved;
    sh.stdout_moved |= saver.targets.contains(&1);
    let result = if performed.is_err() { failed(special) } else { holding(sh, &saver, body) };
    sh.stdout_moved = moved;
    saver.restore();
    *policy::opened() = opened;
    result
}

/// Runs `body` with `input` as descriptor 0, and puts descriptor 0 back.
pub(crate) fn with_input(
    sh: &mut Shell,
    src: &str,
    offset: usize,
    input: OwnedFd,
    body: impl FnOnce(&mut Shell) -> Exec,
) -> Exec {
    let mut saver = Saver { targets: vec![0], saved: Vec::new() };
    // When descriptor 0 is closed, `input` can have that number: it moves away before the save.
    let placed = high(input).and_then(|input| {
        saver.save(src, offset, 0).map_err(|Failure| io::Error::other("no free descriptor"))?;
        sys::move_fd(input, 0)
    });
    let result = match placed {
        Ok(()) => holding(sh, &saver, body),
        Err(err) => {
            report(src, offset, format_args!("pipe: {err}"));
            Ok(2)
        }
    };
    saver.restore();
    result
}

/// Runs `body` while the script can not name the copies of `saver`.
fn holding(sh: &mut Shell, saver: &Saver, body: impl FnOnce(&mut Shell) -> Exec) -> Exec {
    let outer = sh.saved_fds.len();
    sh.saved_fds
        .extend(saver.saved.iter().filter_map(|(_, copy)| copy.as_ref().map(AsRawFd::as_raw_fd)));
    let result = body(sh);
    sh.saved_fds.truncate(outer);
    result
}

/// Runs `body` and gives its result and what it wrote to descriptors 1 and 2. They go to files: no
/// one reads while `body` runs, so a pipe would block a large write. `input` is its input, if any.
pub(crate) fn capture(
    sh: &mut Shell,
    input: Option<File>,
    body: impl FnOnce(&mut Shell) -> Exec,
) -> io::Result<(Exec, [Vec<u8>; 2])> {
    let mut saver = Saver { targets: vec![0, 1, 2], saved: Vec::new() };
    let mut files = [high_file()?, high_file()?];
    for fd in if input.is_some() { 0..3 } else { 1..3 } {
        // Nothing has changed yet, so there is nothing to put back.
        saver.save("", 0, fd).map_err(|Failure| io::Error::other("no free descriptor"))?;
    }
    let raw = [files[0].as_raw_fd(), files[1].as_raw_fd()];
    let placed = input.map_or(Ok(()), |input| sys::move_fd(input.into(), 0));
    let placed = placed.and_then(|()| sys::dup_to(raw[0], 1));
    let placed = placed.and_then(|()| sys::dup_to(raw[1], 2));
    let result = placed.map(|()| {
        holding(sh, &saver, |sh| {
            sh.saved_fds.extend(raw);
            body(sh)
        })
    });
    saver.restore();
    let result = result?;
    let mut outputs = [Vec::new(), Vec::new()];
    for (file, output) in files.iter_mut().zip(&mut outputs) {
        file.rewind()?;
        let _size = sys::may_fail(|| file.read_to_end(output))?;
    }
    Ok((result, outputs))
}

/// A file with no name, at a descriptor number that scripts do not use.
fn high_file() -> io::Result<File> {
    Ok(high(sys::tmpfile()?.into())?.into())
}

/// Copies `fd` to a descriptor number that scripts do not use, and not to one of `targets`: a later
/// redirection would overwrite it.
pub(crate) fn copy_above(fd: RawFd, targets: &[RawFd]) -> io::Result<OwnedFd> {
    let mut min = SAVE_BASE;
    loop {
        match sys::dup_above(fd, min) {
            Ok(copy) if targets.contains(&copy.as_raw_fd()) => {
                min = copy.as_raw_fd().saturating_add(1);
            }
            Err(err) if min > SAVE_LOW && sys::is_invalid(&err) => min = SAVE_LOW,
            result => return result,
        }
    }
}

/// Moves `fd` to a descriptor number that scripts do not use.
pub(crate) fn high(fd: OwnedFd) -> io::Result<OwnedFd> {
    let copy = copy_above(fd.as_raw_fd(), &[]);
    drop(fd);
    copy
}

/// Records the numbers that the redirections change, for the process substitutions of a command.
pub(crate) fn avoid(sh: &mut Shell, items: &[SimpleItem]) {
    let number = |item: &SimpleItem| match item {
        SimpleItem::Redirect(redirect) => target(redirect).ok(),
        SimpleItem::Word(_) | SimpleItem::Assignment(_) => None,
    };
    sh.redirect_fds = items.iter().filter_map(number).collect();
}

/// The descriptor that `redirect` changes.
pub(crate) fn target(redirect: &Redirect) -> Result<RawFd, ()> {
    match redirect.fd {
        Some(n) => RawFd::try_from(n).map_err(drop),
        None => Ok(match &redirect.kind {
            RedirectKind::File(
                RedirectOp::Output
                | RedirectOp::Append
                | RedirectOp::Clobber
                | RedirectOp::DupOutput
                | RedirectOp::Both
                | RedirectOp::AppendBoth,
                _,
            ) => 1,
            RedirectKind::File(..) | RedirectKind::HereDoc(_) | RedirectKind::HereString(_) => 0,
        }),
    }
}

/// Performs one redirection. With a `saver`, the descriptor is saved first, before an open can
/// take its number.
/// A saved copy is not a descriptor that the script can name, as a target or as a source. In
/// restricted mode the script can name only what it opened, and take a number that is free.
fn perform(
    sh: &mut Shell,
    src: &str,
    expanded: &Expanded<'_>,
    saver: Option<&mut Saver>,
) -> Result<(), Failure> {
    let redirect = expanded.redirect;
    let offset = redirect.span.start;
    let fd = match target(redirect) {
        Ok(fd)
            if !(held(sh, fd, saver.as_deref())
                || policy::holds(fd) && sys::file_id(fd).is_some()) =>
        {
            fd
        }
        _ => {
            report(src, offset, format_args!("bad fd number"));
            return Err(Failure);
        }
    };
    place(src, offset, "trace", exec::free_trace(fd, &sh.redirect_fds))?;
    if saver.is_none() {
        // The number is now the script's, also after the command of a process substitution.
        sh.process_fds.iter_mut().filter(|held| **held == fd).for_each(|held| *held = -1);
    }
    let mut closed = false;
    match &redirect.kind {
        RedirectKind::HereDoc(_) | RedirectKind::HereString(_) => {
            save(saver, src, offset, fd)?;
            let file = here_file(&expanded.bytes);
            place(src, offset, "here-document", file.and_then(|file| sys::move_fd(file, fd)))
        }
        RedirectKind::File(op, _) => {
            let name = &expanded.bytes;
            let shown = String::from_utf8_lossy(name).into_owned();
            let result = match op {
                RedirectOp::DupInput | RedirectOp::DupOutput => {
                    let Some(from) = dup_source(name) else {
                        report(src, offset, format_args!("{shown}: bad fd number"));
                        return Err(Failure);
                    };
                    // After the save, so that a source on the number of the new copy is refused.
                    let mut saver = saver;
                    save(saver.as_deref_mut(), src, offset, fd)?;
                    if let DupSource::Fd(from) = from
                        && (held(sh, from, saver.as_deref())
                            || policy::holds(from)
                            || exec::is_trace(from))
                    {
                        report(src, offset, format_args!("{shown}: bad fd number"));
                        return Err(Failure);
                    }
                    if let DupSource::Fd(from) = from
                        && !sys::allows_dup(from, *op == RedirectOp::DupOutput)
                    {
                        report(
                            src,
                            offset,
                            format_args!("{shown}: file descriptor not open for that use"),
                        );
                        return Err(Failure);
                    }
                    match from {
                        DupSource::Fd(from) => sys::dup_to(from, fd),
                        DupSource::Close => {
                            closed = true;
                            sys::close(fd);
                            Ok(())
                        }
                    }
                }
                RedirectOp::Input
                | RedirectOp::Output
                | RedirectOp::Append
                | RedirectOp::Clobber
                | RedirectOp::ReadWrite
                | RedirectOp::Both
                | RedirectOp::AppendBoth => {
                    // `&>file` is `>file 2>&1`, so noclobber and the saved descriptors have one source.
                    let both = matches!(op, RedirectOp::Both | RedirectOp::AppendBoth);
                    let mut saver = saver;
                    save(saver.as_deref_mut(), src, offset, fd)?;
                    if both {
                        save(saver, src, offset, 2)?;
                    }
                    open_target(sh.options.noclobber, *op, name)
                        .and_then(|file| sys::move_fd(file, fd))
                        .and_then(|()| if both { sys::dup_to(fd, 2) } else { Ok(()) })
                }
            };
            place(src, offset, &shown, result)
        }
    }?;
    let mut opened = policy::opened();
    opened.retain(|&other| other != fd);
    opened.extend((!closed).then_some(fd));
    Ok(())
}

/// True when `fd` is a saved copy, of this command (`copies`) or of a command around it, a pipe of
/// the prompt or of a helper, a descriptor of the IPC socket, the terminal or the pipe of the editor.
fn held(sh: &Shell, fd: RawFd, copies: Option<&Saver>) -> bool {
    sh.saved_fds.contains(&fd)
        || sh.prompt.holds(fd)
        || sh.helpers.holds(fd)
        || sh.ipc.holds(fd)
        || sh.terminal.as_ref().is_some_and(|terminal| terminal.fd.as_raw_fd() == fd)
        || psh_editor::holds_fd(fd)
        || copies.is_some_and(|copies| copies.holds(fd))
}

fn save(saver: Option<&mut Saver>, src: &str, offset: usize, fd: RawFd) -> Result<(), Failure> {
    saver.map_or(Ok(()), |saver| saver.save(src, offset, fd))
}

/// The source of a duplication. `Close` is the word `-`: close the descriptor.
enum DupSource {
    Close,
    Fd(RawFd),
}

/// The source that `word` names, or `None` for a word that is neither `-` nor digits.
fn dup_source(word: &[u8]) -> Option<DupSource> {
    if word == b"-" {
        return Some(DupSource::Close);
    }
    if !word.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(word).ok()?.parse().ok().map(DupSource::Fd)
}

/// Reports a failed step.
fn place(src: &str, offset: usize, what: &str, result: io::Result<()>) -> Result<(), Failure> {
    result.map_err(|err| {
        report(src, offset, format_args!("{what}: {}", sys::error_text(&err)));
        Failure
    })
}

/// Opens the file of the operator `op`.
fn open_target(noclobber: bool, op: RedirectOp, name: &[u8]) -> io::Result<OwnedFd> {
    match op {
        RedirectOp::Input | RedirectOp::DupInput | RedirectOp::DupOutput => {
            sys::open_file(name, Open::Read)
        }
        RedirectOp::ReadWrite => sys::open_file(name, Open::ReadWrite),
        RedirectOp::Append | RedirectOp::AppendBoth => sys::open_file(name, Open::Append),
        RedirectOp::Output | RedirectOp::Both if noclobber => {
            // Creating the file with O_EXCL leaves no gap between the test and the create.
            match sys::open_file(name, Open::Exclusive) {
                Err(err)
                    if err.kind() == io::ErrorKind::AlreadyExists
                        && !sys::is_regular(Path::new(OsStr::from_bytes(name))) =>
                {
                    sys::open_file(name, Open::Existing)
                }
                other => other,
            }
        }
        RedirectOp::Clobber | RedirectOp::Output | RedirectOp::Both => {
            sys::open_file(name, Open::Truncate)
        }
    }
}

/// A file that holds `body`, read from its start. A pipe would block a writer that has more than
/// the pipe holds, and the shell is the only writer.
pub(crate) fn here_file(body: &[u8]) -> io::Result<OwnedFd> {
    let mut file = sys::tmpfile()?;
    file.write_all(body)?;
    let _start = file.seek(SeekFrom::Start(0))?;
    Ok(file.into())
}
