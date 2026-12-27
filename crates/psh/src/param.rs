//! Parameter expansion (XCU 2.6.2).

use std::borrow::Cow;
use std::fmt::Display;

use psh_syntax::{
    Modifier, ParamFlag, ParamOp, Parameter, ReplacePlace, Subscript, Word, WordPart,
};

use crate::array;
use crate::builtin::vars::quote;
use crate::builtin::{declare, printf};
use crate::expand::{Mode, Words, expand_operand, expand_single, join_separator, push_list};
use crate::field::{Field, Origin};
use crate::pattern::{self, Pattern};
use crate::shell::{Flow, Key, Shell, Value, deeper, fatal};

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
    if !is_plain(param) || param.subscript.is_some() {
        deeper(sh, src, param.span.start, None)?;
    }
    let key = subscript_key(sh, src, param, None)?;
    if !param.indirect {
        return expand_target(sh, src, (param, key), (quoted, mode), words);
    }
    let name = values(sh, param, key.as_ref()).join(&b' ');
    let text = format!("${{{}}}", String::from_utf8_lossy(&name));
    let word = psh_syntax::parse_arithmetic(&text, sh.options.posix).unwrap_or_default();
    let target = match word.parts.as_slice() {
        [WordPart::Parameter(target)] if is_plain(target) => target,
        _ => return fail(src, param, "invalid indirect expansion"),
    };
    let (modifier, flags) = (param.modifier.clone(), param.flags.clone());
    let target = Parameter { span: param.span, modifier, flags, ..Parameter::clone(target) };
    let target_key = subscript_key(sh, src, &target, Some(&name))?;
    if quoted && !is_at(&target) {
        words.field.mark_quoted();
    }
    expand_target(sh, src, (&target, target_key), (quoted, mode), words)
}

/// True for `$name`, `${name}` and `${name[subscript]}`.
pub(crate) fn is_plain(param: &Parameter) -> bool {
    param.modifier == Modifier::Plain && !param.indirect && param.flags.is_none()
}

/// True for a form that is off in posix mode.
const fn is_bash(param: &Parameter) -> bool {
    let posix = matches!(param.modifier, Modifier::Plain | Modifier::Length | Modifier::Op { .. });
    !posix || param.indirect || param.subscript.is_some() || param.flags.is_some()
}

