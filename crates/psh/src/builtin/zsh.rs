//! The built-ins that psh takes from zsh: `setopt`, `unsetopt`, `print` and `zle -U`.

use super::printf::{Style, unescape};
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
    ("monitor", "monitor", false),
    ("hashcmds", "hashall", false),
    ("vi", "vi", false),
    ("emacs", "emacs", false),
    ("pipefail", "pipefail", false),
    ("autocd", "autocd", false),
    ("autopushd", "autopushd", false),
    ("pushdignoredups", "pushdignoredups", false),
    ("pushdsilent", "pushdsilent", false),
    ("pushdminus", "pushdminus", false),
    ("pushdtohome", "pushdtohome", false),
    ("nullglob", "nullglob", false),
    ("globdots", "dotglob", false),
    ("caseglob", "nocaseglob", true),
    ("kshglob", "extglob", false),
    ("nomatch", "failglob", false),
    // These two are of the function that runs.
    ("localoptions", "localoptions", false),
    ("localtraps", "localtraps", false),
    // The history options are not `set -o` options: `setopt` sets them in the history.
    ("histignoredups", "histignoredups", false),
    ("histignorespace", "histignorespace", false),
    ("histreduceblanks", "histreduceblanks", false),
    ("appendhistory", "appendhistory", false),
    ("incappendhistory", "incappendhistory", false),
    ("sharehistory", "sharehistory", false),
];

/// The row for `name`, as zsh reads it: no case, no `_`, and a `no` prefix inverts the option.
/// Gives the `set -o` name and whether turning the option on turns that one off.
fn lookup(name: &[u8]) -> Option<(&'static str, bool)> {
    let plain: String =
        name.iter().filter(|&&b| b != b'_').map(|b| char::from(b.to_ascii_lowercase())).collect();
    let find = |wanted: &str| ZSH.iter().find(|row| row.0 == wanted);
    if let Some(&(_, opt, inverted)) = find(&plain) {
        return Some((opt, inverted));
    }
    let &(_, opt, inverted) = find(plain.strip_prefix("no")?)?;
    Some((opt, !inverted))
}

/// `setopt [name...]` (`on`) and `unsetopt name...`. `setopt` alone lists the options that are on.
pub(super) fn setopt(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>], on: bool) -> u8 {
    let command = if on { "setopt" } else { "unsetopt" };
    if args.is_empty() {
        // The history options are in the history, not in `set -o`; psh always has three of them.
        let is_set = |opt: &str| match opt {
            "histignoredups" => !sh.history.keep_dups,
            "histignorespace" => !sh.history.keep_spaced,
            "histreduceblanks" => sh.history.reduce_blanks,
            "appendhistory" | "incappendhistory" | "sharehistory" => true,
            _ => sh.options.is_on(opt.as_bytes()),
        };
        let names = ZSH.iter().filter(|row| is_set(row.1) != row.2).map(|row| row.0);
        let list: String = names.flat_map(|name| [name, "\n"]).collect();
        return if on { write_out(src, offset, command, list.as_bytes()) } else { 0 };
    }
    let mut status = 0;
    for name in args {
        if let Some((opt, inverted)) = lookup(name) {
            let value = on != inverted;
            match opt {
                "histignoredups" => sh.history.keep_dups = !value,
                "histignorespace" => sh.history.keep_spaced = !value,
                "appendhistory" | "incappendhistory" | "sharehistory" if !value => {
                    let name = String::from_utf8_lossy(name);
                    report(src, offset, format_args!("{command}: {name}: always on in psh"));
                    status = 1;
                }
                "localoptions" | "localtraps" => {
                    let traps = value.then(|| sh.traps.clone());
                    match sh.frames.iter_mut().rfind(|frame| !frame.temporary) {
                        Some(frame) if opt == "localtraps" => frame.traps = traps,
                        Some(frame) => frame.options.1 = value,
                        None => {
                            let what = format!("{command}: {opt}: only in a function");
                            report(src, offset, what);
                            status = 1;
                        }
                    }
                }
                "histreduceblanks" => sh.history.reduce_blanks = value,
                "appendhistory" | "incappendhistory" | "sharehistory" => {}
                _ => drop(sh.options.set_named(opt.as_bytes(), value)),
            }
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
    let Some((letters, strings)) = options(src, offset, "print", args, b"rnlP") else {
        return 1;
    };
    let has = |letter| letters.contains(&letter);
    // A lone `-` ends the options too.
    let strings = match strings.split_first() {
        Some((first, rest)) if first == b"-" => rest,
        _ => strings,
    };
    let mut out = Vec::new();
    for (index, string) in strings.iter().enumerate() {
        if index > 0 {
            out.push(if has(b'l') { b'\n' } else { b' ' });
        }
        // The escapes are made before the prompt escapes, so that `\045n` is `%n`.
        let mut text = Vec::new();
        let stop = if has(b'r') {
            text.extend_from_slice(string);
            false
        } else {
            unescape(string, &mut text, Style::Zsh)
        };
        out.extend_from_slice(&if has(b'P') { promptfmt::expand(sh, &text) } else { text });
        if stop {
            return write_out(src, offset, "print", &out);
        }
    }
    if !has(b'n') {
        out.push(b'\n');
    }
    write_out(src, offset, "print", &out)
}

/// `zle -U [--] text`: types `text` at the next prompt, as keys.
pub(super) fn zle(sh: &Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    let text = match args {
        [flag, end, text] if flag == b"-U" && end == b"--" => text,
        [flag, text] if flag == b"-U" => text,
        _ => {
            report(src, offset, "zle: usage: zle -U text");
            return 2;
        }
    };
    if !sh.options.interactive {
        report(src, offset, "zle: not interactive");
        return 1;
    }
    psh_editor::push(text);
    0
}
