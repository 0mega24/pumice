//! The built-ins that psh takes from zsh: `setopt`, `unsetopt` and `print`.

use super::printf::unescape;
use super::{options, write_out};
use crate::promptfmt;
use crate::shell::{Shell, report};

/// A zsh option: its name (lower case, no `_`), the option of `set -o` that holds it, and whether
/// zsh's meaning is the opposite of it (`setopt glob` is `set +f`).
const ZSH: &[(&str, &str, bool)] = &[
    ("errexit", "errexit", false),
    ("unset", "nounset", true),
    ("xtrace", "xtrace", false),
    ("glob", "noglob", true),
    ("clobber", "noclobber", true),
    ("exec", "noexec", true),
    ("allexport", "allexport", false),
    ("notify", "notify", false),
    ("verbose", "verbose", false),
    ("ignoreeof", "ignoreeof", false),
    ("pipefail", "pipefail", false),
    ("autocd", "autocd", false),
];

/// The row for `name`, as zsh reads it: no case, no `_`, and a `no` prefix inverts the option.
/// Gives the `set -o` name and whether turning the option on turns that one off.
fn lookup(name: &[u8]) -> Option<(&'static str, bool)> {
    let name: String =
        name.iter().filter(|&&b| b != b'_').map(|b| char::from(b.to_ascii_lowercase())).collect();
    let find = |name: &str| ZSH.iter().find(|row| row.0 == name);
    if let Some(&(_, opt, inverted)) = find(&name) {
        return Some((opt, inverted));
    }
    let &(_, opt, inverted) = find(name.strip_prefix("no")?)?;
    Some((opt, !inverted))
}

/// `setopt [name...]` (`on`) and `unsetopt name...`. `setopt` alone lists the options that are on.
pub(super) fn setopt(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>], on: bool) -> u8 {
    let command = if on { "setopt" } else { "unsetopt" };
    if sh.options.posix {
        report(src, offset, format_args!("{command}: off in posix mode"));
        return 2;
    }
    if args.is_empty() {
        let names = ZSH.iter().filter(|row| sh.options.is_on(row.1) != row.2).map(|row| row.0);
        let list: String = names.map(|name| format!("{name}\n")).collect();
        return if on { write_out(src, offset, command, list.as_bytes()) } else { 0 };
    }
    let mut status = 0;
    for name in args {
        if let Some((opt, inverted)) = lookup(name) {
            sh.options.set_named(opt.as_bytes(), on != inverted);
        } else {
            let name = String::from_utf8_lossy(name);
            report(src, offset, format_args!("{command}: no such option: {name}"));
            status = 1;
        }
    }
    status
}

/// `print [-rnlP] [--] [string...]`: the strings joined with spaces (`-l`: one for each line) and
/// a newline (`-n`: none). Escapes as `echo` makes them in zsh, unless `-r`; `-P` expands the
/// prompt escapes first.
pub(super) fn print(sh: &Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    if sh.options.posix {
        report(src, offset, "print: off in posix mode");
        return 2;
    }
    let Some((letters, strings)) = options(src, offset, "print", args, b"rnlP") else {
        return 1;
    };
    let has = |letter| letters.contains(&letter);
    let mut out = Vec::new();
    for (index, string) in strings.iter().enumerate() {
        if index > 0 && !has(b'l') {
            out.push(b' ');
        }
        let text = if has(b'P') { promptfmt::expand(sh, string) } else { string.clone() };
        if has(b'r') {
            out.extend_from_slice(&text);
        } else if unescape(&text, &mut out, true) {
            return write_out(src, offset, "print", &out);
        }
        if has(b'l') {
            out.push(b'\n');
        }
    }
    if !has(b'l') && !has(b'n') {
        out.push(b'\n');
    }
    write_out(src, offset, "print", &out)
}