/// The element that the subscript of `param` gives, or with `data` the one that this text names.
fn subscript_key(
    sh: &mut Shell,
    src: &str,
    param: &Parameter,
    data: Option<&[u8]>,
) -> Result<Option<Key>, Flow> {
    Ok(match &param.subscript {
        Some(Subscript::Word(word)) => {
            let key = match data {
                Some(text) => array::data_key(sh, src, (param.span.start, &param.name), text)?,
                None => array::key(sh, src, &param.name, word)?,
            };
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
    if let Some(ParamFlag::Unknown(flag)) =
        param.flags().iter().find(|flag| matches!(flag, ParamFlag::Unknown(_)))
    {
        return fail(src, param, format!("unknown parameter flag `{flag}`"));
    }
    let values = match &param.modifier {
        Modifier::Plain
            if param.subscript.is_none() && param.flags().is_empty() && !is_list(param) =>
        {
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
            let one = values.first().map_or(0, |value| pattern::count(value, sh.options.bytes));
            let length = if is_whole(sh, param) { values.len() } else { one };
            words.field.push(length.to_string().as_bytes(), origin);
            return Ok(());
        }
        Modifier::IsSet => {
            let set = !values(sh, param, key.as_ref()).is_empty()
                || param.subscript.is_none()
                    && sh.vars.get(param.name.as_bytes()).is_some_and(|v| v.value.is_some());
            words.field.push(if set { b"1" } else { b"0" }, origin);
            return Ok(());
        }
        Modifier::Op { op, word, .. } if op.is_pattern() => {
            let pattern = Pattern::new(&expand_single(sh, src, word)?, &sh.options);
            let cut = |value| match value {
                Cow::Borrowed(value) => Cow::Borrowed(cut(&pattern, value, *op)),
                Cow::Owned(value) => Cow::Owned(cut(&pattern, &value, *op).to_vec()),
            };
            values(sh, param, key.as_ref()).into_iter().map(cut).collect()
        }
        Modifier::Case { .. }
        | Modifier::Transform(_)
        | Modifier::Replace { .. }
        | Modifier::Slice { .. } => changed(sh, src, param, key.as_ref())?,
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
        param.subscript == Some(Subscript::At) || param.name == "@"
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

/// The values of a form that changes them. They come first: an operand, which can have an effect,
/// does not change them, and does not run for an unset one.
fn changed(
    sh: &mut Shell,
    src: &str,
    param: &Parameter,
    key: Option<&Key>,
) -> Result<Vec<Cow<'static, [u8]>>, Flow> {
    let found: Vec<_> = values(sh, param, key).into_iter().map(Cow::into_owned).collect();
    let found = match &param.modifier {
        _ if found.is_empty() => found,
        Modifier::Case { upper, all, pattern } => {
            let pattern = expand_single(sh, src, pattern)?;
            let matcher =
                (pattern != Field::default()).then(|| Pattern::new(&pattern, &sh.options));
            found
                .iter()
                .map(|value| change_case(matcher.as_ref(), value, (*upper, *all), sh.options.bytes))
                .collect()
        }
        Modifier::Transform(op) => transform(sh, src, param, *op, &found)?,
        Modifier::Replace { place, pattern, text } => {
            let matcher = Pattern::new(&expand_single(sh, src, pattern)?, &sh.options);
            let by = expand_single(sh, src, text)?;
            found.iter().map(|value| replace(&matcher, value, *place, &by)).collect()
        }
        Modifier::Slice { offset, length } => {
            slice(sh, src, (param, found), (offset, length.as_ref()))?
        }
        Modifier::Plain
        | Modifier::Length
        | Modifier::Keys
        | Modifier::IsSet
        | Modifier::Op { .. } => found,
    };
    Ok(found.into_iter().map(Cow::Owned).collect())
}

/// `${name@op}` on the values `found`. `P` is not supported: psh has no prompt escapes of bash.
fn transform(
    sh: &Shell,
    src: &str,
    param: &Parameter,
    op: char,
    found: &[Vec<u8>],
) -> Result<Vec<Vec<u8>>, Flow> {
    let var = sh.vars.get(param.name.as_bytes());
    let each = |change: fn(&[u8]) -> Vec<u8>| found.iter().map(|v| change(v)).collect();
    Ok(match op {
        'E' => each(|value| {
            let mut out = Vec::new();
            printf::unescape(value, &mut out, printf::Style::Bash);
            out
        }),
        'U' => each(upper),
        'L' => each(lower),
        'u' => each(|value| {
            let first = std::str::from_utf8(value).ok().and_then(|t| t.chars().next());
            let at = first.map_or(1, char::len_utf8);
            let (head, tail) = value.split_at_checked(at).unwrap_or_default();
            [upper(head), tail.to_vec()].concat()
        }),
        'a' => vec![var.map_or_else(Vec::new, declare::attributes)],
        'A' => {
            let Some(var) = var else { return Ok(Vec::new()) };
            let letters = declare::attributes(var);
            let mut out = if letters.is_empty() && param.subscript.is_none() {
                param.name.clone().into_bytes()
            } else {
                let letters = if letters.is_empty() { b"-".to_vec() } else { letters };
                [b"declare -", &letters[..], b" ", param.name.as_bytes()].concat()
            };
            if let Some(value) = found.first() {
                out.push(b'=');
                out.extend(bash_quote(value));
            }
            vec![out]
        }
        'K' | 'k' if is_list(param) => {
            let Some(value @ (Value::Indexed(_) | Value::Assoc(_))) =
                var.and_then(|v| v.value.as_ref())
            else {
                return Ok(found.iter().map(|v| bash_quote(v)).collect());
            };
            let pairs = value.keys().into_iter().zip(value.values());
            if op == 'k' {
                pairs.flat_map(|(k, v)| [k, v.to_vec()]).collect()
            } else {
                vec![
                    pairs
                        .map(|(k, v)| [&k[..], b" \"", v, b"\""].concat())
                        .collect::<Vec<_>>()
                        .join(&b' '),
                ]
            }
        }
        'Q' | 'K' => each(bash_quote),
        'k' => each(<[u8]>::to_vec),
        _ => return fail(src, param, format!("`@{op}` is not supported")),
    })
}

/// `value` quoted for reuse as bash does it: `'text'`, and `$'text'` when it has a control
/// character.
fn bash_quote(value: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    if value.iter().any(u8::is_ascii_control) {
        out.extend(b"$'");
        for &b in value {
            match b {
                b'\\' | b'\'' => out.extend([b'\\', b]),
                b'\n' => out.extend(b"\\n"),
                b'\t' => out.extend(b"\\t"),
                b if b.is_ascii_control() => out.extend(format!("\\{b:03o}").bytes()),
                b => out.push(b),
            }
        }
        out.push(b'\'');
        return out;
    }
    out.push(b'\'');
    for &b in value {
        out.extend(if b == b'\'' { &b"'\\''"[..] } else { std::slice::from_ref(&b) });
    }
    out.push(b'\'');
    out
}

/// True for `${a[@]}` and `${a[*]}`, and for `$@` and `$*` in the forms that give the result for each
/// one. The other forms of these use the joined value of `Shell::param`.
fn is_list(param: &Parameter) -> bool {
    matches!(param.subscript, Some(Subscript::At | Subscript::Star))
        || (matches!(param.name.as_str(), "@" | "*") && is_each(&param.modifier))
}

/// True for a list, and for the name of an array with flags, which is its elements (zsh).
fn is_whole(sh: &Shell, param: &Parameter) -> bool {
    let var = sh.vars.get(param.name.as_bytes()).and_then(|var| var.value.as_ref());
    let array = matches!(var, Some(Value::Indexed(_) | Value::Assoc(_)));
    is_list(param) || (array && param.subscript.is_none() && param.flags.is_some())
}

/// True for a form of `${a[@]}` that gives the result for each element.
const fn is_each(modifier: &Modifier) -> bool {
    !matches!(modifier, Modifier::Length | Modifier::IsSet)
        && !matches!(modifier, Modifier::Op { op, .. } if !op.is_pattern())
}

/// True for `$@` (also `${@}`) and `${a[@]}` in these forms, and for an indirect expansion, which
/// can be one.
pub(crate) fn is_at(param: &Parameter) -> bool {
    let elements = param.subscript == Some(Subscript::At) || param.name == "@";
    let at = elements || param.flags().contains(&ParamFlag::Each);
    param.indirect || (at && is_each(&param.modifier))
}

/// The values of `param`: at most one, unless it is a list. With flags, the name of an array is
/// the list of its elements.
fn values<'a>(sh: &'a Shell, param: &Parameter, key: Option<&Key>) -> Vec<Cow<'a, [u8]>> {
    let name = param.name.as_bytes();
    let flags = param.flags.is_some();
    if matches!(name, b"@" | b"*") && (flags || is_list(param)) {
        let zero = matches!(param.modifier, Modifier::Slice { .. }).then_some(&sh.name);
        let args = zero.into_iter().chain(&sh.positional);
        return args.map(|arg| Cow::from(arg.as_slice())).collect();
    }
    let array = param.subscript.is_none() && flags && sh.vars.contains_key(name);
    if param.subscript.is_none() && !array {
        return sh.param(&param.name).into_iter().collect();
    }
    if let Some(Key::Found(at)) = key {
        return vec![Cow::from(at.to_string().into_bytes())];
    }
    if !is_list(param) && !array {
        return key.and_then(|key| sh.element(name, key)).map(Cow::from).into_iter().collect();
    }
    if let Some(items) = sh.call_items(name) {
        let items = items.map(Cow::from);
        if matches!(param.modifier, Modifier::Keys) {
            return (0..items.count()).map(|i| Cow::from(i.to_string().into_bytes())).collect();
        }
        return items.collect();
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

/// `value` in upper case, one character for each character as in zsh: `ß` has no single one and
/// stays. A value that is not UTF-8 changes in ASCII only.
fn upper(value: &[u8]) -> Vec<u8> {
    let one = |c: char| {
        let mut all = c.to_uppercase();
        all.next().filter(|_| all.next().is_none()).unwrap_or(c)
    };
    std::str::from_utf8(value).map_or_else(
        |_| value.to_ascii_uppercase(),
        |text| text.chars().map(one).collect::<String>().into_bytes(),
    )
}

/// `value` in lower case, as `upper` does it. The first character of a longer form is the single
/// one (`İ` gives `i`).
fn lower(value: &[u8]) -> Vec<u8> {
    let one = |c: char| c.to_lowercase().next().unwrap_or(c);
    std::str::from_utf8(value).map_or_else(
        |_| value.to_ascii_lowercase(),
        |text| text.chars().map(one).collect::<String>().into_bytes(),
    )
}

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
        (ParamFlag::Upper, upper),
        (ParamFlag::Lower, lower),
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
pub(crate) fn quote_for_input(value: &[u8]) -> Vec<u8> {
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
    let inner = if mode == Mode::Fields { Mode::Pieces } else { mode };
    for (index, piece) in expand_operand(sh, src, word, (inner, quoted))?.iter().enumerate() {
        if index > 0 {
            words.done.push(std::mem::take(&mut words.field));
        }
        words.field.append_word(piece, quoted);
    }
    Ok(())
}

/// The error of `set -u` for an unset parameter. Lists are exempt (XCU 2.14 `set`).
fn check_nounset(sh: &Shell, src: &str, param: &Parameter) -> Result<(), Flow> {
    if sh.options.nounset && !is_list(param) {
        return fail(src, param, "parameter not set");
    }
    Ok(())
}

/// Writes `name: message` and gives the exit of a non-interactive shell (XCU 2.8.1).
fn fail<T>(src: &str, param: &Parameter, message: impl Display) -> Result<T, Flow> {
    fatal(src, param.span.start, format_args!("{}: {message}", param.name))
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
    let ascii = value.is_ascii() || pattern.literal();
    let prefix = |n: &usize| {
        (ascii || pattern::starts(value, *n, pattern.bytes()))
            && value.get(..*n).is_some_and(|part| pattern.matches(part))
    };
    let suffix = |n: &usize| {
        (ascii || pattern::starts(value, *n, pattern.bytes()))
            && value.get(*n..).is_some_and(|part| pattern.matches(part))
    };
    let rest = match op {
        ParamOp::SmallestPrefix => all.find(prefix).and_then(|n| value.get(n..)),
        ParamOp::LargestPrefix => all.rev().find(prefix).and_then(|n| value.get(n..)),
        ParamOp::SmallestSuffix => all.rev().find(suffix).and_then(|n| value.get(..n)),
        ParamOp::LargestSuffix => all.find(suffix).and_then(|n| value.get(..n)),
        ParamOp::Default | ParamOp::Assign | ParamOp::Error | ParamOp::Alternative => None,
    };
    rest.unwrap_or(value)
}

/// Changes the case of the first character or of `all`, where no `pattern` matches each character.
fn change_case(
    pattern: Option<&Pattern>,
    value: &[u8],
    (to_upper, all): (bool, bool),
    bytes: bool,
) -> Vec<u8> {
    let mut out = Vec::with_capacity(value.len());
    let mut rest = value;
    while !rest.is_empty() {
        let (one, tail) = rest.split_at(pattern::decode(rest, bytes).1);
        let change = (all || out.is_empty()) && pattern.is_none_or(|p| p.matches(one));
        out.extend(match change {
            true if to_upper => upper(one),
            true => lower(one),
            false => one.to_vec(),
        });
        rest = tail;
    }
    out
}

/// `value` with the longest matches of `pattern` at `place` replaced.
fn replace(pattern: &Pattern, value: &[u8], place: ReplacePlace, text: &Field) -> Vec<u8> {
    let mut out = Vec::new();
    let mut at = 0;
    if value.is_empty() && place != ReplacePlace::End && !pattern.takes_empty() {
        return out;
    }
    while let Some(rest) = value.get(at..) {
        let found = match place {
            ReplacePlace::End => pattern.matches(rest).then_some(rest.len()),
            ReplacePlace::Start => pattern.longest(rest),
            // An empty pattern matches only at the start or the end; a group that matches the empty
            // text matches before each character.
            ReplacePlace::First | ReplacePlace::All => pattern.longest(rest).filter(|length| {
                *length > 0 || value.is_empty() || pattern.grouped() && !rest.is_empty()
            }),
        };
        if let Some(length) = found {
            push_replacement(&mut out, text, rest.get(..length).unwrap_or_default());
            at += length;
        }
        if place == ReplacePlace::Start
            || (found.is_some() && (place != ReplacePlace::All || at == value.len()))
        {
            break;
        }
        if found.is_none_or(|length| length == 0) {
            let (one, _) = rest.split_at(pattern::decode(rest, pattern.bytes()).1);
            out.extend(one);
            at += one.len().max(1);
        }
    }
    out.extend_from_slice(value.get(at..).unwrap_or_default());
    out
}

/// Appends the replacement `text`. An unquoted `&` is the matched text; a backslash from an
/// expansion quotes a `&` or a backslash.
fn push_replacement(out: &mut Vec<u8>, text: &Field, matched: &[u8]) {
    let (bytes, origins) = text.parts();
    let mut bytes = bytes.iter().zip(origins).peekable();
    while let Some((&byte, &origin)) = bytes.next() {
        match byte {
            b'&' if origin != Origin::Quoted => out.extend_from_slice(matched),
            b'\\' if origin != Origin::Quoted => {
                let next = bytes.next_if(|(b, _)| matches!(b, b'&' | b'\\'));
                out.push(next.map_or(byte, |(&b, _)| b));
            }
            _ => out.push(byte),
        }
    }
}

/// The slice of the values `found` of `param`: of the text of a scalar, or of the elements of a list,
/// by index. A start after the end gives nothing, and the length is then not evaluated.
fn slice(
    sh: &mut Shell,
    src: &str,
    (param, found): (&Parameter, Vec<Vec<u8>>),
    (offset, length): (&Word, Option<&Word>),
) -> Result<Vec<Vec<u8>>, Flow> {
    let list = is_whole(sh, param);
    let positional = is_list(param) && param.subscript.is_none();
    let indexes: Vec<usize> = match sh.vars.get(param.name.as_bytes()).map(|var| &var.value) {
        Some(Some(Value::Indexed(items))) if list => items.keys().copied().collect(),
        _ if sh.call_items(param.name.as_bytes()).is_some() => (0..found.len()).collect(),
        // As in bash, the first item of an associative array is also at 0.
        _ => (usize::from(list && !positional)..).take(found.len()).collect(),
    };
    let text = found.first().map_or(0, |value| pattern::count(value, sh.options.bytes));
    let end = if list { indexes.last().map_or(0, |last| last + 1) } else { text };
    let start = array::position(array::number(sh, src, offset)?, end);
    let limit = end + usize::from(!list || positional);
    let Some(start) = start.filter(|start| *start < limit) else {
        return Ok(if list { Vec::new() } else { vec![Vec::new()] });
    };
    let length = length.map(|word| array::number(sh, src, word)).transpose()?;
    let bad = || fail(src, param, "substring expression < 0");
    let count = length.map_or(Some(usize::MAX), |length| usize::try_from(length).ok());
    if list {
        let Some(count) = count else { return bad() };
        let from = indexes.into_iter().zip(found).filter(|(index, _)| *index >= start);
        return Ok(from.take(count).map(|(_, value)| value).collect());
    }
    let stop = count.map(|count| start.saturating_add(count).min(end));
    let stop = stop.or_else(|| array::position(length?, end));
    let bytes = |value: &[u8], at| pattern::offset(value, at, sh.options.bytes);
    let part = found.first().and_then(|value| value.get(bytes(value, start)..bytes(value, stop?)));
    part.map_or_else(bad, |part| Ok(vec![part.to_vec()]))
}
