//! `hash`, `type` and the `-v` and `-V` output of `command` (XCU 2.9.1.4 and 3).

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

use super::vars::quote;
use super::{Builtin, options, write_out};
use crate::exec::{candidates, search};
use crate::shell::{Shell, report};
use crate::{policy, sys};

/// The reserved words (XCU 2.4); the syntax crate does not export its list.
pub(super) const KEYWORDS: [&str; 18] = [
    "!", "{", "}", "[[", "]]", "case", "do", "done", "elif", "else", "esac", "fi", "for", "if",
    "in", "then", "until", "while",
];

/// What a command name means.
enum Found {
    Alias(Vec<u8>),
    Keyword,
    Special,
    /// A regular built-in, with the program of the same name in `PATH` when there is one.
    Builtin(Option<PathBuf>),
    Function,
    Program {
        path: PathBuf,
        tracked: bool,
    },
}

/// `hash [-r] [name...]`: `-r` forgets the paths that the shell found. A `name` is searched in
/// `PATH`, and reported when it is not found. With no operand it lists the paths, as dash does.
/// `-d name=dir` defines the named directory `~name`; `-d` alone lists them; `-d name` forgets the
/// path of the command (bash). `-p path name...` remembers `path` for each name (bash). `-d` and
/// `-p` are off in posix mode.
pub(super) fn hash(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    if let [flag, path, names @ ..] = args
        && flag == b"-p"
    {
        if policy::forbid(sh, src, offset, "hash -p") {
            return 1;
        }
        if !sh.options.posix {
            let path = PathBuf::from(OsStr::from_bytes(path));
            sh.hash.extend(names.iter().map(|name| (name.clone(), path.clone())));
            return 0;
        }
    }
    let valid: &[u8] = if sh.options.posix { b"r" } else { b"rd" };
    let Some((letters, names)) = options(src, offset, "hash", args, valid) else {
        return 2;
    };
    if letters.contains(&b'd') {
        return named_dirs(sh, src, offset, names);
    }
    if !letters.is_empty() {
        sh.hash.clear();
        return 0;
    }
    if names.is_empty() {
        let mut paths: Vec<&[u8]> =
            sh.hash.values().map(|path| path.as_os_str().as_bytes()).collect();
        paths.sort_unstable();
        let text: Vec<u8> = paths.iter().flat_map(|path| [*path, b"\n"].concat()).collect();
        return write_out(src, offset, "hash", &text);
    }
    let mut status = 0;
    for name in names {
        if lookup(sh, name, false, false).is_empty() {
            report(src, offset, format_args!("hash: {}: not found", String::from_utf8_lossy(name)));
            status = 1;
        }
    }
    status
}

/// `hash -d [name=dir|name]...`.
fn named_dirs(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    if args.is_empty() {
        let lines: Vec<u8> = sh
            .named_dirs
            .iter()
            .flat_map(|(name, dir)| [name.as_slice(), b"=", dir, b"\n"].concat())
            .collect();
        return write_out(src, offset, "hash", &lines);
    }
    let mut status = 0;
    for arg in args {
        match arg.iter().position(|&b| b == b'=') {
            Some(at) => {
                let (name, value) = arg.split_at(at);
                drop(
                    sh.named_dirs
                        .insert(name.to_vec(), value.get(1..).unwrap_or_default().to_vec()),
                );
            }
            None if sh.hash.remove(arg).is_some() => {}
            None => {
                report(
                    src,
                    offset,
                    format_args!("hash: {}: not found", String::from_utf8_lossy(arg)),
                );
                status = 1;
            }
        }
    }
    status
}

/// `type [-aptP] name...`: writes how each name is read, as `command -V`. The options are those of
/// bash, not in posix mode: `-a` writes every definition, `-t` one word for the kind, `-p` the path
/// of a name that is a program, `-P` the remembered path or the one from `PATH`, also for another
/// kind. Gives 127 when a name is not found, and 1 with `-t`, `-p` or `-P`.
pub(super) fn type_(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    let valid: &[u8] = if sh.options.posix { b"" } else { b"aptP" };
    let Some((letters, names)) = options(src, offset, "type", args, valid) else {
        return 2;
    };
    let all = letters.contains(&b'a');
    // The last of `-t`, `-p` and `-P` says what is written.
    let Some(&last) = letters.iter().rev().find(|&&letter| letter != b'a') else {
        let (text, status) = describe(sh, names, (true, all), false);
        return status.max(write_out(src, offset, "type", &text));
    };
    let (kind, force) = (last == b't', letters.contains(&b'P'));
    let mut out = Vec::new();
    let mut status = 0;
    for name in names {
        // No command search with `-P`: it drops a remembered file that is gone.
        let mut found = if force { Vec::new() } else { lookup(sh, name, false, all) };
        let mut missing = !force && found.is_empty();
        if force || !kind {
            // `-P` takes a path for every kind of name. `-p` takes the path that `type` takes,
            // which can be the remembered one; a name with a slash stays as it is given.
            if force || name.contains(&b'/') {
                found = lookup(sh, name, false, true);
            }
            found.retain(|one| matches!(one, Found::Program { .. }));
            // As in bash, the remembered path comes first, also when no file is there.
            if let Some(path) = sh.hash.get(name).filter(|_| force).cloned() {
                found.insert(0, Found::Program { path, tracked: true });
            }
            missing |= force && found.is_empty();
        }
        if !all {
            found.truncate(1);
        }
        status |= u8::from(missing);
        for one in found {
            let line: &[u8] = match &one {
                Found::Program { path, .. } if !kind => path.as_os_str().as_bytes(),
                Found::Alias(_) => b"alias",
                Found::Keyword => b"keyword",
                Found::Function => b"function",
                Found::Special | Found::Builtin(_) => b"builtin",
                Found::Program { .. } => b"file",
            };
            out.extend([line, b"\n"].concat());
        }
    }
    status.max(write_out(src, offset, "type", &out))
}

