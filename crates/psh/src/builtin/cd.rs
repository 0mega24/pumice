//! `cd` and `pwd` (XCU 3, `cd` and `pwd`).

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use super::{options, write_out};
use crate::shell::{Shell, report};
use crate::sys;

/// `cd [-L|-P] [dir]`: changes the folder and sets `PWD` and `OLDPWD`. `-` is `OLDPWD`. A `dir`
/// that does not start with `/`, `.` or `..` is searched in the folders of `CDPATH` first.
pub(super) fn cd(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    let Some((letters, operands)) = options(src, offset, "cd", args, b"LP") else {
        return 2;
    };
    let var = |name: &[u8]| sh.var(name).unwrap_or_default().to_vec();
    let mut dest = operands.first().cloned().unwrap_or_else(|| var(b"HOME"));
    let print_new = dest == b"-";
    if print_new {
        dest = var(b"OLDPWD");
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
        let target = if physical { path } else { logical(&before, &path) };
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
    set_exported(sh, b"OLDPWD", before);
    set_exported(sh, b"PWD", new);
    status
}

fn set_exported(sh: &mut Shell, name: &[u8], value: Vec<u8>) {
    // A read-only variable keeps its value, as in dash.
    if sh.set_var(name, value).is_ok()
        && let Some(var) = sh.vars.get_mut(name)
    {
        var.exported = true;
    }
}

/// The path of `dest` from the folder `pwd`, with no `.` part, no empty part and no `dir/..`
/// part, and with no check of links (XCU `cd`, step 8).
fn logical(pwd: &[u8], dest: &[u8]) -> Vec<u8> {
    let start: &[u8] = if dest.starts_with(b"/") { b"" } else { pwd };
    let mut parts = Vec::new();
    for part in start.split(|&b| b == b'/').chain(dest.split(|&b| b == b'/')) {
        match part {
            b"" | b"." => {}
            b".." => drop(parts.pop()),
            _ => parts.push(part),
        }
    }
    let mut path = parts.iter().flat_map(|part| [&b"/"[..], part]).collect::<Vec<_>>().concat();
    if path.is_empty() {
        path.push(b'/');
    }
    path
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
