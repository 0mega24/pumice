//! The directory stack of zsh and bash: `pushd`, `popd`, `dirs`, `cd -N`, `cd +N` and the
//! `~N` and `~name` tilde-prefixes. The stack holds the folders under the current one.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use super::cd::{self, Go};
use super::{options, write_out};
use crate::bytes::lines_for;
use crate::promptfmt::tilde;
use crate::shell::{Exec, Shell, report};

/// The place of `+N`, `-N` or `~N` in the list of the current folder and the stack (0 is the
/// current folder). `None` when `operand` has another form, `Some(Err(()))` when it is out of range.
fn entry_index(sh: &Shell, operand: &[u8]) -> Option<Result<usize, ()>> {
    let (sign, digits) = operand.split_first()?;
    let number = std::str::from_utf8(digits)
        .ok()
        .filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))?;
    let last = sh.dirstack.len();
    let n = number.parse::<usize>().unwrap_or(usize::MAX);
    // `PUSHD_MINUS` exchanges the two signs; `~N` always counts from the left.
    let from_right = match sign {
        b'+' => sh.options.pushdminus,
        b'-' => !sh.options.pushdminus,
        b'~' => false,
        _ => return None,
    };
    let index = if from_right { last.checked_sub(n) } else { (n <= last).then_some(n) };
    Some(index.ok_or(()))
}

/// The folder at `index` of the list: 0 is the current folder, 1 the last of the stack.
fn entry(sh: &Shell, index: usize) -> Vec<u8> {
    if index == 0 {
        return cd::current(sh);
    }
    let at = sh.dirstack.len().checked_sub(index);
    at.and_then(|at| sh.dirstack.get(at)).cloned().unwrap_or_default()
}

/// The folder for the tilde-prefix `name`: entry `N` of the stack, or a named directory. Off in
/// posix mode.
pub(crate) fn tilde_dir(sh: &Shell, name: &str) -> Option<Vec<u8>> {
    if sh.options.posix {
        return None;
    }
    if let Some(Ok(index)) = entry_index(sh, [b"~", name.as_bytes()].concat().as_slice()) {
        return Some(entry(sh, index));
    }
    sh.named_dirs.get(name.as_bytes()).cloned()
}

/// An operand of `cd` or `pushd` that is exactly `~` and digits (the result of `cd ~$n`, where
/// the shell does not expand the tilde): the folder of that entry, when no folder has that name.
pub(super) fn tilde_operand(sh: &Shell, operand: Vec<u8>) -> Vec<u8> {
    let entry_wanted = !sh.options.posix && operand.first() == Some(&b'~');
    match entry_index(sh, &operand) {
        Some(Ok(index)) if entry_wanted && !Path::new(OsStr::from_bytes(&operand)).is_dir() => {
            entry(sh, index)
        }
        _ => operand,
    }
}

/// `-N` or `+N` as the only operand of `cd` or `pushd`: an index as `entry_index` gives it. `-N` is
/// an invalid option in POSIX, so it is free; for `cd` a folder that the search finds wins over
/// `+N`, as `cd +1` is valid POSIX (`folder_wins`). Off in posix mode.
pub(super) fn entry_arg(
    sh: &Shell,
    args: &[Vec<u8>],
    folder_wins: bool,
) -> Option<Result<usize, ()>> {
    let [operand] = args else { return None };
    if sh.options.posix || operand.first() == Some(&b'~') {
        return None;
    }
    let index = entry_index(sh, operand)?;
    let found = |(path, _): (Vec<u8>, bool)| Path::new(OsStr::from_bytes(&path)).is_dir();
    let folder = folder_wins
        && operand.first() == Some(&b'+')
        && cd::candidates(sh, operand).into_iter().any(found);
    (!folder).then_some(index)
}

/// Pushes `dir`. With `PUSHD_IGNORE_DUPS` the older copies of it and the current folder leave the
/// stack.
pub(super) fn push_dir(sh: &mut Shell, dir: Vec<u8>) {
    if sh.options.pushdignoredups {
        let here = cd::current(sh);
        sh.dirstack.retain(|old| *old != dir && *old != here);
    }
    sh.dirstack.push(dir);
}

fn out_of_range(src: &str, offset: usize, name: &str, args: &[Vec<u8>]) -> u8 {
    let operand = String::from_utf8_lossy(args.first().map_or(&[][..], Vec::as_slice));
    report(src, offset, format_args!("{name}: {operand}: directory stack index out of range"));
    1
}

/// `cd -N` and `cd +N` (`index` is out of range for `Err`): the folder of the entry replaces the
/// current one, the entry leaves the stack, and with `AUTO_PUSHD` the old folder enters it.
pub(super) fn cd_entry(
    sh: &mut Shell,
    src: &str,
    offset: usize,
    index: Result<usize, ()>,
    args: &[Vec<u8>],
) -> Exec {
    let Ok(index) = index else { return Ok(out_of_range(src, offset, "cd", args)) };
    let at = sh.dirstack.len().saturating_sub(index);
    let go = Go { name: "cd", fail: 2, physical: false, print_new: false };
    cd::go(sh, src, offset, &entry(sh, index), go, move |sh, old| {
        if index > 0 && at < sh.dirstack.len() {
            sh.dirstack.remove(at);
            if sh.options.autopushd {
                push_dir(sh, old);
            }
        }
    })
}

