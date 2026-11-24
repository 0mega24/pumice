//! Parameter expansion (XCU 2.6.2).

use std::borrow::Cow;
use std::fmt::Display;

use psh_syntax::{Modifier, ParamFlag, ParamOp, Parameter, Subscript, Word};

use crate::array;
use crate::builtin::vars::quote;
use crate::expand::{Mode, Words, expand_operand, expand_single, join_separator, push_list};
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
    let origin = if quoted { Origin::Quoted } else { Origin::Expanded };
    if param.flags.is_some() && sh.options.posix {
        return fail(src, param, "parameter flags are off in posix mode");
    }
    let key = match &param.subscript {
        Some(_) if sh.options.posix => return fail(src, param, "arrays are off in posix mode"),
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
    };
    let values = match &param.modifier {
        Modifier::Plain if param.subscript.is_none() && param.flags().is_empty() => {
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
            let name = param.name.as_bytes();
            let array = param.flags.is_some()
                && matches!(
                    sh.vars.get(name).and_then(|var| var.value.as_ref()),
                    Some(Value::Indexed(_) | Value::Assoc(_))
                );
            let length = if is_list(param) || array { values.len() } else { one };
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
        Modifier::Op { op, colon, word } => {
            let found = values(sh, param, key.as_ref());
            // Missing is unset, or with `colon` null. Like dash, `$@` and `$*` count as set when
            // there are no positional parameters.
            let missing = match found.as_slice() {
                [] => true,
                [value] => *colon && value.is_empty(),
                _ => false,
            };
            match (op, missing) {
                (ParamOp::Alternative, true) => return Ok(()),
                (ParamOp::Alternative, false) | (ParamOp::Default, true) => {
                    if param.flags().is_empty() {
                        return append_pieces(sh, src, word, (quoted, mode), words);
                    }
                    // The flags apply to the word, as to a value.
                    vec![Cow::Owned(expand_single(sh, src, word)?.into_bytes())]
                }
                (ParamOp::Assign, true) if param.flags().is_empty() => {
                    return assign(sh, src, (param, key), word, quoted, &mut words.field);
                }
                (ParamOp::Assign, true) => {
                    assign(sh, src, (param, key.clone()), word, quoted, &mut Field::default())?;
                    values(sh, param, key.as_ref())
                }
                (ParamOp::Error, true) => return fail_unset(sh, src, param, word),
                _ => found,
            }
        }
    };
    // An array that has no element is set.
    if values.is_empty() && !(param.flags.is_some() && sh.vars.contains_key(param.name.as_bytes()))
    {
        return check_nounset(sh, src, param);
    }
    let flags = param.flags();
    // zsh does not split or glob the result of flags, so the bytes are as if quoted.
    let at = if flags.is_empty() {
        param.subscript != Some(Subscript::Star)
    } else {
        !quoted
            || param.subscript == Some(Subscript::At)
            || flags.iter().any(|flag| matches!(flag, ParamFlag::Each | ParamFlag::Split(_)))
    };
    // A value that is joined in the end is joined before the flags quote it.
    let implicit = (mode == Mode::Single || (quoted && !at)).then(|| join_separator(sh));
    let mut values = apply_flags(flags, values, implicit);
    // An empty result of an unquoted expansion is no field.
    if !quoted && !flags.is_empty() {
        values.retain(|value| !value.is_empty());
    }
    push_list(sh, &values, at, (quoted || !flags.is_empty(), mode), words);
    Ok(())
}

/// True for `${a[@]}` and `${a[*]}`.
const fn is_list(param: &Parameter) -> bool {
    matches!(param.subscript, Some(Subscript::At | Subscript::Star))
}

/// The values of `param`: at most one, unless it is a list. With flags, the name of an array is
/// the list of its elements.
fn values<'a>(sh: &'a Shell, param: &Parameter, key: Option<&Key>) -> Vec<Cow<'a, [u8]>> {
    let name = param.name.as_bytes();
    if !param.flags().is_empty() && matches!(name, b"@" | b"*") {
        return sh.positional.iter().map(|arg| Cow::Borrowed(arg.as_slice())).collect();
    }
    let array =
        param.subscript.is_none() && !param.flags().is_empty() && sh.vars.contains_key(name);
    if param.subscript.is_none() && !array {
        return sh.param(&param.name).into_iter().collect();
    }
    if !is_list(param) && !array {
        return key.and_then(|key| sh.element(name, key)).map(Cow::from).into_iter().collect();
    }
    let Some(value) = sh.vars.get(name).and_then(|var| var.value.as_ref()) else {
        return Vec::new();
    };
    let has = |flag| param.flags().contains(&flag);
    // Only an associative array has keys; for the others `k` gives the values.
    let keys = has(ParamFlag::Keys) && matches!(value, Value::Assoc(_));
    let all = has(ParamFlag::Values);
    let keys_only = matches!(param.modifier, Modifier::Keys) || (keys && !all);
    if keys_only {
        return value.keys().into_iter().map(Cow::from).collect();
    }
    if keys {
        let pairs = value.keys().into_iter().zip(value.values());
        return pairs.flat_map(|(k, v)| [Cow::from(k), Cow::from(v)]).collect();
    }
    value.values().into_iter().map(Cow::from).collect()
}

