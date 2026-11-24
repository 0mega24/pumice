//! `declare`, `typeset` and `local` (0008 L2).

use std::collections::BTreeMap;

use super::vars::{double_quote, show_value, split_operand};
use super::{options, write_out};
use crate::array::evaluate;
use crate::shell::{Exec, ReadOnly, Shell, Value, Var, is_name, report};

/// `declare [-aAfgiprx] [name[=value]...]`: gives the variables a type, attributes and values, or
/// lists them (with `-f` the functions). In a function the variables are local, unless `-g` is
/// there. `local` is the same, but only in a function.
pub(super) fn declare(sh: &mut Shell, src: &str, offset: usize, argv: &[Vec<u8>]) -> Exec {
    let command = String::from_utf8_lossy(argv.first().map_or(&[][..], Vec::as_slice));
    if command == "local" && sh.frames.is_empty() {
        report(src, offset, "local: only in a function");
        return Ok(1);
    }
    let rest = argv.get(1..).unwrap_or_default();
    let Some((letters, operands)) = options(src, offset, &command, rest, b"aAfgiprx") else {
        return Ok(2);
    };
    let functions = letters.contains(&b'f');
    let mut names = operands.to_vec();
    if operands.is_empty() {
        let frame = sh.frames.last().filter(|_| command == "local");
        let here = |name: &Vec<u8>| frame.is_none_or(|f| f.iter().any(|(local, _)| local == name));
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
        if !operands.is_empty() && !functions && !letters.contains(&b'p') {
            status = status.max(one(sh, src, (offset, &command), &letters, name)?);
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
    Ok(status.max(write_out(src, offset, &command, &text)))
}

/// Declares the operand `name[=value]`.
fn one(
    sh: &mut Shell,
    src: &str,
    (offset, command): (usize, &str),
    letters: &[u8],
    operand: &[u8],
) -> Exec {
    let (name, value) = split_operand(operand);
    let text = String::from_utf8_lossy(name);
    let fail = |message| {
        report(src, offset, format_args!("{command}: {text}: {message}"));
        Ok(1)
    };
    let on = |letter| letters.contains(&letter);
    if !is_name(name) {
        return fail("bad variable name");
    }
    // shortcut: `-g` sets a local variable of the same name; reach the global one when a case needs it.
    if !on(b'g') && sh.make_local(name).is_err() {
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
    if let Some(value) = value {
        let value = evaluate(sh, src, (offset, &text), (None, false), value.to_vec())?;
        if let Err(ReadOnly) = sh.set_var(name, value) {
            return fail("is read only");
        }
    }
    sh.vars.entry(name.to_vec()).or_default().readonly |= on(b'r');
    Ok(0)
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

/// Appends the line of `declare -p`, in the form of bash.
fn show(name: &[u8], var: &Var, out: &mut Vec<u8>) {
    let letters: Vec<u8> = b"aAirx".iter().copied().filter(|&letter| has(var, letter)).collect();
    let letters = if letters.is_empty() { &b"-"[..] } else { &letters };
    out.extend([b"declare -", letters, b" ", name].concat());
    if let Some(value) = &var.value {
        show_value(value, double_quote, out);
    }
    out.push(b'\n');
}
