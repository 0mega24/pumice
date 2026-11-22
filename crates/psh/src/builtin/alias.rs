//! `alias` and `unalias` (XCU `alias`, `unalias`).

use super::vars::quote;
use super::{options, write_out};
use crate::shell::{Shell, report};

/// `alias [name[=value]...]`: with no operand, writes every alias in name order. An operand with
/// no `=` writes that alias, or stops with status 1 at the end when there is none. As in dash,
/// there are no options but `--`, and a leading `=` belongs to the name.
pub(super) fn alias(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    let args = match args {
        [first, rest @ ..] if first == b"--" => rest,
        _ => args,
    };
    let mut text = Vec::new();
    if args.is_empty() {
        let mut all: Vec<_> = sh.aliases.iter().collect();
        all.sort_unstable();
        for (name, value) in all {
            write_alias(name, value, &mut text);
        }
        return write_out(src, offset, "alias", &text);
    }
    let mut status = 0;
    for arg in args {
        let eq = arg.iter().skip(1).position(|&b| b == b'=').map(|at| at + 1);
        if let Some((name, value)) = eq.and_then(|eq| arg.split_at_checked(eq)) {
            drop(sh.aliases.insert(name.to_vec(), value.get(1..).unwrap_or_default().to_vec()));
        } else if let Some(value) = sh.aliases.get(arg) {
            write_alias(arg, value, &mut text);
        } else {
            let shown = String::from_utf8_lossy(arg);
            report(src, offset, format_args!("alias: {shown} not found"));
            status = 1;
        }
    }
    status.max(write_out(src, offset, "alias", &text))
}

fn write_alias(name: &[u8], value: &[u8], out: &mut Vec<u8>) {
    out.extend_from_slice(name);
    out.push(b'=');
    // Quotes only the runs that need it, and writes each `'` as `\'`.
    let plain = |b: &u8| !b.is_ascii() || b.is_ascii_alphanumeric() || b"_./-:,@%+".contains(b);
    if value.is_empty() {
        out.extend_from_slice(b"''");
    }
    for (at, run) in value.split(|&b| b == b'\'').enumerate() {
        if at > 0 {
            out.extend_from_slice(b"\\'");
        }
        if run.iter().all(plain) {
            out.extend_from_slice(run);
        } else {
            quote(run, out);
        }
    }
    out.push(b'\n');
}

/// `unalias [-a] name...`: removes the aliases. `-a` removes all and ignores the names. A name
/// that is not an alias gives status 1 at the end.
pub(super) fn unalias(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    let Some((letters, names)) = options(src, offset, "unalias", args, b"a") else {
        return 2;
    };
    if !letters.is_empty() {
        sh.aliases.clear();
        return 0;
    }
    let mut status = 0;
    for name in names {
        if sh.aliases.remove(name).is_none() {
            let shown = String::from_utf8_lossy(name);
            report(src, offset, format_args!("unalias: {shown} not found"));
            status = 1;
        }
    }
    status
}
