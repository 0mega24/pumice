//! The built-ins that work on variables, options and positional parameters: `export`, `readonly`,
//! `unset`, `shift` and `set` (XCU 2.15).

use super::{fail, write_out};
use crate::shell::{Exec, Flow, Key, Shell, Value, Var, is_name, report};
use crate::{array, policy};

/// The attribute that `export` and `readonly` give.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Attribute {
    Export,
    Readonly,
}

impl Attribute {
    const fn name(self) -> &'static str {
        match self {
            Self::Export => "export",
            Self::Readonly => "readonly",
        }
    }

    fn has(self, var: &Var) -> bool {
        match self {
            Self::Export => var.exported,
            Self::Readonly => var.readonly,
        }
    }
}

fn illegal_option(src: &str, offset: usize, command: &str, option: &[u8]) -> Exec {
    let option = String::from_utf8_lossy(option);
    fail(src, offset, format_args!("{command}: Illegal option {option}"))
}

/// The error of `set +r` and `set +o restricted` in restricted mode.
fn locked(src: &str, offset: usize) -> Exec {
    report(src, offset, "set: restricted mode can not be turned off");
    Err(Flow::Error(1))
}

/// `value` in single quotes, so that the shell reads it back as the same text (XCU 2.2.2).
pub(crate) fn quote(value: &[u8], out: &mut Vec<u8>) {
    out.push(b'\'');
    for &b in value {
        if b == b'\'' {
            out.extend_from_slice(b"'\"'\"'");
        } else {
            out.push(b);
        }
    }
    out.push(b'\'');
}

/// `value` in double quotes, as bash shows it.
pub(super) fn double_quote(value: &[u8], out: &mut Vec<u8>) {
    out.push(b'"');
    for &b in value {
        if b"\"\\$`".contains(&b) {
            out.push(b'\\');
        }
        out.push(b);
    }
    out.push(b'"');
}

/// Appends `=` and the value, a scalar with `quote`, an array as a literal in the form of bash.
pub(super) fn show_value(value: &Value, quote: fn(&[u8], &mut Vec<u8>), out: &mut Vec<u8>) {
    out.push(b'=');
    if let Value::Scalar(text) = value {
        return quote(text, out);
    }
    let assoc = matches!(value, Value::Assoc(_));
    let word = |b: &u8| b.is_ascii_alphanumeric() || b"_./-+,:@%".contains(b);
    out.push(b'(');
    for (index, (key, item)) in value.keys().iter().zip(value.values()).enumerate() {
        out.extend_from_slice(if index > 0 && !assoc { b" [" } else { b"[" });
        if !key.is_empty() && key.iter().all(word) {
            out.extend_from_slice(key);
        } else {
            double_quote(key, out);
        }
        out.extend_from_slice(b"]=");
        double_quote(item, out);
        if assoc {
            out.push(b' ');
        }
    }
    out.push(b')');
}

/// The name and the value of an operand `name[=value]`.
pub(super) fn split_operand(operand: &[u8]) -> (&[u8], Option<&[u8]>) {
    match operand.iter().position(|&b| b == b'=') {
        Some(at) => (operand.get(..at).unwrap_or_default(), operand.get(at + 1..)),
        None => (operand, None),
    }
}

/// The variables by name, in byte order.
fn sorted(sh: &Shell) -> Vec<(&Vec<u8>, &Var)> {
    let mut vars: Vec<_> = sh.vars.iter().collect();
    vars.sort_unstable_by_key(|&(name, _)| name);
    vars
}

/// Skips the options `-p` and `--` at the start of `args`. Gives the operands and whether `-p`
/// was there.
fn print_option<'a>(
    src: &str,
    offset: usize,
    attr: Attribute,
    args: &'a [Vec<u8>],
) -> Result<(&'a [Vec<u8>], bool), Flow> {
    let mut print = false;
    let mut rest = args;
    while let Some((arg, tail)) = rest.split_first() {
        match arg.as_slice() {
            b"--" => return Ok((tail, print)),
            b"-p" => print = true,
            [b'-', ..] if arg.len() > 1 => {
                illegal_option(src, offset, attr.name(), arg)?;
            }
            _ => break,
        }
        rest = tail;
    }
    Ok((rest, print))
}

