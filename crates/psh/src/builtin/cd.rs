//! `cd` and `pwd` (XCU 3, `cd` and `pwd`).

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use super::{options, write_out};
use crate::lua;
use crate::shell::{Shell, report};
use crate::sys;

/// `cd [-L|-P] [dir]`: changes the folder and sets `PWD` and `OLDPWD`. `-` is `OLDPWD`. A `dir`
/// that does not start with `/`, `.` or `..` is searched in the folders of `CDPATH` first.
pub(super) fn cd(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    let Some((letters, operands)) = options(src, offset, "cd", args, b"LPe") else {
        return 2;
    };
    let var = |name: &[u8]| sh.var(name).unwrap_or_default().to_vec();
    let mut dest = operands.first().cloned().unwrap_or_else(|| var(b"HOME"));
    let print_new = dest == b"-";
    if print_new {
        dest = var(b"OLDPWD");
    }
    // An empty operand is an error (XCU `cd`, POSIX.1-2024); an empty `HOME` or `OLDPWD` is not.
    if operands.first().is_some_and(Vec::is_empty) {
        report(src, offset, "cd: can't cd to ");
        return 1;
    }
    if dest.is_empty() {
        dest = b".".to_vec();
    }
    let rooted = dest.starts_with(b"/")
        || [&b"."[..], b"..", b"./", b"../"]
            .iter()
            .any(|dot| dest.starts_with(dot) && (dest.len() == dot.len() || dot.ends_with(b"/")));
    let mut candidates = Vec::new();
    if let Some(cdpath) = sh.var(b"CDPATH").filter(|_| !rooted) {
        for dir in cdpath.split(|&b| b == b':') {
            candidates.push(if dir.is_empty() {
                (dest.clone(), false)
            } else {
                ([dir, b"/", &dest].concat(), true)
            });
        }
    }
    candidates.push((dest.clone(), false));
    // PWD is the logical folder, and after a link it differs from the physical one.
    let before = sh.var(b"PWD").filter(|pwd| pwd.starts_with(b"/")).map(<[u8]>::to_vec);
    let before = before.or_else(sys::cwd).unwrap_or_default();
    let physical = letters.last() == Some(&b'P');
    let entered = candidates.into_iter().find_map(|(path, from_cdpath)| {
        // With -L dash goes to the logical path, which can differ from the path that `..` gives
        // after a link.
        let target = if physical { Some(path) } else { logical(&before, &path) }?;
        let folder = Path::new(OsStr::from_bytes(&target));
        sys::chdir(folder).then_some((target, from_cdpath))
    });
    let Some((target, from_cdpath)) = entered else {
        report(src, offset, format_args!("cd: can't cd to {}", String::from_utf8_lossy(&dest)));
        return 2;
    };
    let new = if physical { sys::cwd().unwrap_or(target) } else { target };
    let status = if print_new || from_cdpath {
        write_out(src, offset, "cd", &[&new[..], b"\n"].concat())
    } else {
        0
    };
    // A read-only `PWD` or `OLDPWD` makes `cd` fail (XBD 8.1).
    let mut status = status;
    for (name, value) in [(&b"OLDPWD"[..], before), (b"PWD", new)] {
        if !set_exported(sh, name, value) {
            report(
                src,
                offset,
                format_args!("cd: {}: is read only", String::from_utf8_lossy(name)),
            );
            status = 1;
        }
    }
    let (old, new) = (sh.var(b"OLDPWD"), sh.var(b"PWD"));
    let dirs = (
        String::from_utf8_lossy(old.unwrap_or_default()).into_owned(),
        String::from_utf8_lossy(new.unwrap_or_default()).into_owned(),
    );
    // An `os.exit` of the hook has no way to reach the caller of a built-in.
    let _ = lua::fire(sh, "cd", dirs);
    status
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
fn logical(pwd: &[u8], dest: &[u8]) -> Option<Vec<u8>> {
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
    write_out(src, offset, "pwd", &path)
}

#[cfg(test)]
mod tests;
