//! Parameter expansion (XCU 2.6.2).

use std::borrow::Cow;
use std::fmt::Display;

use psh_syntax::{Modifier, ParamOp, Parameter, ReplacePlace, Subscript, Word, WordPart};

use crate::array;
use crate::expand::{Mode, Words, expand_operand, expand_single, push_list};
use crate::field::{Field, Origin};
use crate::pattern::Pattern;
use crate::shell::{Flow, Key, Shell, Value, report};

/// Appends the expansion of `param` to `words`. `quoted` is true inside double quotes or a
/// here-document: the bytes are then not split and not pattern characters.
pub(crate) fn expand_param(
    sh: &mut Shell,
    src: &str,
    param: &Parameter,
    (quoted, mode): (bool, Mode),
    words: &mut Words,
) -> Result<(), Flow> {
    if sh.options.posix && is_bash(param) {
        return fail(src, param, "this expansion is off in posix mode");
    }
    let key = subscript_key(sh, src, param)?;
    if !param.indirect {
        return expand_target(sh, src, (param, key), (quoted, mode), words);
    }
    let name = values(sh, param, key.as_ref()).join(&b' ');
    let text = format!("${{{}}}", String::from_utf8_lossy(&name));
    let word = psh_syntax::parse_arithmetic(&text).unwrap_or_default();
    let [
        WordPart::Parameter(target @ Parameter { modifier: Modifier::Plain, indirect: false, .. }),
    ] = word.parts.as_slice()
    else {
        return fail(src, param, "invalid indirect expansion");
    };
    // The spans of `target` are offsets into `text`.
    let key = subscript_key(sh, &text, target)?;
    let modifier = param.modifier.clone();
    let target = Parameter { span: param.span, modifier, ..target.clone() };
    if quoted && !is_at(&target) {
        words.field.mark_quoted();
    }
    expand_target(sh, src, (&target, key), (quoted, mode), words)
}

/// True for a form that is off in posix mode (0034).
const fn is_bash(param: &Parameter) -> bool {
    let posix = matches!(param.modifier, Modifier::Plain | Modifier::Length | Modifier::Op { .. });
    !posix || param.indirect || param.subscript.is_some()
}

/// The element that the subscript of `param` gives.
fn subscript_key(sh: &mut Shell, src: &str, param: &Parameter) -> Result<Option<Key>, Flow> {
    Ok(match &param.subscript {
        Some(Subscript::Word(word)) => {
            let key = array::key(sh, src, &param.name, word)?;
            // A bad subscript is reported: it is an unset element, with no length and no place.
            if key.is_none()
                && matches!(
                    param.modifier,
                    Modifier::Length | Modifier::Op { op: ParamOp::Assign, .. }
                )
            {
                return Err(Flow::Fatal(2));
            }
            key
        }
        Some(Subscript::At | Subscript::Star) | None => None,
    })
}

