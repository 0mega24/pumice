//! Redirections and here documents (XCU 2.7).

use std::ffi::OsStr;
use std::io::{self, Seek, SeekFrom, Write};
use std::os::fd::{AsRawFd, OwnedFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use psh_syntax::{HereDoc, Redirect, RedirectKind, RedirectOp, WordPart};

use crate::expand::expand;
use crate::shell::{Exec, Flow, Shell, report, unsupported};
use crate::sys::{self, Open};

/// The lowest descriptor number for a saved copy. It is high, so that the copies do not take the
/// numbers that scripts use (XCU 2.7 promises only 0 to 9; scripts often use 10 to 99).
const SAVE_BASE: RawFd = 100;

/// The lowest number for a saved copy when the descriptor limit is below `SAVE_BASE`.
const SAVE_LOW: RawFd = 10;

/// Why a redirection stopped.
enum Failure {
    /// The redirection failed; the message is written.
    Error,

    /// The shell must change its control flow.
    Flow(Flow),
}

impl Failure {
    /// The result of the command. A failed redirection ends the shell for a special built-in
    /// (XCU 2.8.1); else the command does not run and has status 2.
    const fn into_exec(self, special: bool) -> Exec {
        match self {
            Self::Error if special => Err(Flow::Exit(2)),
            Self::Error => Ok(2),
            Self::Flow(flow) => Err(flow),
        }
    }
}

/// The descriptors that a command changes: the number and the saved copy, `None` when the number
/// was closed before.
struct Saver {
    /// Every number that a redirection of the command targets.
    targets: Vec<RawFd>,

    /// The copies, in the order of the saves.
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
                Ok(copy) if self.targets.contains(&raw(&copy)) => {
                    min = raw(&copy).saturating_add(1);
                }
                Ok(copy) => break Some(copy),
                Err(err) if sys::is_bad_fd(&err) => break None,
                Err(err) if min > SAVE_LOW && sys::is_invalid(&err) => min = SAVE_LOW,
                Err(err) => {
                    report(src, offset, format_args!("{}", sys::error_text(&err)));
                    return Err(Failure::Error);
                }
            }
        };
        self.saved.push((target, copy));
        Ok(())
    }

    /// True when `fd` is one of the saved copies.
    fn holds(&self, fd: RawFd) -> bool {
        self.saved
            .iter()
            .any(|(_, copy)| copy.as_ref().is_some_and(|copy| raw(copy) == fd))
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

fn raw(fd: &OwnedFd) -> RawFd {
    fd.as_raw_fd()
}

/// Performs `redirects` in the current process and keeps them: for a child, and for `exec`.
/// The error is the result that the caller gives.
pub(crate) fn apply(
    sh: &Shell,
    src: &str,
    redirects: &[&Redirect],
    special: bool,
) -> Result<(), Exec> {
    for redirect in redirects {
        perform(sh, src, redirect, None).map_err(|f| f.into_exec(special))?;
    }
    Ok(())
}

/// Performs `redirects`, runs `body`, and puts the descriptors back.
pub(crate) fn with_saved(
    sh: &mut Shell,
    src: &str,
    redirects: &[&Redirect],
    special: bool,
    body: impl FnOnce(&mut Shell) -> Exec,
) -> Exec {
    let mut saver = Saver {
        targets: redirects.iter().filter_map(|r| target(r).ok()).collect(),
        saved: Vec::new(),
    };
    let mut failure = None;
    for redirect in redirects {
        if let Err(f) = perform(sh, src, redirect, Some(&mut saver)) {
            failure = Some(f);
            break;
        }
    }
    let result = if let Some(f) = failure {
        f.into_exec(special)
    } else {
        let outer = sh.saved_fds.len();
        sh.saved_fds.extend(
            saver
                .saved
                .iter()
                .filter_map(|(_, copy)| copy.as_ref().map(raw)),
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
    sh: &Shell,
    src: &str,
    redirect: &Redirect,
    saver: Option<&mut Saver>,
) -> Result<(), Failure> {
    let offset = redirect.span.start;
    let held = |fd: RawFd, copies: Option<&Saver>| {
        sh.saved_fds.contains(&fd) || copies.is_some_and(|copies| copies.holds(fd))
    };
    let fd = match target(redirect) {
        Ok(fd) if !held(fd, saver.as_deref()) => fd,
        _ => {
            report(src, offset, format_args!("bad fd number"));
            return Err(Failure::Error);
        }
    };
    match &redirect.kind {
        RedirectKind::HereDoc(doc) => {
            let body = here_body(src, doc)?;
            save(saver, src, offset, fd)?;
            let file = here_file(&body);
            place(
                src,
                offset,
                "here-document",
                file.and_then(|file| sys::move_fd(file, fd)),
            )
        }
        RedirectKind::File(op, word) => {
            let name = match expand(word) {
                Ok(field) => field.into_bytes(),
                Err(e) => return Err(Failure::Flow(flow(unsupported(src, e.offset, e.feature)))),
            };
            let shown = String::from_utf8_lossy(&name).into_owned();
            let result = match op {
                RedirectOp::DupInput | RedirectOp::DupOutput => {
                    let Some(from) = dup_source(&name) else {
                        report(src, offset, format_args!("{shown}: bad fd number"));
                        return Err(Failure::Error);
                    };
                    // After the save, so that a source on the number of the new copy is refused.
                    let mut saver = saver;
                    save(saver.as_deref_mut(), src, offset, fd)?;
                    if let DupSource::Fd(from) = from
                        && held(from, saver.as_deref())
                    {
                        report(src, offset, format_args!("{shown}: bad fd number"));
                        return Err(Failure::Error);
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
                    open_target(sh.options.noclobber, *op, &name)
                        .and_then(|file| sys::move_fd(file, fd))
                }
            };
            place(src, offset, &shown, result)
        }
    }
}

fn save(saver: Option<&mut Saver>, src: &str, offset: usize, fd: RawFd) -> Result<(), Failure> {
    saver.map_or(Ok(()), |saver| saver.save(src, offset, fd))
}

/// The source of a duplication.
enum DupSource {
    /// `-`: close the descriptor.
    Close,

    /// A descriptor number.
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
    std::str::from_utf8(word)
        .ok()?
        .parse()
        .ok()
        .map(DupSource::Fd)
}

/// The exit that `unsupported` asks for.
const fn flow(exec: Exec) -> Flow {
    match exec {
        Err(flow) => flow,
        Ok(status) => Flow::Exit(status),
    }
}

/// Reports a failed step.
fn place(src: &str, offset: usize, what: &str, result: io::Result<()>) -> Result<(), Failure> {
    result.map_err(|err| {
        report(
            src,
            offset,
            format_args!("{what}: {}", sys::error_text(&err)),
        );
        Failure::Error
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

/// The text of a here-document.
fn here_body(src: &str, doc: &HereDoc) -> Result<Vec<u8>, Failure> {
    let mut body = Vec::new();
    for part in &doc.body {
        let (offset, feature) = match part {
            WordPart::Literal(_, text) => {
                body.extend_from_slice(text.as_bytes());
                continue;
            }
            WordPart::Escaped(_, c) => {
                body.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
                continue;
            }
            WordPart::Parameter(p) => (p.span.start, "parameter expansion"),
            WordPart::CommandSubstitution(span, _) => (span.start, "command substitution"),
            WordPart::Backquoted(b) => (b.span.start, "command substitution"),
            WordPart::Arithmetic(span, _) => (span.start, "arithmetic expansion"),
            WordPart::SingleQuoted(span, _)
            | WordPart::DollarSingleQuoted(span, _)
            | WordPart::DoubleQuoted(span, _) => (span.start, "quote in here-document"),
        };
        return Err(Failure::Flow(flow(unsupported(src, offset, feature))));
    }
    Ok(body)
}

/// A file that holds `body`, read from its start. A pipe would block a writer that has more than
/// the pipe holds, and the shell is the only writer.
fn here_file(body: &[u8]) -> io::Result<OwnedFd> {
    let mut file = sys::tmpfile()?;
    file.write_all(body)?;
    let _start = file.seek(SeekFrom::Start(0))?;
    Ok(file.into())
}
