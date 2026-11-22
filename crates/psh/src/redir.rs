//! Redirections and here documents (XCU 2.7).

use std::ffi::OsStr;
use std::io::{self, Seek, SeekFrom, Write};
use std::os::fd::{AsRawFd, OwnedFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use psh_syntax::{Redirect, RedirectKind, RedirectOp};

use crate::expand::{expand_body, expand_single};
use crate::shell::{Exec, Flow, Shell, report};
use crate::sys::{self, Open};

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

/// A redirection with its word expanded: the file name, or the body of a here-document.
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
    redirects
        .iter()
        .map(|&redirect| {
            let bytes = match &redirect.kind {
                RedirectKind::HereDoc(doc) => expand_body(sh, src, &doc.body)?,
                RedirectKind::File(_, word) => expand_single(sh, src, word)?.into_bytes(),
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
        let mut min = SAVE_BASE;
        let copy = loop {
            match sys::dup_above(target, min) {
                // A copy on a number that a later redirection uses would be overwritten.
                Ok(copy) if self.targets.contains(&copy.as_raw_fd()) => {
                    min = copy.as_raw_fd().saturating_add(1);
                }
                Ok(copy) => break Some(copy),
                Err(err) if sys::is_bad_fd(&err) => break None,
                Err(err) if min > SAVE_LOW && sys::is_invalid(&err) => min = SAVE_LOW,
                Err(err) => {
                    report(src, offset, format_args!("{}", sys::error_text(&err)));
                    return Err(Failure);
                }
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
    for redirect in redirects {
        perform(sh, src, redirect, None).map_err(|Failure| failed(special))?;
    }
    Ok(())
}

/// Performs `redirects`, runs `body`, and puts the descriptors back.
pub(crate) fn with_saved(
    sh: &mut Shell,
    src: &str,
    redirects: &[Expanded<'_>],
    special: bool,
    body: impl FnOnce(&mut Shell) -> Exec,
) -> Exec {
    let mut saver = Saver {
        targets: redirects.iter().filter_map(|r| target(r.redirect).ok()).collect(),
        saved: Vec::new(),
    };
    let performed =
        redirects.iter().try_for_each(|redirect| perform(sh, src, redirect, Some(&mut saver)));
    let result = if performed.is_err() {
        failed(special)
    } else {
        let outer = sh.saved_fds.len();
        sh.saved_fds.extend(
            saver.saved.iter().filter_map(|(_, copy)| copy.as_ref().map(AsRawFd::as_raw_fd)),
        );
        let result = body(sh);
        sh.saved_fds.truncate(outer);
        result
    };
    saver.restore();
    result
}

/// The descriptor that `redirect` changes.
fn target(redirect: &Redirect) -> Result<RawFd, ()> {
    match redirect.fd {
        Some(n) => RawFd::try_from(n).map_err(drop),
        None => Ok(match &redirect.kind {
            RedirectKind::File(
                RedirectOp::Output
                | RedirectOp::Append
                | RedirectOp::Clobber
                | RedirectOp::DupOutput,
                _,
            ) => 1,
            RedirectKind::File(..) | RedirectKind::HereDoc(_) => 0,
        }),
    }
}

/// Performs one redirection. With a `saver`, the descriptor is saved first, before an open can
/// take its number.
/// A saved copy is not a descriptor that the script can name, as a target or as a source.
fn perform(
    sh: &mut Shell,
    src: &str,
    expanded: &Expanded<'_>,
    saver: Option<&mut Saver>,
) -> Result<(), Failure> {
    let redirect = expanded.redirect;
    let offset = redirect.span.start;
    let fd = match target(redirect) {
        Ok(fd) if !held(sh, fd, saver.as_deref()) => fd,
        _ => {
            report(src, offset, format_args!("bad fd number"));
            return Err(Failure);
        }
    };
    match &redirect.kind {
        RedirectKind::HereDoc(_) => {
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
                        && held(sh, from, saver.as_deref())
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
                            sys::close(fd);
                            Ok(())
                        }
                    }
                }
                RedirectOp::Input
                | RedirectOp::Output
                | RedirectOp::Append
                | RedirectOp::Clobber
                | RedirectOp::ReadWrite => {
                    save(saver, src, offset, fd)?;
                    open_target(sh.options.noclobber, *op, name)
                        .and_then(|file| sys::move_fd(file, fd))
                }
            };
            place(src, offset, &shown, result)
        }
    }
}

/// True when `fd` is a saved copy, of this command (`copies`) or of a command around it.
fn held(sh: &Shell, fd: RawFd, copies: Option<&Saver>) -> bool {
    sh.saved_fds.contains(&fd) || copies.is_some_and(|copies| copies.holds(fd))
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
        RedirectOp::Append => sys::open_file(name, Open::Append),
        RedirectOp::Output if noclobber => {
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
        RedirectOp::Clobber | RedirectOp::Output => sys::open_file(name, Open::Truncate),
    }
}

/// A file that holds `body`, read from its start. A pipe would block a writer that has more than
/// the pipe holds, and the shell is the only writer.
fn here_file(body: &[u8]) -> io::Result<OwnedFd> {
    let mut file = sys::tmpfile()?;
    file.write_all(body)?;
    let _start = file.seek(SeekFrom::Start(0))?;
    Ok(file.into())
}