/// Expands `param`, which is not indirect; `key` is its element.
fn expand_target(
    sh: &mut Shell,
    src: &str,
    (param, key): (&Parameter, Option<Key>),
    (quoted, mode): (bool, Mode),
    words: &mut Words,
) -> Result<(), Flow> {
    let origin = if quoted { Origin::Quoted } else { Origin::Expanded };
    let values = match &param.modifier {
        Modifier::Plain if param.subscript.is_none() && !is_positional(param) => {
            let Some(value) = sh.param(&param.name) else {
                return check_nounset(sh, src, param);
            };
            words.field.push(&value, origin);
            return Ok(());
        }
        Modifier::Plain | Modifier::Keys => values(sh, param, key.as_ref()),
        Modifier::Length => {
            let values = values(sh, param, key.as_ref());
            if values.is_empty() {
                check_nounset(sh, src, param)?;
            }
            let one = values.first().map_or(0, |value| value.len());
            let length = if is_list(param) { values.len() } else { one };
            words.field.push(length.to_string().as_bytes(), origin);
            return Ok(());
        }
        Modifier::Op { op, word, .. } if op.is_pattern() => {
            let pattern = Pattern::new(&expand_single(sh, src, word)?);
            let cut = |value| match value {
                Cow::Borrowed(value) => Cow::Borrowed(cut(&pattern, value, *op)),
                Cow::Owned(value) => Cow::Owned(cut(&pattern, &value, *op).to_vec()),
            };
            values(sh, param, key.as_ref()).into_iter().map(cut).collect()
        }
        Modifier::Case { upper, all, pattern } => {
            let field = expand_single(sh, src, pattern)?;
            let any = field.parts().0.is_empty();
            let pattern = Pattern::new(&field);
            let convert = |(index, byte): (usize, u8)| match byte {
                _ if (index > 0 && !all) || !(any || pattern.matches(&[byte])) => byte,
                _ if *upper => byte.to_ascii_uppercase(),
                _ => byte.to_ascii_lowercase(),
            };
            let values = values(sh, param, key.as_ref()).into_iter();
            values.map(|v| v.iter().copied().enumerate().map(convert).collect()).collect()
        }
        Modifier::Replace { place, pattern, text } => {
            let field = expand_single(sh, src, pattern)?;
            let text = expand_single(sh, src, text)?;
            let pattern = Pattern::new(&field);
            let values = values(sh, param, key.as_ref());
            if field.parts().0.is_empty()
                && matches!(place, ReplacePlace::First | ReplacePlace::All)
            {
                values
            } else {
                let change = |value: Cow<'_, [u8]>| replace(&pattern, &value, *place, &text);
                values.into_iter().map(change).map(Cow::Owned).collect()
            }
        }
        Modifier::Slice { offset, length } => {
            let offset = array::number(sh, src, offset)?;
            let length = match length {
                Some(word) => Some(array::number(sh, src, word)?),
                None => None,
            };
            let part = slice(sh, (param, key.as_ref()), offset, length);
            let Some(values) = part else {
                return fail(src, param, "substring expression < 0");
            };
            values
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
                (ParamOp::Alternative, true) => return Ok(()),
                (ParamOp::Alternative, false) | (ParamOp::Default, true) => {
                    return append_pieces(sh, src, word, (quoted, mode), words);
                }
                (ParamOp::Assign, true) => {
                    return assign(sh, src, (param, key), word, quoted, &mut words.field);
                }
                (ParamOp::Error, true) => return fail_unset(sh, src, param, word),
                _ => values,
            }
        }
    };
    if values.is_empty() {
        return check_nounset(sh, src, param);
    }
    let at = param.subscript != Some(Subscript::Star) && param.name != "*";
    push_list(sh, &values, at, (quoted, mode), words);
    Ok(())
}

/// True for `${a[@]}` and `${a[*]}`.
const fn is_list(param: &Parameter) -> bool {
    matches!(param.subscript, Some(Subscript::At | Subscript::Star))
}

/// True for `$@` and `$*` in the forms that apply to each one of a list. The other forms use the
/// joined value of `Shell::param`.
fn is_positional(param: &Parameter) -> bool {
    matches!(param.name.as_str(), "@" | "*") && is_each(&param.modifier)
}

/// True for a form of `${a[@]}` that gives the result for each element.
const fn is_each(modifier: &Modifier) -> bool {
    match modifier {
        Modifier::Length => false,
        Modifier::Op { op, .. } => op.is_pattern(),
        _ => true,
    }
}

/// True for `$@` (also `${@}`) and `${a[@]}` in these forms, and for an indirect expansion, which
/// can be one.
pub(crate) fn is_at(param: &Parameter) -> bool {
    let at = param.subscript == Some(Subscript::At) || param.name == "@";
    param.indirect || (at && is_each(&param.modifier))
}

/// The values of `param`: at most one, unless it is a list.
fn values<'a>(sh: &'a Shell, param: &Parameter, key: Option<&Key>) -> Vec<Cow<'a, [u8]>> {
    if is_positional(param) {
        return sh.positional.iter().map(|value| Cow::from(value.as_slice())).collect();
    }
    if param.subscript.is_none() {
        return sh.param(&param.name).into_iter().collect();
    }
    let name = param.name.as_bytes();
    if !is_list(param) {
        return key.and_then(|key| sh.element(name, key)).map(Cow::from).into_iter().collect();
    }
    let Some(value) = sh.vars.get(name).and_then(|var| var.value.as_ref()) else {
        return Vec::new();
    };
    if matches!(param.modifier, Modifier::Keys) {
        return value.keys().into_iter().map(Cow::from).collect();
    }
    value.values().into_iter().map(Cow::from).collect()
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
    let place = key.clone().unwrap_or(Key::Index(0));
    if let Err(err) = sh.set_element(name, key, false, text) {
        return fail(src, param, err);
    }
    // The assigned text is the result of an expansion: quote removal is done, and the text is
    // split in the same way as the value of a variable.
    let stored = sh.element(name, &place).unwrap_or_default();
    out.push(stored, if quoted { Origin::Quoted } else { Origin::Expanded });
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

