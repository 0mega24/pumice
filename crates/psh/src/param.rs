//! Parameter expansion (XCU 2.6.2).

use std::borrow::Cow;
use std::fmt::Display;

use psh_syntax::{Modifier, ParamOp, Parameter, Subscript, Word};

use crate::array;
use crate::expand::{Mode, Words, expand_operand, expand_single, push_list};
use crate::field::{Field, Origin};
use crate::pattern::Pattern;
use crate::shell::{Flow, Key, ReadOnly, Shell, report};

/// Appends the expansion of `param` to `words`. `quoted` is true inside double quotes or a
/// here-document: the bytes are then not split and not pattern characters.
pub(crate) fn expand_param(
    sh: &mut Shell,
    src: &str,
    param: &Parameter,
    (quoted, mode): (bool, Mode),
    words: &mut Words,
) -> Result<(), Flow> {
    let origin = if quoted { Origin::Quoted } else { Origin::Expanded };
    let key = match &param.subscript {
        None => None,
        Some(_) if sh.options.posix => return fail(src, param, "arrays are off in posix mode"),
        Some(Subscript::Word(word)) => match array::key(sh, src, &param.name, word)? {
            None => return Ok(()), // reported; as in bash, the expansion is empty
            key => key,
        },
        Some(Subscript::At | Subscript::Star) => None,
    };
    match &param.modifier {
        Modifier::Plain if param.subscript.is_none() => match sh.param(&param.name) {
            Some(value) => words.field.push(&value, origin),
            None => check_nounset(sh, src, param)?,
        },
        Modifier::Plain | Modifier::Keys => {
            push_values(sh, src, param, &values(sh, param, key.as_ref()), (quoted, mode), words)?;
        }
        Modifier::Length => {
            let values = values(sh, param, key.as_ref());
            let length = if is_list(param) {
                values.len()
            } else if let Some(value) = values.first() {
                value.len()
            } else {
                check_nounset(sh, src, param)?;
                0
            };
            words.field.push(length.to_string().as_bytes(), origin);
        }
        Modifier::Op { op, word, .. } if op.is_pattern() => {
            let pattern = Pattern::new(&expand_single(sh, src, word)?);
            let values = values(sh, param, key.as_ref());
            let cut: Vec<_> = values.iter().map(|v| Cow::from(cut(&pattern, v, *op))).collect();
            push_values(sh, src, param, &cut, (quoted, mode), words)?;
        }
        Modifier::Op { op, colon, word } => {
            let values = values(sh, param, key.as_ref());
            // Missing is unset, or with `colon` null. Like dash, `$@` and `$*` count as set when
            // there are no positional parameters.
            let missing = match values.as_slice() {
                [] => true,
                [value] => *colon && value.is_empty(),
                _ => false,
            };
            match (op, missing) {
                (ParamOp::Alternative, true) => {}
                (ParamOp::Alternative, false) | (ParamOp::Default, true) => {
                    append_pieces(sh, src, word, (quoted, mode), words)?;
                }
                (ParamOp::Assign, true) => {
                    assign(sh, src, (param, key), word, quoted, &mut words.field)?;
                }
                (ParamOp::Error, true) => return fail_unset(sh, src, param, word),
                _ => push_values(sh, src, param, &values, (quoted, mode), words)?,
            }
        }
    }
    Ok(())
}

/// True for `${a[@]}` and `${a[*]}`.
const fn is_list(param: &Parameter) -> bool {
    matches!(param.subscript, Some(Subscript::At | Subscript::Star))
}

/// The values of `param`: at most one, unless it is a list.
fn values<'a>(sh: &'a Shell, param: &Parameter, key: Option<&Key>) -> Vec<Cow<'a, [u8]>> {
    if param.subscript.is_none() {
        return sh.param(&param.name).into_iter().collect();
    }
    let name = param.name.as_bytes();
    if let Some(key) = key {
        return sh.element(name, key).map(Cow::from).into_iter().collect();
    }
    let Some(value) = sh.vars.get(name).and_then(|var| var.value.as_ref()) else {
        return Vec::new();
    };
    if matches!(param.modifier, Modifier::Keys) {
        return value.keys().into_iter().map(Cow::from).collect();
    }
    value.values().into_iter().map(Cow::from).collect()
}

/// Appends `values`, the values of `param`; an error of `set -u` when there is none.
fn push_values(
    sh: &Shell,
    src: &str,
    param: &Parameter,
    values: &[Cow<'_, [u8]>],
    (quoted, mode): (bool, Mode),
    words: &mut Words,
) -> Result<(), Flow> {
    if values.is_empty() {
        return check_nounset(sh, src, param);
    }
    let at = param.subscript != Some(Subscript::Star);
    push_list(sh, values, at, (quoted, mode), words);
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

/// The error of `set -u` for an unset parameter. `$@`, `$*` and lists are exempt (XCU 2.14 `set`).
fn check_nounset(sh: &Shell, src: &str, param: &Parameter) -> Result<(), Flow> {
    if sh.options.nounset && !is_list(param) && !matches!(param.name.as_str(), "@" | "*") {
        return fail(src, param, "parameter not set");
    }
    Ok(())
}

/// Writes `name: message` and gives the exit of a non-interactive shell (XCU 2.8.1).
fn fail<T>(src: &str, param: &Parameter, message: impl Display) -> Result<T, Flow> {
    report(src, param.span.start, format_args!("{}: {message}", param.name));
    Err(Flow::Fatal(2))
}

/// `${v=word}` for a missing `v`: assigns the expanded word and appends it.
fn assign(
    sh: &mut Shell,
    src: &str,
    (param, key): (&Parameter, Option<Key>),
    word: &Word,
    quoted: bool,
    out: &mut Field,
) -> Result<(), Flow> {
    let is_variable = param.name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_');
    if !is_variable || is_list(param) {
        return fail(src, param, "bad variable name");
    }
    let value = expand_operand(sh, src, word, (Mode::Single, quoted))?.pop().unwrap_or_default();
    let (name, text) = (param.name.as_bytes(), value.parts().0.to_vec());
    let set = match key {
        Some(key) => sh.set_element(name, key, text),
        None => sh.set_var(name, text),
    };
    if let Err(ReadOnly) = set {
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