/// Goes to `dest` for `name`; `commit` changes the stack when that worked. Writes the stack unless
/// `PUSHD_SILENT`.
fn shift(
    sh: &mut Shell,
    src: &str,
    offset: usize,
    name: &'static str,
    dest: &[u8],
    commit: impl FnOnce(&mut Shell, Vec<u8>),
) -> Exec {
    // Without a current folder the stack would take an empty entry (bash fails too).
    if name == "pushd" && cd::current(sh).is_empty() {
        report(src, offset, "pushd: no current directory");
        return Ok(1);
    }
    let go = Go { name, fail: 1, physical: false, print_new: false };
    let status = cd::go(sh, src, offset, dest, go, commit)?;
    Ok(write_stack(sh, src, offset, name, status))
}

/// Writes the stack after a `pushd` or `popd` that worked (`status` 0), unless `PUSHD_SILENT`.
fn write_stack(sh: &Shell, src: &str, offset: usize, name: &str, status: u8) -> u8 {
    if status != 0 || sh.options.pushdsilent {
        return status;
    }
    write_out(src, offset, name, &lines_for(1, &show(sh, b"")))
}

/// Changes the order of the list of the current folder and the stack with `order`, and goes to the
/// new first entry.
fn reorder(sh: &mut Shell, src: &str, offset: usize, order: impl FnOnce(&mut [Vec<u8>])) -> Exec {
    let mut list = vec![cd::current(sh)];
    list.extend(sh.dirstack.iter().rev().cloned());
    order(&mut list);
    let first = list.first().cloned().unwrap_or_default();
    shift(sh, src, offset, "pushd", &first, move |sh, _| {
        sh.dirstack = list.into_iter().skip(1).rev().collect();
    })
}

/// `pushd [dir|+N|-N]`: the old folder goes onto the stack and `dir` is the current one. `+N` and
/// `-N` rotate the stack. With no operand the two top entries change places (`PUSHD_TO_HOME`:
/// `HOME`). Writes the stack unless `PUSHD_SILENT`.
pub(super) fn pushd(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> Exec {
    if let Some(index) = entry_arg(sh, args, false) {
        return match index {
            Ok(index) => reorder(sh, src, offset, |list| list.rotate_left(index)),
            Err(()) => Ok(out_of_range(src, offset, "pushd", args)),
        };
    }
    let Some((_, operands)) = options(src, offset, "pushd", args, b"") else {
        return Ok(2);
    };
    let dir = match operands {
        [] if sh.options.pushdtohome => sh.var(b"HOME").unwrap_or_default().to_vec(),
        [] if sh.dirstack.is_empty() => {
            report(src, offset, "pushd: no other directory");
            return Ok(1);
        }
        [] => return reorder(sh, src, offset, |list| list.swap(0, 1)),
        [dir] if dir.is_empty() => {
            report(src, offset, "pushd: null directory");
            return Ok(1);
        }
        [dir] if dir == b"-" => sh.var(b"OLDPWD").unwrap_or_default().to_vec(),
        [dir] => tilde_operand(sh, dir.clone()),
        _ => {
            report(src, offset, "pushd: too many arguments");
            return Ok(2);
        }
    };
    shift(sh, src, offset, "pushd", &dir, push_dir)
}

/// `popd [+N|-N]`: the last entry of the stack becomes the current folder; `+N` and `-N` remove
/// an entry and keep the folder. Writes the stack unless `PUSHD_SILENT`.
pub(super) fn popd(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> Exec {
    let entry = match args {
        [operand] if operand.first() != Some(&b'~') => entry_index(sh, operand),
        _ => None,
    };
    if entry.is_none() {
        let Some((_, operands)) = options(src, offset, "popd", args, b"") else {
            return Ok(2);
        };
        if let Some(operand) = operands.first() {
            let operand = String::from_utf8_lossy(operand);
            report(src, offset, format_args!("popd: {operand}: invalid argument"));
            return Ok(2);
        }
    }
    match entry {
        Some(Err(())) => Ok(out_of_range(src, offset, "popd", args)),
        Some(Ok(index)) if index > 0 => {
            sh.dirstack.remove(sh.dirstack.len() - index);
            Ok(write_stack(sh, src, offset, "popd", 0))
        }
        _ => {
            let Some(dir) = sh.dirstack.last().cloned() else {
                report(src, offset, "popd: directory stack empty");
                return Ok(1);
            };
            shift(sh, src, offset, "popd", &dir, |sh, _| drop(sh.dirstack.pop()))
        }
    }
}

/// The text of `dirs`: the current folder and the stack. `-l` writes `HOME` in full, `-p` one
/// entry for each line, `-v` also the numbers.
fn show(sh: &Shell, letters: &[u8]) -> Vec<u8> {
    let has = |letter| letters.contains(&letter);
    let home = sh.var(b"HOME").unwrap_or_default();
    let mut list = vec![cd::current(sh)];
    list.extend(sh.dirstack.iter().rev().cloned());
    let lines: Vec<Vec<u8>> = list
        .iter()
        .enumerate()
        .map(|(number, path)| {
            let path = if has(b'l') { path.clone() } else { tilde(home, path) };
            if has(b'v') { [format!("{number:>2}  ").as_bytes(), &path].concat() } else { path }
        })
        .collect();
    let mut out = lines.join(if has(b'v') || has(b'p') { &b'\n' } else { &b' ' });
    out.push(b'\n');
    out
}

/// `dirs [-clpv]`: writes the stack, or with `-c` clears it.
pub(super) fn dirs(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    let Some((letters, operands)) = options(src, offset, "dirs", args, b"clpv") else {
        return 2;
    };
    if !operands.is_empty() {
        report(src, offset, "dirs: too many arguments");
        return 2;
    }
    if letters.contains(&b'c') {
        sh.dirstack.clear();
        return 0;
    }
    write_out(src, offset, "dirs", &lines_for(1, &show(sh, &letters)))
}

#[cfg(test)]
mod tests;