/// `export [-p] [name[=value]...]` and `readonly [-p] [name[=value]...]`: gives the attribute to
/// the variables, or lists the variables that have it.
pub(super) fn declare(
    sh: &mut Shell,
    src: &str,
    offset: usize,
    attr: Attribute,
    args: &[Vec<u8>],
) -> Exec {
    let (operands, print) = print_option(src, offset, attr, args)?;
    if print || operands.is_empty() {
        let mut out = Vec::new();
        for (name, var) in sorted(sh).into_iter().filter(|(_, var)| attr.has(var)) {
            out.extend_from_slice(attr.name().as_bytes());
            out.push(b' ');
            out.extend_from_slice(name);
            if let Some(value) = &var.value {
                show_value(value, quote, &mut out);
            }
            out.push(b'\n');
        }
        return Ok(write_out(src, offset, attr.name(), &out));
    }
    for operand in operands {
        let (name, value) = split_operand(operand);
        if !is_name(name) {
            let name = String::from_utf8_lossy(name);
            return fail(src, offset, format_args!("{}: {name}: bad variable name", attr.name()));
        }
        if policy::variable(sh, name) || attr == Attribute::Export && policy::export(sh, name) {
            return Ok(1);
        }
        if let Some(value) = value
            && let Err(err) = sh.set_var(name, value.to_vec())
        {
            let name = String::from_utf8_lossy(name);
            return fail(src, offset, format_args!("{}: {name}: {err}", attr.name()));
        }
        let var = sh.vars.entry(name.to_vec()).or_default();
        match attr {
            Attribute::Export => var.exported = true,
            Attribute::Readonly => var.readonly = true,
        }
    }
    Ok(0)
}

