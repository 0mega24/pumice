//! Parameter expansion (XCU 2.6.2).

use std::fmt::Display;

use psh_syntax::{Modifier, ParamOp, Parameter, Word};

use crate::expand::{Mode, Words, expand_operand, expand_single};
use crate::field::{Field, Origin};
use crate::pattern::Pattern;
use crate::shell::{Flow, ReadOnly, Shell, report};

/// Appends the expansion of `param` to `words`. `quoted` is true inside double quotes or a
/// here-document: the bytes are then not split and not pattern characters.
pub(crate) fn expand_param(
    sh: &mut Shell,
    src: &str,
    param: &Parameter,
    (quoted, mode): (bool, Mode),
    words: &mut Words,
) -> Result<(), Flow> {
    let out = &mut words.field;
    let origin = if quoted { Origin::Quoted } else { Origin::Expanded };
    match &param.modifier {
        Modifier::Plain => match sh.param(&param.name) {
            Some(value) => out.push(&value, origin),
            None => check_nounset(sh, src, param)?,
        },
        Modifier::Length => {
            let length = if let Some(value) = sh.param(&param.name) {
                value.len()
            } else {
                check_nounset(sh, src, param)?;
                0
            };
            out.push(length.to_string().as_bytes(), origin);
        }
        Modifier::Op { op, colon, word } => match op {
            ParamOp::Default => {
                if !push_present(sh, param, *colon, origin, out) {
                    append_pieces(sh, src, word, (quoted, mode), words)?;
                }
            }
            ParamOp::Assign => {
                if !push_present(sh, param, *colon, origin, out) {
                    assign(sh, src, param, word, quoted, out)?;
                }
            }
            ParamOp::Error => {
                if !push_present(sh, param, *colon, origin, out) {
                    return fail_unset(sh, src, param, word);
                }
            }
            ParamOp::Alternative => {
                // Missing is unset, or with `colon` null. Like dash, `$@` and `$*` count as set
                // when there are no positional parameters.
                if !sh.param(&param.name).is_none_or(|value| *colon && value.is_empty()) {
                    append_pieces(sh, src, word, (quoted, mode), words)?;
                }
            }
            ParamOp::SmallestPrefix
            | ParamOp::LargestPrefix
            | ParamOp::SmallestSuffix
            | ParamOp::LargestSuffix => trim(sh, src, param, *op, word, origin, out)?,
        },
    }
    Ok(())
}

/// Appends the expansion of the word of `${v-word}` or `${v+word}`. Where the result is not one
/// field, a `"$@"` in the word keeps its field breaks.
fn append_pieces(
    sh: &mut Shell,
    src: &str,
    word: &Word,
    (quoted, mode): (bool, Mode),
    words: &mut Words,
) -> Result<(), Flow> {
    let inner = if mode == Mode::Single { Mode::Single } else { Mode::Pieces };
    for (index, piece) in expand_operand(sh, src, word, (inner, quoted))?.iter().enumerate() {
        if index > 0 {
            words.done.push(std::mem::take(&mut words.field));
        }
        words.field.append_word(piece, quoted);
    }
    Ok(())
}

/// Appends the value of `param` when it is set and, with `colon`, not null. False when it is
/// missing, so that the caller uses the word.
fn push_present(
    sh: &Shell,
    param: &Parameter,
    colon: bool,
    origin: Origin,
    out: &mut Field,
) -> bool {
    match sh.param(&param.name) {
        Some(value) if !(colon && value.is_empty()) => {
            out.push(&value, origin);
            true
        }
        _ => false,
    }
}

/// The error of `set -u` for an unset parameter. `$@` and `$*` are exempt (XCU 2.14 `set`).
fn check_nounset(sh: &Shell, src: &str, param: &Parameter) -> Result<(), Flow> {
    if sh.options.nounset && !matches!(param.name.as_str(), "@" | "*") {
        return fail(src, param, "parameter not set");
    }
    Ok(())
}

/// Writes `name: message` and gives the exit of a non-interactive shell (XCU 2.8.1).
fn fail<T>(src: &str, param: &Parameter, message: impl Display) -> Result<T, Flow> {
    report(src, param.span.start, format_args!("{}: {message}", param.name));
    Err(Flow::Exit(2))
}

/// `${v=word}` for a missing `v`: assigns the expanded word and appends it.
fn assign(
    sh: &mut Shell,
    src: &str,
    param: &Parameter,
    word: &Word,
    quoted: bool,
    out: &mut Field,
) -> Result<(), Flow> {
    let is_variable = param.name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_');
    if !is_variable {
        return fail(src, param, "bad variable name");
    }
    let value = expand_operand(sh, src, word, (Mode::Single, quoted))?.pop().unwrap_or_default();
    if let Err(ReadOnly) = sh.set_var(param.name.as_bytes(), value.parts().0.to_vec()) {
        return fail(src, param, "is read only");
    }
    // The assigned text is the result of an expansion: quote removal is done, and the text is
    // split in the same way as the value of a variable.
    out.push(value.parts().0, if quoted { Origin::Quoted } else { Origin::Expanded });
    Ok(())
}

/// `${v?word}` for a missing `v`: writes the word, or a default message when it is empty.
fn fail_unset<T>(sh: &mut Shell, src: &str, param: &Parameter, word: &Word) -> Result<T, Flow> {
    let message = expand_single(sh, src, word)?.into_bytes();
    if message.is_empty() {
        return fail(src, param, "parameter not set");
    }
    fail(src, param, String::from_utf8_lossy(&message))
}

/// `${v%word}`, `${v%%word}`, `${v#word}` and `${v##word}`: appends `v` without the prefix or
/// suffix that the pattern `word` matches.
fn trim(
    sh: &mut Shell,
    src: &str,
    param: &Parameter,
    op: ParamOp,
    word: &Word,
    origin: Origin,
    out: &mut Field,
) -> Result<(), Flow> {
    let pattern = Pattern::new(&expand_single(sh, src, word)?);
    let Some(value) = sh.param(&param.name) else {
        return check_nounset(sh, src, param);
    };
    out.push(cut(&pattern, &value, op), origin);
    Ok(())
}

/// The part of `value` that stays after the removal. A prefix or suffix is tried at each length,
/// the smallest or the largest first.
fn cut<'a>(pattern: &Pattern, value: &'a [u8], op: ParamOp) -> &'a [u8] {
    let mut all = 0..=value.len();
    let prefix = |n: &usize| value.get(..*n).is_some_and(|part| pattern.matches(part));
    let suffix = |n: &usize| value.get(*n..).is_some_and(|part| pattern.matches(part));
    let rest = match op {
        ParamOp::SmallestPrefix => all.find(prefix).and_then(|n| value.get(n..)),
        ParamOp::LargestPrefix => all.rev().find(prefix).and_then(|n| value.get(n..)),
        ParamOp::SmallestSuffix => all.rev().find(suffix).and_then(|n| value.get(..n)),
        ParamOp::LargestSuffix => all.find(suffix).and_then(|n| value.get(..n)),
        ParamOp::Default | ParamOp::Assign | ParamOp::Error | ParamOp::Alternative => None,
    };
    rest.unwrap_or(value)
}

#[cfg(test)]
mod tests;
