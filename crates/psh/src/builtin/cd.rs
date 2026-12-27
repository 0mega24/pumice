//! `cd` and `pwd` (XCU 3, `cd` and `pwd`).

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use super::{dirstack, options, write_out};
use crate::bytes::lines_for;
use crate::shell::{Exec, Shell, report};
use crate::{hooks, lua, policy, sys};

/// How `go` changes the folder: for which command, with which letter and which status on failure.
#[derive(Clone, Copy)]
pub(super) struct Go {
    pub(super) name: &'static str,
    pub(super) fail: u8,
    pub(super) physical: bool,
    pub(super) print_new: bool,
}

/// The logical current folder: `PWD` when it is a path, else the one that `getcwd` gives.
pub(super) fn current(sh: &Shell) -> Vec<u8> {
    let pwd = sh.var(b"PWD").filter(|pwd| pwd.starts_with(b"/")).map(<[u8]>::to_vec);
    pwd.or_else(sys::cwd).unwrap_or_default()
}

/// `cd [-L|-P] [dir]`: changes the folder and sets `PWD` and `OLDPWD`. `-` is `OLDPWD`. A `dir`
/// that does not start with `/`, `.` or `..` is searched in the folders of `CDPATH` first. `-N` and
/// `+N` are entries of the directory stack; `~N` that no folder has as a name is one too. `-q` runs no
/// hook of `chpwd` (zsh).
pub(super) fn cd(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> Exec {
    if let Some(index) = dirstack::entry_arg(sh, args, true) {
        return dirstack::cd_entry(sh, src, offset, index, args);
    }
    let known: &[u8] = if sh.options.posix { b"LPe" } else { b"LPeq" };
    let Some((letters, operands)) = options(src, offset, "cd", args, known) else {
        return Ok(2);
    };
    let var = |name: &[u8]| sh.var(name).unwrap_or_default().to_vec();
    let operand = operands.first().map(|operand| dirstack::tilde_operand(sh, operand.clone()));
    let mut dest = operand.unwrap_or_else(|| var(b"HOME"));
    let print_new = dest == b"-";
    if print_new {
        dest = var(b"OLDPWD");
    }
    // An empty operand is an error (XCU `cd`, POSIX.1-2024); an empty `HOME` or `OLDPWD` is not.
    if operands.first().is_some_and(Vec::is_empty) {
        report(src, offset, "cd: can't cd to ");
        return Ok(1);
    }
    if dest.is_empty() {
        dest = b".".to_vec();
    }
    let physical = letters.iter().rfind(|letter| b"LP".contains(letter)) == Some(&b'P');
    let go_args = Go { name: "cd", fail: 2, physical, print_new };
    let autopushd = sh.options.autopushd && !sh.options.posix;
    let quiet = sh.no_chpwd;
    sh.no_chpwd |= letters.contains(&b'q');
    let result = go(sh, src, offset, &dest, go_args, |sh, old| {
        if autopushd && current(sh) != old {
            dirstack::push_dir(sh, old);
        }
    });
    sh.no_chpwd = quiet;
    result
}

/// Changes the folder to `dest`, as `cd` does it: `CDPATH`, `PWD`, `OLDPWD`, the `cd` hook and the
/// errors have one source. `commit` gets the old folder and runs, before the hook, only when the
/// whole change worked, so a failure leaves the directory stack as it was.
pub(super) fn go(
    sh: &mut Shell,
    src: &str,
    offset: usize,
    dest: &[u8],
    Go { name, fail, physical, print_new }: Go,
    commit: impl FnOnce(&mut Shell, Vec<u8>),
) -> Exec {
    let candidates = candidates(sh, dest);
    // PWD is the logical folder, and after a link it differs from the physical one.
    let before = current(sh);
    let entered = candidates.into_iter().find_map(|(path, from_cdpath)| {
        // With -L dash goes to the logical path, which can differ from the path that `..` gives
        // after a link.
        let target = if physical { Some(path) } else { logical(&before, &path) }?;
        let folder = Path::new(OsStr::from_bytes(&target));
        // A closed folder ends the search: `CDPATH` does not go on to another one.
        let closed = policy::is_closed(sh, folder);
        (closed || sys::chdir(folder)).then_some((target, from_cdpath, closed))
    });
    if let Some((_, _, true)) = entered {
        let what = format!("{name} to {}", String::from_utf8_lossy(dest));
        policy::forbid_folder(sh, src, offset, &what);
        return Ok(1);
    }
    let Some((target, from_cdpath, _)) = entered else {
        report(src, offset, format_args!("{name}: can't cd to {}", String::from_utf8_lossy(dest)));
        return Ok(fail);
    };
    let new = if physical { sys::cwd().unwrap_or(target) } else { target };
    let status = if print_new || from_cdpath {
        write_out(src, offset, name, &lines_for(1, &[&new[..], b"\n"].concat()))
    } else {
        0
    };
    sh.cwd.clone_from(&new);
    let old = before.clone();
    // A read-only `PWD` or `OLDPWD` makes `cd` fail (XBD 8.1).
    let (mut status, mut worked) = (status, true);
    for (var, value) in [(&b"OLDPWD"[..], before), (b"PWD", new)] {
        if !set_exported(sh, var, value) {
            let var = String::from_utf8_lossy(var);
            report(src, offset, format_args!("{name}: {var}: is read only"));
            (status, worked) = (1, false);
        }
    }
    if worked {
        commit(sh, old);
    }
    let (was, now) = (sh.var(b"OLDPWD"), sh.var(b"PWD"));
    let dirs = (
        String::from_utf8_lossy(was.unwrap_or_default()).into_owned(),
        String::from_utf8_lossy(now.unwrap_or_default()).into_owned(),
    );
    lua::fire(sh, "cd", dirs)?;
    if !std::mem::replace(&mut sh.no_chpwd, true) {
        let ran = hooks::run(sh, "chpwd", &[]);
        sh.no_chpwd = false;
        ran?;
    }
    Ok(status)
}

/// The paths that `cd dest` tries in order, each with whether it came from `CDPATH`.
pub(crate) fn candidates(sh: &Shell, dest: &[u8]) -> Vec<(Vec<u8>, bool)> {
    let rooted = dest.starts_with(b"/")
        || [&b"."[..], b"..", b"./", b"../"]
            .iter()
            .any(|dot| dest.starts_with(dot) && (dest.len() == dot.len() || dot.ends_with(b"/")));
    let mut candidates = Vec::new();
    if let Some(cdpath) = sh.var(b"CDPATH").filter(|_| !rooted) {
        for dir in cdpath.split(|&b| b == b':') {
            candidates.push(if dir.is_empty() {
                (dest.to_vec(), false)
            } else {
                ([dir, b"/", dest].concat(), true)
            });
        }
    }
    candidates.push((dest.to_vec(), false));
    candidates
}

/// Sets and exports `name`. False when the variable is read only.
fn set_exported(sh: &mut Shell, name: &[u8], value: Vec<u8>) -> bool {
    if sh.set_var(name, value).is_err() {
        return false;
    }
    if let Some(var) = sh.vars.get_mut(name) {
        var.exported = true;
    }
    true
}

/// The path of `dest` from the folder `pwd`, with no `.` part, no empty part and no `dir/..`
/// part. A component of `dest` before a `..` must be a folder, else `None` (XCU `cd`, step 8).
pub(crate) fn logical(pwd: &[u8], dest: &[u8]) -> Option<Vec<u8>> {
    let start: &[u8] = if dest.starts_with(b"/") { b"" } else { pwd };
    let mut parts: Vec<&[u8]> = Vec::new();
    let mut base = 0;
    for (from_dest, text) in [(false, start), (true, dest)] {
        for part in text.split(|&b| b == b'/') {
            match part {
                b"" | b"." => {}
                b".." => {
                    if from_dest && parts.len() > base && !is_folder(&parts) {
                        return None;
                    }
                    parts.pop();
                    base = base.min(parts.len());
                }
                _ => parts.push(part),
            }
        }
        base = parts.len();
    }
    let mut path = parts.iter().flat_map(|part| [&b"/"[..], part]).collect::<Vec<_>>().concat();
    if path.is_empty() {
        path.push(b'/');
    }
    Some(path)
}

fn is_folder(parts: &[&[u8]]) -> bool {
    let path = parts.iter().flat_map(|part| [&b"/"[..], part]).collect::<Vec<_>>().concat();
    Path::new(OsStr::from_bytes(&path)).is_dir()
}

/// `pwd [-L|-P]`: writes `PWD` when it names the folder (`-L`, the default), else the path from
/// `getcwd`.
pub(super) fn pwd(sh: &Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    let Some((letters, _)) = options(src, offset, "pwd", args, b"LP") else {
        return 2;
    };
    let kept = sh.var(b"PWD").filter(|pwd| letters.last() != Some(&b'P') && sys::is_cwd(pwd));
    let Some(mut path) = kept.map(<[u8]>::to_vec).or_else(sys::cwd) else {
        report(src, offset, "pwd: getcwd() failed");
        return 1;
    };
    path.push(b'\n');
    write_out(src, offset, "pwd", &lines_for(1, &path))
}

#[cfg(test)]
mod tests;