/// `unset [-fv] name...`: removes the variables, or with `-f` the functions, called `name`. A
/// `name[subscript]` removes an element (bash); one that is not valid gives status 1.
pub(super) fn unset(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> Exec {
    let mut functions = false;
    let mut rest = args;
    while let Some((arg, tail)) = rest.split_first() {
        match arg.as_slice() {
            b"--" => {
                rest = tail;
                break;
            }
            [b'-', letters @ ..] if !letters.is_empty() => {
                for &letter in letters {
                    match letter {
                        b'f' => functions = true,
                        b'v' => functions = false,
                        _ => return illegal_option(src, offset, "unset", arg),
                    }
                }
            }
            _ => break,
        }
        rest = tail;
    }
    let mut status = 0;
    for name in rest {
        if !functions
            && !sh.options.posix
            && let Some((base, subscript)) = array::split_element(name)
        {
            let value = sh.vars.get(base.as_bytes()).and_then(|var| var.value.as_ref());
            if matches!(subscript, "@]" | "*]") && !matches!(value, Some(Value::Assoc(_))) {
                if let Some(Value::Scalar(_)) = value {
                    report(src, offset, format_args!("unset: {base}: not an array"));
                    status = 1;
                } else if value.is_some() && sh.make_array(base.as_bytes(), false).is_err() {
                    return fail(src, offset, format_args!("unset: {base}: is read only"));
                }
                continue;
            }
            // `FUNCNAME[i]` is a call of the stack; it goes, and its caller's call goes at the
            // return, as in bash.
            let shown = sh.call_items(base.as_bytes()).filter(|_| base == "FUNCNAME");
            if let Some(shown) = shown.map(Iterator::count) {
                let index = match array::data_key(sh, src, (offset, base), name)? {
                    Some(Key::Index(index)) if index < shown => {
                        sh.calls.len().checked_sub(1 + index)
                    }
                    _ => None,
                };
                if let Some(at) = index {
                    drop(sh.calls.remove(at));
                }
                continue;
            }
            match array::data_key(sh, src, (offset, base), name)? {
                Some(key) if sh.unset_element(base.as_bytes(), &key).is_err() => {
                    return fail(src, offset, format_args!("unset: {base}: is read only"));
                }
                Some(_) => {}
                None => status = 1,
            }
            continue;
        }
        if !is_name(name) {
            let name = String::from_utf8_lossy(name);
            return fail(src, offset, format_args!("unset: {name}: bad variable name"));
        }
        // As in bash: `BASH_SOURCE` stays, and `FUNCNAME` is plain from then on.
        if !functions && !sh.options.posix {
            if name == b"BASH_SOURCE" {
                report(src, offset, "unset: BASH_SOURCE: cannot unset");
                status = 1;
                continue;
            }
            sh.plain_funcname |= name == b"FUNCNAME";
        }
        // The innermost scope with a local of this name; `called` when a function runs above it.
        let mut called = false;
        let local = sh.frames.iter_mut().rev().find_map(|frame| {
            let at = frame.vars.iter().position(|(local, _)| local == name);
            called |= at.is_none() && !frame.temporary;
            Some((at?, frame))
        });
        let writable = !sh.vars.get(name).is_some_and(|var| var.readonly);
        if functions {
            drop(sh.functions.remove(name));
        } else if !sh.options.posix
            && writable
            && called
            && let Some((at, frame)) = local
        {
            // A local of a caller goes away, and the variable that it hid is seen again (0038).
            let (key, hidden) = frame.vars.remove(at);
            if key == b"OPTIND" {
                sh.getopts = frame.getopts.take().unwrap_or(sh.getopts);
            }
            sh.restore_var(&key, hidden);
        } else if sh.unset_var(name).is_err() {
            let name = String::from_utf8_lossy(name);
            return fail(src, offset, format_args!("unset: {name}: is read only"));
        }
    }
    Ok(status)
}

/// `shift [n]`: removes the first `n` positional parameters (one by default).
pub(super) fn shift(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> Exec {
    let count = match args.first().map(|arg| (arg, parse_count(arg))) {
        None => 1,
        Some((_, Some(count))) => count,
        Some((arg, None)) => {
            let arg = String::from_utf8_lossy(arg);
            return fail(src, offset, format_args!("shift: Illegal number: {arg}"));
        }
    };
    if count > sh.positional.len() {
        return fail(src, offset, "shift: can't shift that many");
    }
    drop(sh.positional.drain(..count));
    Ok(0)
}

/// The value of a non-empty run of decimal digits.
fn parse_count(arg: &[u8]) -> Option<usize> {
    if arg.is_empty() {
        return None;
    }
    arg.iter().try_fold(0_usize, |acc, &b| {
        let digit = usize::from(b.is_ascii_digit().then(|| b - b'0')?);
        acc.checked_mul(10)?.checked_add(digit)
    })
}

/// `set [-abCefhmnuvx] [+abCefhmnuvx] [-o name] [+o name] [--] [argument...]`: changes the
/// options and the positional parameters. With no operands it lists the variables.
pub(super) fn set(sh: &mut Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> Exec {
    if args.is_empty() {
        let mut out = Vec::new();
        for (name, var) in sorted(sh) {
            let Some(value) = &var.value else {
                continue;
            };
            out.extend_from_slice(name);
            show_value(value, quote, &mut out);
            out.push(b'\n');
        }
        return Ok(write_out(src, offset, "set", &out));
    }
    let mut replace = false;
    let mut index = 0;
    while let Some(arg) = args.get(index) {
        match arg.as_slice() {
            b"--" => {
                replace = true;
                index += 1;
                break;
            }
            // `-` and `+` end the options but, unlike `--`, keep `$@` when no operand follows.
            b"-" | b"+" => {
                if arg == b"-" {
                    sh.options.verbose = false;
                    sh.options.xtrace = false;
                }
                index += 1;
                break;
            }
            [sign @ (b'-' | b'+'), letters @ ..] => {
                let on = *sign == b'-';
                for &letter in letters {
                    if letter == b'o' {
                        index += 1;
                        let Some(name) = args.get(index) else {
                            let table = sh.options.table(!on);
                            return Ok(write_out(src, offset, "set", table.as_bytes()));
                        };
                        if !sh.options.set_named(name, on) {
                            if sh.options.restricted && name == b"restricted" {
                                return locked(src, offset);
                            }
                            let name = String::from_utf8_lossy(name);
                            return fail(
                                src,
                                offset,
                                format_args!("set: Illegal option -o {name}"),
                            );
                        }
                    } else if !sh.options.set(letter, on) {
                        if sh.options.restricted && letter == b'r' {
                            return locked(src, offset);
                        }
                        let option = [*sign, letter];
                        return illegal_option(src, offset, "set", &option);
                    }
                }
                index += 1;
            }
            _ => break,
        }
    }
    let operands = args.get(index..).unwrap_or_default();
    if replace || !operands.is_empty() {
        sh.positional = operands.to_vec();
    }
    Ok(0)
}
