//! `shopt` for the pattern options, and names with a fixed value (0008 L2, 0037).

use super::{options, write_out};
use crate::shell::{Shell, report};

/// The options of `shopt`, in the order that bash lists them. One with a value here is no option of
/// psh, which always acts as that value says.
pub(super) const NAMES: [(&str, Option<bool>); 13] = [
    ("cdable_vars", Some(false)),
    ("dotglob", None),
    ("extglob", None),
    ("failglob", None),
    ("globstar", None),
    ("hostcomplete", Some(false)),
    ("lastpipe", Some(false)),
    ("localvar_unset", Some(false)),
    ("no_empty_cmd_completion", Some(false)),
    ("nocaseglob", None),
    ("nocasematch", None),
    ("nullglob", None),
    ("progcomp", Some(true)),
];

/// `shopt [-pqsu] [name...]`: `-s` turns the options on and `-u` off. Otherwise it lists them, or
/// with `-q` only gives the status; the status is 1 when a named option is off. `-s` or `-u` with
/// no name lists the options that are on or off.
pub(super) fn shopt(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    let Some((letters, operands)) = options(src, offset, "shopt", args, b"pqsu") else {
        return 2;
    };
    let (set, unset) = (letters.contains(&b's'), letters.contains(&b'u'));
    if set && unset {
        report(src, offset, "shopt: cannot set and unset shell options simultaneously");
        return 1;
    }
    let names: Vec<&[u8]> = if operands.is_empty() {
        NAMES.iter().map(|(name, _)| name.as_bytes()).collect()
    } else {
        operands.iter().map(Vec::as_slice).collect()
    };
    let (mut text, mut status) = (Vec::new(), 0);
    for name in names {
        let Some(&(name, fixed)) = NAMES.iter().find(|(known, _)| known.as_bytes() == name) else {
            let shown = String::from_utf8_lossy(name);
            report(src, offset, format_args!("shopt: {shown}: invalid shell option name"));
            status = 1;
            continue;
        };
        let on = fixed.unwrap_or_else(|| sh.options.is_on(name.as_bytes()));
        let given = !operands.is_empty();
        if given && (set || unset) {
            match fixed {
                None => {
                    sh.options.set_named(name.as_bytes(), set);
                }
                // A script must not believe that a change of a fixed name has an effect.
                Some(value) if value != set => {
                    let state = if value { "on" } else { "off" };
                    let message =
                        format_args!("shopt: {name}: cannot change, it is always {state}");
                    report(src, offset, message);
                    status = 1;
                }
                Some(_) => {}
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
        let line = if letters.contains(&b'p') {
            format!("shopt -{} {name}\n", if on { 's' } else { 'u' })
        } else {
            format!("{name:<20}\t{state}\n")
        };
        text.extend_from_slice(line.as_bytes());
    }
    status.max(write_out(src, offset, "shopt", &text))
}
