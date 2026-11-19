//! The built-ins that work on variables, options and positional parameters: `export`, `readonly`,
//! `unset`, `shift` and `set` (XCU 2.15).

use std::io::{self, Write};

use crate::shell::{Exec, Flow, Options, Shell, Var, is_name, report, unsupported};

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

/// Reports a special built-in error: the shell exits with status 2 (XCU 2.8.1).
fn fail(src: &str, offset: usize, message: impl std::fmt::Display) -> Exec {
    report(src, offset, message);
    Err(Flow::Exit(2))
}

fn illegal_option(src: &str, offset: usize, command: &str, option: &[u8]) -> Exec {
    let option = String::from_utf8_lossy(option);
    fail(src, offset, format_args!("{command}: Illegal option {option}"))
}

/// Writes `text` to standard output in one call. Gives 1 when that fails.
fn write_out(text: &[u8]) -> u8 {
    let mut out = io::stdout();
    u8::from(out.write_all(text).and_then(|()| out.flush()).is_err())
}

/// `value` in single quotes, so that the shell reads it back as the same text (XCU 2.2.2).
fn quote(value: &[u8], out: &mut Vec<u8>) {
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
                out.push(b'=');
                quote(value, &mut out);
            }
            out.push(b'\n');
        }
        return Ok(write_out(&out));
    }
    for operand in operands {
        let (name, value) = match operand.iter().position(|&b| b == b'=') {
            Some(at) => {
                (operand.get(..at).unwrap_or_default(), operand.get(at + 1..).map(<[u8]>::to_vec))
            }
            None => (operand.as_slice(), None),
        };
        if !is_name(name) {
            let name = String::from_utf8_lossy(name);
            return fail(src, offset, format_args!("{}: {name}: bad variable name", attr.name()));
        }
        if let Some(value) = value
            && sh.set_var(name, value).is_err()
        {
            let name = String::from_utf8_lossy(name);
            return fail(src, offset, format_args!("{}: {name}: is read only", attr.name()));
        }
        let var = sh.vars.entry(name.to_vec()).or_default();
        match attr {
            Attribute::Export => var.exported = true,
            Attribute::Readonly => var.readonly = true,
        }
    }
    Ok(0)
}

/// `unset [-fv] name...`: removes the variables, or with `-f` the functions, called `name`.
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
    for name in rest {
        if !is_name(name) {
            let name = String::from_utf8_lossy(name);
            return fail(src, offset, format_args!("unset: {name}: bad variable name"));
        }
        if functions {
            drop(sh.functions.remove(name));
        } else if sh.unset_var(name).is_err() {
            let name = String::from_utf8_lossy(name);
            return fail(src, offset, format_args!("unset: {name}: is read only"));
        }
    }
    Ok(0)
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
            out.push(b'=');
            quote(value, &mut out);
            out.push(b'\n');
        }
        return Ok(write_out(&out));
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
                            return unsupported(src, offset, "set -o with no name");
                        };
                        let Some(named) = Options::letter_of(name) else {
                            let name = String::from_utf8_lossy(name);
                            return fail(
                                src,
                                offset,
                                format_args!("set: Illegal option -o {name}"),
                            );
                        };
                        sh.options.set(named, on);
                    } else if !sh.options.set(letter, on) {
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