/// `value` with the longest matches of `pattern` at `place` replaced.
fn replace(pattern: &Pattern, value: &[u8], place: ReplacePlace, text: &Field) -> Vec<u8> {
    let mut out = Vec::new();
    let mut at = 0;
    loop {
        let rest = value.get(at..).unwrap_or_default();
        let found = match place {
            ReplacePlace::End => pattern.matches(rest).then_some(rest.len()),
            _ => pattern.longest(rest),
        };
        if let Some(length) = found {
            push_replacement(&mut out, text, rest.get(..length).unwrap_or_default());
            at += length;
        }
        let more = match place {
            ReplacePlace::All => true,
            ReplacePlace::First | ReplacePlace::End => found.is_none(),
            ReplacePlace::Start => false,
        };
        let Some(&byte) = value.get(at).filter(|_| more) else { break };
        if found.is_none() {
            out.push(byte);
            at += 1;
        }
    }
    out.extend_from_slice(value.get(at..).unwrap_or_default());
    out
}

/// Appends the replacement `text`. An unquoted `&` is the matched text; a backslash from an
/// expansion quotes a `&` or a backslash.
fn push_replacement(out: &mut Vec<u8>, text: &Field, matched: &[u8]) {
    let (bytes, origin) = text.parts();
    let mut bytes = bytes.iter().zip(origin).peekable();
    while let Some((&byte, &origin)) = bytes.next() {
        match byte {
            b'&' if origin != Origin::Quoted => out.extend_from_slice(matched),
            b'\\' if origin != Origin::Quoted => {
                out.push(
                    bytes.next_if(|(b, _)| matches!(b, b'&' | b'\\')).map_or(byte, |(&b, _)| b),
                );
            }
            _ => out.push(byte),
        }
    }
}

/// The slice of `param`: of the text of a scalar, or of the elements of a list, by index. `None`
/// when `length` ends it before its start.
fn slice<'a>(
    sh: &'a Shell,
    (param, key): (&Parameter, Option<&Key>),
    offset: i64,
    length: Option<i64>,
) -> Option<Vec<Cow<'a, [u8]>>> {
    if !is_list(param) && !is_positional(param) {
        let mut values = values(sh, param, key);
        for value in &mut values {
            let size = value.len();
            let start = array::position(offset, size).filter(|start| *start <= size);
            let end = match (length, start) {
                (Some(length @ ..0), Some(_)) => array::position(length, size)?,
                (Some(length), Some(start)) => start.saturating_add(usize::try_from(length).ok()?),
                _ => size,
            };
            let start = start.unwrap_or(size);
            *value = Cow::Owned(value.get(start..end.min(size))?.to_vec());
        }
        return Some(values);
    }
    let count = length.map_or(Some(usize::MAX), |length| usize::try_from(length).ok())?;
    let list = values(sh, param, None).into_iter();
    let items: Vec<(usize, Cow<'_, [u8]>)> =
        match sh.vars.get(param.name.as_bytes()).and_then(|var| var.value.as_ref()) {
            Some(Value::Indexed(items)) => items.keys().copied().zip(list).collect(),
            Some(Value::Scalar(_)) => std::iter::once(0).zip(list).collect(),
            // As in bash, the first item of an associative array is also at 0.
            _ if is_list(param) => (1..).zip(list).collect(),
            _ => (0..).zip(std::iter::once(Cow::from(sh.name.as_slice())).chain(list)).collect(),
        };
    let end = items.last().map_or(0, |(last, _)| last + 1);
    let start = array::position(offset, end).unwrap_or(usize::MAX);
    let from = items.into_iter().filter(|(index, _)| *index >= start);
    Some(from.take(count).map(|(_, value)| value).collect())
}