/// A change of one value by a flag.
type Change = fn(&[u8]) -> Vec<u8>;

/// The flags of `${(flags)name}` on `values`: join, then split, then case, then quotes.
fn apply_flags<'a>(
    flags: &[ParamFlag],
    mut values: Vec<Cow<'a, [u8]>>,
    implicit: Option<&[u8]>,
) -> Vec<Cow<'a, [u8]>> {
    for flag in flags {
        if let ParamFlag::Join(sep) = flag {
            values = vec![Cow::Owned(values.join(sep.as_bytes()))];
        }
    }
    for flag in flags {
        if let ParamFlag::Split(sep) = flag {
            // zsh joins an array with spaces before it splits, unless `@`; empty parts go, unless
            // `@`.
            let keep = flags.contains(&ParamFlag::Each);
            let joined = values.join(&b' ');
            let texts: Vec<&[u8]> =
                if keep { values.iter().map(|value| &**value).collect() } else { vec![&joined] };
            let parts: Vec<Vec<u8>> = texts
                .into_iter()
                .flat_map(|text| split_on(text, sep.as_bytes()))
                .filter(|part| keep || !part.is_empty())
                .map(<[u8]>::to_vec)
                .collect();
            values = parts.into_iter().map(Cow::Owned).collect();
        }
    }
    if let Some(sep) = implicit.filter(|_| values.len() > 1) {
        values = vec![Cow::Owned(values.join(sep))];
    }
    // The case and the quotes in a fixed order: `Qq` and `qQ` are the same, as in zsh.
    let passes: [(ParamFlag, Change); 4] = [
        // shortcut: ASCII letters only, when a user needs more.
        (ParamFlag::Upper, <[u8]>::to_ascii_uppercase),
        (ParamFlag::Lower, <[u8]>::to_ascii_lowercase),
        (ParamFlag::Quote, quote_for_input),
        (ParamFlag::Unquote, unquote),
    ];
    for (flag, change) in passes {
        if flags.contains(&flag) {
            values = values.iter().map(|value| Cow::Owned(change(value))).collect();
        }
    }
    values
}

/// The parts of `text` between the separators `sep`.
fn split_on<'a>(text: &'a [u8], sep: &[u8]) -> Vec<&'a [u8]> {
    let (mut parts, mut start, mut at) = (Vec::new(), 0, 0);
    if sep.is_empty() {
        // Characters, or bytes when the text is not UTF-8.
        let chars = std::str::from_utf8(text)
            .map(|s| s.char_indices().filter_map(|(i, c)| text.get(i..i + c.len_utf8())).collect());
        return chars.unwrap_or_else(|_| text.chunks(1).collect());
    }
    while at + sep.len() <= text.len() {
        if text.get(at..at + sep.len()) == Some(sep) {
            parts.extend(text.get(start..at));
            (at, start) = (at + sep.len(), at + sep.len());
        } else {
            at += 1;
        }
    }
    parts.extend(text.get(start..));
    parts
}

/// `q`: backslashes before the characters that are special to the shell; quotes for the empty
/// text and for control characters, which a backslash can not hold.
fn quote_for_input(value: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    if value.is_empty() || value.iter().any(u8::is_ascii_control) {
        quote(value, &mut out);
        return out;
    }
    // `~` and `=` are special at the start of a word only.
    for (index, &b) in value.iter().enumerate() {
        if b"#$^*()|{}[]`?<>;&\"'\\ ".contains(&b) || (index == 0 && b"~=".contains(&b)) {
            out.push(b'\\');
        }
        out.push(b);
    }
    out
}

/// `Q`: removes one level of quotes and backslashes.
fn unquote(value: &[u8]) -> Vec<u8> {
    let (mut out, mut open, mut bytes) = (Vec::new(), None, value.iter().copied());
    while let Some(b) = bytes.next() {
        match (b, open) {
            (b'\\', None) => out.extend(bytes.next()),
            // In double quotes a backslash only quotes these four.
            (b'\\', Some(b'"')) => match bytes.next() {
                Some(next) if b"\\\"$`".contains(&next) => out.push(next),
                Some(next) => out.extend([b'\\', next]),
                None => out.push(b'\\'),
            },
            (b, Some(q)) if b == q => open = None,
            (b'\'' | b'"', None) => open = Some(b),
            _ => out.push(b),
        }
    }
    out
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
