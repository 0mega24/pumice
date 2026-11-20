//! `hash`, `type` and the `-v` and `-V` output of `command` (XCU 2.9.1.4 and 3).

use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

use super::{Builtin, options, write_out};
use crate::exec::search;
use crate::shell::{Shell, report};
use crate::sys;

/// The reserved words (XCU 2.4); the syntax crate does not export its list.
const KEYWORDS: [&str; 16] = [
    "!", "{", "}", "case", "do", "done", "elif", "else", "esac", "fi", "for", "if", "in", "then",
    "until", "while",
];

/// What a command name means.
enum Found {
    Keyword,
    Special,
    Builtin,
    Function,
    Program { path: PathBuf, tracked: bool },
}

/// `hash [-r] [name...]`: `-r` forgets the paths that the shell found. A `name` is searched in
/// `PATH`, and reported when it is not found. With no operand dash lists the paths; this shell
/// writes nothing.
pub(super) fn hash(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    let Some((letters, names)) = options(src, offset, "hash", args, b"r") else {
        return 2;
    };
    if !letters.is_empty() {
        sh.hash.clear();
        return 0;
    }
    let mut status = 0;
    for name in names {
        if lookup(sh, name, false).is_none() {
            report(src, offset, format_args!("hash: {}: not found", String::from_utf8_lossy(name)));
            status = 1;
        }
    }
    status
}

/// `type name...`: writes how each name is read, as `command -V`. Gives 127 when a name is not
/// found.
pub(super) fn type_(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    let Some((_, names)) = options(src, offset, "type", args, b"") else {
        return 2;
    };
    let (text, status) = describe(sh, names, true, false);
    status.max(write_out(src, offset, "type", &text))
}

/// The text of `command -v` (the name, or the path) or of `command -V` and `type` for each of
/// `names`, written in one call. A name that is not found gives 127, and `-V` says so.
pub(super) fn describe(
    sh: &mut Shell,
    names: &[Vec<u8>],
    verbose: bool,
    default_path: bool,
) -> (Vec<u8>, u8) {
    let mut out = Vec::new();
    let mut status = 0;
    for name in names {
        let Some(found) = lookup(sh, name, default_path) else {
            if verbose {
                out.extend_from_slice(name);
                out.extend_from_slice(b": not found\n");
            }
            status = 127;
            continue;
        };
        let (plain, note): (&[u8], &[u8]) = match &found {
            Found::Keyword => (name, b" is a shell keyword"),
            Found::Special => (name, b" is a special shell builtin"),
            Found::Builtin => (name, b" is a shell builtin"),
            Found::Function => (name, b" is a shell function"),
            Found::Program { path, tracked: false } => (path.as_os_str().as_bytes(), b" is "),
            Found::Program { path, tracked: true } => {
                (path.as_os_str().as_bytes(), b" is a tracked alias for ")
            }
        };
        if verbose {
            out.extend_from_slice(name);
            out.extend_from_slice(note);
            if matches!(found, Found::Program { .. }) {
                out.extend_from_slice(plain);
            }
        } else {
            out.extend_from_slice(plain);
        }
        out.push(b'\n');
    }
    (out, status)
}

/// How `name` is read, in the order of the command search: a reserved word, a special built-in,
/// a function, a regular built-in, a program. `default_path` ignores `PATH` and the hash.
fn lookup(sh: &mut Shell, name: &[u8], default_path: bool) -> Option<Found> {
    let builtin = Builtin::find(name);
    if KEYWORDS.iter().any(|word| word.as_bytes() == name) {
        return Some(Found::Keyword);
    }
    if builtin.is_some_and(Builtin::is_special) {
        return Some(Found::Special);
    }
    if sh.functions.contains_key(name) {
        return Some(Found::Function);
    }
    if builtin.is_some() {
        return Some(Found::Builtin);
    }
    let tracked = sh.hash.contains_key(name);
    let path = if default_path { default_search(sh, name) } else { search(sh, name) }?;
    sys::is_executable(&path).then_some(Found::Program { path, tracked })
}

/// The program for `name` when `PATH` is the default path (`command -p`).
pub(super) fn default_search(sh: &mut Shell, name: &[u8]) -> Option<PathBuf> {
    let path = sh.vars.remove(b"PATH".as_slice());
    let hash = std::mem::take(&mut sh.hash);
    let found = search(sh, name);
    sh.hash = hash;
    if let Some(var) = path {
        drop(sh.vars.insert(b"PATH".to_vec(), var));
    }
    found
}
