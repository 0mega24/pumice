//! The directory stack of zsh and bash: `pushd`, `popd`, `dirs`, `cd -N`, `cd +N` and the
//! `~N` and `~name` tilde-prefixes. The stack holds the folders under the current one.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use super::cd::{self, Go, Push};
use super::{options, write_out};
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

/// `operand` for `cd` and `pushd`: the folder of `~N` when no folder has that name (the result
/// of `cd ~$n`, where the shell does not expand the tilde).
pub(super) fn tilde_operand(sh: &Shell, operand: Vec<u8>) -> Vec<u8> {
    let named = operand.strip_prefix(b"~").and_then(|name| std::str::from_utf8(name).ok());
    match named.and_then(|name| tilde_dir(sh, name)) {
        Some(dir) if !Path::new(OsStr::from_bytes(&operand)).is_dir() => dir,
        _ => operand,
    }
}

/// `-N` or `+N` as the only operand of `cd` or `pushd`: an index as `entry_index` gives it. `-N` is
/// an invalid option in POSIX, so it is free; a folder called `+1` wins, as `cd +1` is valid POSIX.
/// Off in posix mode.
pub(super) fn entry_arg(sh: &Shell, args: &[Vec<u8>]) -> Option<Result<usize, ()>> {
    let [operand] = args else { return None };
    if sh.options.posix || operand.first() == Some(&b'~') {
        return None;
    }
    let index = entry_index(sh, operand)?;
    let folder = operand.first() == Some(&b'+') && Path::new(OsStr::from_bytes(operand)).is_dir();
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

/// `cd -N` and `cd +N` (`index` is out of range for `None`): the folder of the entry replaces the
/// current one, the entry leaves the stack, and with `AUTO_PUSHD` the old folder enters it.
pub(super) fn cd_entry(
    sh: &mut Shell,
    src: &str,
    offset: usize,
    index: Result<usize, ()>,
    args: &[Vec<u8>],
) -> Exec {
    let Ok(index) = index else { return Ok(out_of_range(src, offset, "cd", args)) };
    let old = cd::current(sh);
    let at = sh.dirstack.len().saturating_sub(index);
    let go = Go { name: "cd", fail: 2, physical: false, print_new: false, push: Push::Never };
    let (status, moved) = cd::go(sh, src, offset, &entry(sh, index), go)?;
    if moved && index > 0 && at < sh.dirstack.len() {
        sh.dirstack.remove(at);
        if sh.options.autopushd {
            push_dir(sh, old);
        }
    }
    Ok(status)
}

/// Changes the order of the list of the current folder and the stack with `order`, and goes to the
/// new first entry.
fn reorder(sh: &mut Shell, src: &str, offset: usize, order: impl FnOnce(&mut [Vec<u8>])) -> Exec {
    let mut list = vec![cd::current(sh)];
    list.extend(sh.dirstack.iter().rev().cloned());
    order(&mut list);
    let go = Go { name: "pushd", fail: 1, physical: false, print_new: false, push: Push::Never };
    let (status, moved) = cd::go(sh, src, offset, list.first().map_or(&[][..], Vec::as_slice), go)?;
    if moved {
        sh.dirstack = list.into_iter().skip(1).rev().collect();
    }
    Ok(status)
}

/// `pushd [dir|+N|-N]`: the old folder goes onto the stack and `dir` is the current one. `+N` and
/// `-N` rotate the stack. With no operand the two top entries change places (`PUSHD_TO_HOME`:
/// `HOME`). Writes the stack unless `PUSHD_SILENT`.
pub(super) fn pushd(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> Exec {
    let status = if let Some(index) = entry_arg(sh, args) {
        match index {
            Ok(index) => reorder(sh, src, offset, |list| list.rotate_left(index))?,
            Err(()) => return Ok(out_of_range(src, offset, "pushd", args)),
        }
    } else {
        let Some((_, operands)) = options(src, offset, "pushd", args, b"") else {
            return Ok(2);
        };
        let dir = match operands {
            [] if !sh.options.pushdtohome => {
                if sh.dirstack.is_empty() {
                    report(src, offset, "pushd: no other directory");
                    return Ok(1);
                }
                None
            }
            [] => Some(sh.var(b"HOME").unwrap_or_default().to_vec()),
            [dir] => Some(tilde_operand(sh, dir.clone())),
            _ => {
                report(src, offset, "pushd: too many arguments");
                return Ok(2);
            }
        };
        let Some(dir) = dir else {
            let status = reorder(sh, src, offset, |list| list.swap(0, 1))?;
            return Ok(finish(sh, src, offset, "pushd", status));
        };
        let go =
            Go { name: "pushd", fail: 1, physical: false, print_new: false, push: Push::Always };
        cd::go(sh, src, offset, &dir, go)?.0
    };
    Ok(finish(sh, src, offset, "pushd", status))
}

/// Writes the stack after a `pushd` or `popd` that worked, unless `PUSHD_SILENT`.
fn finish(sh: &Shell, src: &str, offset: usize, name: &str, status: u8) -> u8 {
    if status != 0 || sh.options.pushdsilent {
        return status;
    }
    write_out(src, offset, name, &show(sh, b""))
}

/// `popd [+N|-N]`: the last entry of the stack becomes the current folder; `+N` and `-N` remove
/// an entry and keep the folder. Writes the stack unless `PUSHD_SILENT`.
pub(super) fn popd(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> Exec {
    let entry = match args {
        [operand] => entry_index(sh, operand),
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
    let status = match entry {
        Some(Err(())) => return Ok(out_of_range(src, offset, "popd", args)),
        Some(Ok(index)) if index > 0 => {
            sh.dirstack.remove(sh.dirstack.len() - index);
            0
        }
        _ => {
            let Some(dir) = sh.dirstack.last().cloned() else {
                report(src, offset, "popd: directory stack empty");
                return Ok(1);
            };
            let go =
                Go { name: "popd", fail: 1, physical: false, print_new: false, push: Push::Never };
            let (status, moved) = cd::go(sh, src, offset, &dir, go)?;
            if moved {
                sh.dirstack.pop();
            }
            status
        }
    };
    Ok(finish(sh, src, offset, "popd", status))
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
        return 1;
    }
    if letters.contains(&b'c') {
        sh.dirstack.clear();
        return 0;
    }
    write_out(src, offset, "dirs", &show(sh, &letters))
}

#[cfg(test)]
mod tests;
