//! `shopt` for its own options and the names with a fixed value (0008 L2, 0037), and with `-o` for
//! the options of `set -o`.

use super::{options, write_out};
use crate::shell::{Options, Shell, report};

/// The options of `shopt`, in the order that bash lists them. One with a value here is no option of
/// psh, which always acts as that value says.
pub(super) const NAMES: [(&str, Option<bool>); 13] = [
    ("cdable_vars", Some(false)),
    ("dotglob", None),
    ("extglob", None),
    ("failglob", None),
    ("globstar", None),
    ("hostcomplete", Some(false)),
    ("lastpipe", None),
    ("localvar_unset", Some(false)),
    ("no_empty_cmd_completion", Some(false)),
    ("nocaseglob", None),
    ("nocasematch", None),
    ("nullglob", None),
    ("progcomp", Some(true)),
];

/// `shopt [-opqsu] [name...]`: `-s` turns the options on and `-u` off. Otherwise it lists them, or
/// with `-q` only gives the status; the status is 1 when a named option is off. `-s` or `-u` with
/// no name lists the options that are on or off. With `-o` the options are those of `set -o`.
pub(super) fn shopt(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    let Some((letters, operands)) = options(src, offset, "shopt", args, b"opqsu") else {
        return 2;
    };
    let (set, unset) = (letters.contains(&b's'), letters.contains(&b'u'));
    if set && unset {
        report(src, offset, "shopt: cannot set and unset shell options simultaneously");
        return 1;
    }
    let set_o = letters.contains(&b'o');
    let known: Vec<(&str, Option<bool>)> =
        if set_o { Options::names().map(|name| (name, None)).collect() } else { NAMES.to_vec() };
    let names: Vec<&[u8]> = if operands.is_empty() {
        known.iter().map(|(name, _)| name.as_bytes()).collect()
    } else {
        operands.iter().map(Vec::as_slice).collect()
    };
    let (mut text, mut status) = (Vec::new(), 0);
    for name in names {
        let Some(&(name, fixed)) = known.iter().find(|(known, _)| known.as_bytes() == name) else {
            let shown = String::from_utf8_lossy(name);
            let kind = if set_o { "" } else { "shell " };
            report(src, offset, format_args!("shopt: {shown}: invalid {kind}option name"));
            status = 1;
            continue;
        };
        let on = fixed.unwrap_or_else(|| sh.options.is_on(name.as_bytes()));
        let given = !operands.is_empty();
        if given && (set || unset) {
            // False for a fixed name and for a name of `set -o` that psh does not have. A script
            // must not believe that such a change has an effect.
            let done = match fixed {
                None => sh.options.set_named(name.as_bytes(), set),
                Some(value) => value == set,
            };
            if !done {
                let state = if on { "on" } else { "off" };
                report(
                    src,
                    offset,
                    format_args!("shopt: {name}: cannot change, it is always {state}"),
                );
                status = 1;
            }
            continue;
        }
        if !given && ((set && !on) || (unset && on)) {
            continue;
        }
        status = status.max(u8::from(given && !on));
        if letters.contains(&b'q') {
            continue;
        }
        let state = if on { "on" } else { "off" };
        let line = if !letters.contains(&b'p') {
            // bash has a narrower name column when it lists all of `set -o`.
            let width = if set_o && !given { 15 } else { 20 };
            format!("{name:<width$}\t{state}\n")
        } else if set_o {
            format!("set {}o {name}\n", if on { '-' } else { '+' })
        } else {
            format!("shopt -{} {name}\n", if on { 's' } else { 'u' })
        };
        text.extend_from_slice(line.as_bytes());
    }
    status.max(write_out(src, offset, "shopt", &text))
}