/// The text of `command -v` (the name, or the path) or of `command -V` and `type` for each of
/// `names`, written in one call. A name that is not found gives 127, and `-V` says so.
pub(super) fn describe(
    sh: &mut Shell,
    names: &[Vec<u8>],
    (verbose, all): (bool, bool),
    default_path: bool,
) -> (Vec<u8>, u8) {
    let mut out = Vec::new();
    let mut status = 0;
    for name in names {
        let all_found = lookup(sh, name, default_path, all);
        if all_found.is_empty() {
            if verbose {
                out.extend_from_slice(name);
                out.extend_from_slice(b": not found\n");
            }
            status = 127;
        }
        for found in all_found {
            if verbose {
                let note: &[u8] = match &found {
                    Found::Alias(_) => b" is an alias for ",
                    Found::Keyword => b" is a shell keyword",
                    Found::Special => b" is a special shell builtin",
                    Found::Builtin(_) => b" is a shell builtin",
                    Found::Function => b" is a shell function",
                    Found::Program { tracked: false, .. } => b" is ",
                    Found::Program { tracked: true, .. } => b" is a tracked alias for ",
                };
                out.extend_from_slice(name);
                out.extend_from_slice(note);
                match &found {
                    Found::Alias(value) => out.extend_from_slice(value),
                    Found::Program { path, .. } => {
                        out.extend_from_slice(path.as_os_str().as_bytes());
                    }
                    Found::Builtin(Some(path)) => {
                        out.extend_from_slice(b" (");
                        out.extend_from_slice(path.as_os_str().as_bytes());
                        out.push(b')');
                    }
                    Found::Keyword | Found::Special | Found::Builtin(None) | Found::Function => {}
                }
            } else {
                match &found {
                    Found::Alias(value) => {
                        out.extend_from_slice(b"alias ");
                        out.extend_from_slice(name);
                        out.push(b'=');
                        quote(value, &mut out);
                    }
                    Found::Program { path, .. } | Found::Builtin(Some(path)) => {
                        out.extend_from_slice(path.as_os_str().as_bytes());
                    }
                    Found::Keyword | Found::Special | Found::Builtin(None) | Found::Function => {
                        out.extend_from_slice(name);
                    }
                }
            }
            out.push(b'\n');
        }
    }
    (out, status)
}

/// Is `name` a command: a reserved word, a built-in, a function, an alias or a program in `PATH`?
pub(crate) fn is_command(sh: &mut Shell, name: &[u8]) -> bool {
    !lookup(sh, name, false, false).is_empty()
}

/// How `name` is read, in the order of the command search: a reserved word, a special built-in,
/// a function, a regular built-in, a program. `default_path` ignores `PATH` and the hash. Gives the
/// first match, or with `all` every one in the order alias, keyword, function, built-in, then each
/// `PATH` folder with the program.
fn lookup(sh: &mut Shell, name: &[u8], default_path: bool, all: bool) -> Vec<Found> {
    let builtin = Builtin::find_in(sh, name);
    let special = builtin.is_some_and(Builtin::is_special);
    let mut found = Vec::new();
    if let Some(value) = sh.aliases.get(name) {
        found.push(Found::Alias(value.clone()));
    }
    if KEYWORDS.iter().any(|word| word.as_bytes() == name) {
        found.push(Found::Keyword);
    }
    // Out of posix mode a function hides a special built-in, as in bash.
    if special && !all && found.is_empty() && (sh.options.posix || !sh.functions.contains_key(name))
    {
        found.push(Found::Special);
    }
    if sh.functions.contains_key(name) {
        found.push(Found::Function);
    }
    if all {
        if special {
            found.push(Found::Special);
        } else if builtin.is_some() || sh.commands.contains(name) {
            found.push(Found::Builtin(None));
        }
        // A name with a slash is the path itself, not searched in `PATH`.
        let dirs = sh.var(b"PATH").unwrap_or(sys::default_path());
        let files: Vec<PathBuf> = if name.contains(&b'/') {
            vec![PathBuf::from(OsStr::from_bytes(name))]
        } else {
            candidates(dirs, name).collect()
        };
        let programs = files.into_iter().filter(|path| sys::is_executable(path));
        found.extend(programs.map(|path| Found::Program { path, tracked: false }));
        return found;
    }
    if !found.is_empty() {
        found.truncate(1);
        return found;
    }
    let tracked = sh.hash.contains_key(name);
    let path = if default_path { default_search(sh, name) } else { search(sh, name) }
        .filter(|path| sys::is_executable(path))
        .map(|path| if name.contains(&b'/') { absolute(path) } else { path });
    if builtin.is_some() || sh.commands.contains(name) {
        return vec![Found::Builtin(path)];
    }
    path.map(|path| Found::Program { path, tracked }).into_iter().collect()
}

/// `path` from the root, as `command -v` writes a name with a slash (XCU `command`).
fn absolute(path: PathBuf) -> PathBuf {
    if path.is_absolute() {
        return path;
    }
    std::env::current_dir().map_or(path.clone(), |cwd| cwd.join(path).components().collect())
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
