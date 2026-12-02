//! `declare`, `typeset` and `local`.

use std::collections::BTreeMap;

use super::vars::{double_quote, show_value, split_operand};
use super::{options, write_out};
use crate::policy;
use crate::shell::{Shell, Value, Var, is_name, report};

/// `declare [-aAfFgiprx] [name[=value]...]`: gives the variables a type, attributes and values, or
/// lists them (with `-f` the functions, with `-F` only their names). In a function the variables are
/// local, unless `-g` is there. `local` is the same, but only in a function.
pub(super) fn declare(sh: &mut Shell, src: &str, offset: usize, argv: &[Vec<u8>]) -> u8 {
    let command = String::from_utf8_lossy(argv.first().map_or(&[][..], Vec::as_slice));
    if command == "local" && sh.frames.iter().all(|frame| frame.temporary) {
        report(src, offset, "local: only in a function");
        return 1;
    }
    let rest = argv.get(1..).unwrap_or_default();
    let Some((letters, operands)) = options(src, offset, &command, rest, b"aAfFgiprx") else {
        return 2;
    };
    let names_only = letters.contains(&b'F');
    let functions = names_only || letters.contains(&b'f');
    let mut names = operands.to_vec();
    if operands.is_empty() {
        let function = sh.frames.iter().rfind(|frame| !frame.temporary);
        let frame = function.filter(|_| command == "local");
        let here =
            |name: &Vec<u8>| frame.is_none_or(|f| f.vars.iter().any(|(local, _)| local == name));
        let vars = sh.vars.iter().filter(|(_, var)| letters.iter().all(|&l| has(var, l)));
        let vars = vars.map(|(name, _)| name).filter(|name| here(name));
        names = if functions {
            sh.functions.keys().cloned().collect()
        } else {
            vars.cloned().collect()
        };
        names.sort_unstable();
    }
    let (mut text, mut status) = (Vec::new(), 0);
    for name in &names {
        if names_only {
            if !sh.functions.contains_key(name) {
                status = 1;
                continue;
            }
            let prefix: &[u8] = if operands.is_empty() { b"declare -f " } else { b"" };
            text.extend([prefix, name, b"\n"].concat());
        } else if !operands.is_empty() && !functions && !letters.contains(&b'p') {
            let (variable, value) = split_operand(name);
            let global = letters.contains(&b'g');
            sh.swap_global(variable, global);
            status = status.max(one(sh, src, (offset, &command), &letters, (variable, value)));
            sh.swap_global(variable, global);
        } else if functions && let Some(function) = sh.functions.get(name) {
            let span = function.body.span;
            let body = function.src.get(span.start..span.end).unwrap_or_default();
            text.extend([name, &b"() "[..], body.as_bytes(), b"\n"].concat());
        } else if !functions && let Some(var) = sh.vars.get(name) {
            show(name, var, &mut text);
        } else {
            let name = String::from_utf8_lossy(name);
            report(src, offset, format_args!("{command}: {name}: not found"));
            status = 1;
        }
    }
    status.max(write_out(src, offset, &command, &text))
}

/// Declares the operand `name[=value]`.
fn one(
    sh: &mut Shell,
    src: &str,
    (offset, command): (usize, &str),
    letters: &[u8],
    (name, value): (&[u8], Option<&[u8]>),
) -> u8 {
    let text = String::from_utf8_lossy(name);
    let fail = |message: &str| {
        report(src, offset, format_args!("{command}: {text}: {message}"));
        1
    };
    let on = |letter| letters.contains(&letter);
    if !is_name(name) {
        return fail("bad variable name");
    }
    let refused = policy::variable(sh, name) || on(b'x') && policy::export(sh, name);
    if refused || !on(b'g') && sh.make_local(name).is_err() {
        return fail("is read only");
    }
    let var = sh.vars.entry(name.to_vec()).or_default();
    if var.readonly && b"aAi".iter().any(|&letter| on(letter)) {
        return fail("is read only");
    }
    if on(b'A') && has(var, b'a') || on(b'a') && has(var, b'A') {
        return fail("cannot change the kind of the array");
    }
    if on(b'a') || on(b'A') && !has(var, b'A') {
        let items = var.value.take().map_or_else(BTreeMap::new, Value::into_indexed);
        var.value = Some(if on(b'a') {
            Value::Indexed(items)
        } else {
            Value::Assoc(items.into_values().map(|first| (b"0".to_vec(), first)).collect())
        });
    }
    var.integer |= on(b'i');
    var.exported |= on(b'x');
    if let Some(value) = value
        && let Err(err) = sh.set_var(name, value.to_vec())
    {
        return fail(&err.to_string());
    }
    sh.vars.entry(name.to_vec()).or_default().readonly |= on(b'r');
    0
}

/// True when `var` has the attribute of the option `letter`, and for the other options.
fn has(var: &Var, letter: u8) -> bool {
    match letter {
        b'a' => matches!(var.value, Some(Value::Indexed(_))),
        b'A' => matches!(var.value, Some(Value::Assoc(_))),
        b'i' => var.integer,
        b'r' => var.readonly,
        b'x' => var.exported,
        _ => true,
    }
}

/// The attribute letters of `var`, as `declare -p` and `${v@a}` give them.
pub(crate) fn attributes(var: &Var) -> Vec<u8> {
    b"aAirx".iter().copied().filter(|&letter| has(var, letter)).collect()
}

/// Appends the line of `declare -p`, in the form of bash.
fn show(name: &[u8], var: &Var, out: &mut Vec<u8>) {
    let letters = attributes(var);
    let letters = if letters.is_empty() { &b"-"[..] } else { &letters };
    out.extend([b"declare -", letters, b" ", name].concat());
    if let Some(value) = &var.value {
        show_value(value, double_quote, out);
    }
    out.push(b'\n');
}
