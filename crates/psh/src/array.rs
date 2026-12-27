//! Assignments and the subscripts of arrays.

use psh_syntax::{ArrayItem, Assignment, AssignmentValue, Word, WordPart};

use crate::arith::{self, BAD_SUBSCRIPT, NOT_SET, Num};
use crate::brace;
use crate::expand::{Mode, expand_assignment, expand_operand};
use crate::field::{Field, Origin};
use crate::param::is_plain;
use crate::pattern::Pattern;
use crate::shell::{Flow, Key, Refused, Shell, Value, is_name, report};

/// An expanded item of an array literal, or the value of another assignment.
pub(crate) struct Item {
    key: Option<Vec<u8>>,
    append: bool,
    pub(crate) value: Vec<u8>,
}

/// The error of an L2 form of `assignment` in posix mode.
pub(crate) fn check_posix(sh: &Shell, src: &str, assignment: &Assignment) -> Result<(), Flow> {
    if sh.options.posix && (assignment.append || !assignment.is_scalar()) {
        report(src, assignment.span.start, "arrays and `+=` are off in posix mode");
        return Err(Flow::Fatal(2));
    }
    Ok(())
}

/// Expands the value of `assignment`: one item, unless it is an array literal. An item of a literal
/// with no key can give more than one value.
pub(crate) fn expand_value(
    sh: &mut Shell,
    src: &str,
    assignment: &Assignment,
) -> Result<Vec<Item>, Flow> {
    check_posix(sh, src, assignment)?;
    let items = match &assignment.value {
        AssignmentValue::Word(word) => {
            let value = expand_assignment(sh, src, word)?.into_bytes();
            return Ok(vec![Item { key: None, append: assignment.append, value }]);
        }
        AssignmentValue::Array(items) => items,
    };
    let mut out = Vec::with_capacity(items.len());
    for ArrayItem { key, append, value } in items {
        if let Some(key) = key {
            let key = Some(subscript_text(sh, src, key)?);
            let value = expand_assignment(sh, src, value)?.into_bytes();
            out.push(Item { key, append: *append, value });
        } else {
            let fields = brace::fields(sh, src, value)?.into_iter();
            out.extend(fields.map(|field| Item { key: None, append: false, value: field }));
        }
    }
    Ok(out)
}

/// Assigns `items`, the expanded value of `assignment`. False when a subscript or an item is not
/// valid: it is reported, and the status is 1. An empty key ends the shell, unless the assignment
/// is an `operand`.
pub(crate) fn store(
    sh: &mut Shell,
    src: &str,
    assignment: &Assignment,
    mut items: Vec<Item>,
    operand: bool,
) -> Result<bool, Flow> {
    let Assignment { span, name, subscript, .. } = assignment;
    let bytes = name.as_bytes();
    let literal = matches!(assignment.value, AssignmentValue::Array(_));
    if let Some(word) = subscript {
        let key = subscript_text(sh, src, word)?;
        if let [item] = items.as_mut_slice() {
            item.key = Some(key);
        }
    }
    if literal {
        sh.make_array(bytes, assignment.append).map_err(|err| refused(src, assignment, &err))?;
    }
    let mut next = length(sh, bytes).unwrap_or(0);
    for Item { key, append, value } in items {
        let key = match key {
            Some(text) => {
                let empty = text.is_empty();
                match resolve(sh, src, span.start, name, text)? {
                    None if empty && !operand => return Err(Flow::Fatal(2)),
                    None => return Ok(false),
                    found => found,
                }
            }
            None if !literal => None,
            None if length(sh, bytes).is_none() => {
                report(src, span.start, format_args!("{name}: an item has no key"));
                return Ok(false);
            }
            None if i64::try_from(next).is_err() => {
                report(src, span.start, format_args!("{name}: bad array subscript"));
                return Ok(false);
            }
            None => Some(Key::Index(next)),
        };
        if let Some(Key::Index(index)) = key {
            next = index + 1;
        }
        sh.set_element(bytes, key, append, value).map_err(|err| refused(src, assignment, &err))?;
    }
    Ok(true)
}

pub(crate) fn refused(src: &str, assignment: &Assignment, err: &Refused) -> Flow {
    report(src, assignment.span.start, format_args!("{}: {err}", assignment.name));
    Flow::Fatal(2)
}

/// The element of `name` that the subscript `word` gives. `None` after it reports one that is
/// before the start of the array. `(I)pattern` and `(Ie)text` of zsh give the place of the last item that
/// matches: 1 for the first, 0 for none.
pub(crate) fn key(sh: &mut Shell, src: &str, name: &str, word: &Word) -> Result<Option<Key>, Flow> {
    let text = subscript_text(sh, src, word)?;
    let exact = text.strip_prefix(b"(Ie)");
    if let Some(item) = exact.or_else(|| text.strip_prefix(b"(I)"))
        && length(sh, name.as_bytes()).is_some()
    {
        let mut field = Field::default();
        field.push(item, Origin::Literal);
        let pattern = Pattern::new(&field, &sh.options);
        let value = sh.vars.get(name.as_bytes()).and_then(|var| var.value.as_ref());
        let matches = |v: &&[u8]| if exact.is_some() { *v == item } else { pattern.matches(v) };
        let at = value.map_or_else(Vec::new, Value::values).iter().rposition(matches);
        return Ok(Some(Key::Found(at.map_or(0, |at| at + 1))));
    }
    resolve(sh, src, word.span.start, name, text)
}

fn subscript_text(sh: &mut Shell, src: &str, word: &Word) -> Result<Vec<u8>, Flow> {
    let field = expand_operand(sh, src, word, (Mode::Single, true))?.pop();
    Ok(field.unwrap_or_default().into_bytes())
}

/// The value of the arithmetic text `word`.
pub(crate) fn number(sh: &mut Shell, src: &str, word: &Word) -> Result<i64, Flow> {
    let text = subscript_text(sh, src, word)?;
    integer(sh, src, word.span.start, &text)
}

fn integer(sh: &mut Shell, src: &str, offset: usize, text: &[u8]) -> Result<i64, Flow> {
    arith::integer(sh, text, false).map_err(|message| {
        report(src, offset, message);
        Flow::Fatal(2)
    })
}

/// The place `index`, where a negative one counts back from `end`.
pub(crate) fn position(index: i64, end: usize) -> Option<usize> {
    let from_end = || end.checked_sub(usize::try_from(index.unsigned_abs()).ok()?);
    usize::try_from(index).ok().or_else(from_end)
}

/// The operand `name=(items)` of `let`: an expression in parentheses (bash).
pub(crate) fn let_operand(assignment: &Assignment, items: &[Item]) -> Vec<u8> {
    let values: Vec<_> = items.iter().map(|item| item.value.as_slice()).collect();
    let op: &[u8] = if assignment.append { b"+=(" } else { b"=(" };
    [assignment.name.as_bytes(), op, &values.join(&b' '), b")"].concat()
}

/// True when the expansion of `part` runs no command and changes nothing.
fn is_inert(part: &WordPart) -> bool {
    let inner = if let WordPart::DoubleQuoted(_, parts) = part { parts.as_slice() } else { &[] };
    inner.iter().all(is_inert)
        && !matches!(part, WordPart::Parameter(p) if !is_plain(p) || p.subscript.is_some())
        && !matches!(part, WordPart::CommandSubstitution(..) | WordPart::ProcessSubstitution(..))
        && !matches!(part, WordPart::Backquoted(_) | WordPart::Arithmetic(..))
}

/// The subscript at the start of `text`, which is data: expanded and with its quotes removed, and
/// its length with the `]`. Data is never run as code, so only `$name` and `${name}` expand in it, and
/// only with `live`; another expansion is an error.
pub(crate) fn data_subscript(sh: &mut Shell, text: &[u8], live: bool) -> Num<(Vec<u8>, usize)> {
    let text = std::str::from_utf8(text).map_err(|_| BAD_SUBSCRIPT)?;
    let (word, len) = psh_syntax::parse_subscript(text).ok_or(BAD_SUBSCRIPT)?;
    if !word.parts.iter().all(is_inert) {
        return Err(BAD_SUBSCRIPT);
    }
    let key = if live { subscript_text(sh, text, &word).map_err(|_| NOT_SET)? } else { Vec::new() };
    Ok((key, len))
}

/// The name and the rest after `[` of `text`, or `None` when it is not of the form
/// `name[subscript]`.
pub(crate) fn split_element(text: &[u8]) -> Option<(&str, &str)> {
    let (name, subscript) = std::str::from_utf8(text).ok()?.split_once('[')?;
    let (_, len) = psh_syntax::parse_subscript(subscript)?;
    (is_name(name.as_bytes()) && len == subscript.len()).then_some((name, subscript))
}

/// The element that `text`, data of the form `name[subscript]`, gives; `None` as for [`key`].
pub(crate) fn data_key(
    sh: &mut Shell,
    src: &str,
    (offset, name): (usize, &str),
    text: &[u8],
) -> Result<Option<Key>, Flow> {
    let subscript = text.get(name.len() + 1..).unwrap_or_default();
    let (inner, _) = data_subscript(sh, subscript, true).map_err(|message| {
        report(src, offset, format_args!("{name}: {message}"));
        Flow::Fatal(2)
    })?;
    resolve(sh, src, offset, name, inner)
}

/// The index after the last element of `name`, or `None` for an associative array.
fn length(sh: &Shell, name: &[u8]) -> Option<usize> {
    if let Some(items) = sh.call_items(name) {
        return Some(items.count());
    }
    match sh.vars.get(name).and_then(|var| var.value.as_ref()) {
        Some(Value::Assoc(_)) => None,
        Some(Value::Indexed(items)) => Some(items.last_key_value().map_or(0, |(last, _)| last + 1)),
        Some(Value::Scalar(_)) => Some(1),
        None => Some(0),
    }
}

/// The element `index` of the array `name`; a negative one counts from the end. The expression of
/// the index can change the array, so it is evaluated before.
pub(crate) fn index_key(sh: &Shell, name: &[u8], index: i64) -> Option<Key> {
    position(index, length(sh, name).unwrap_or(0)).map(Key::Index)
}

/// The key for the expanded subscript `text`: an expression, or text for an associative array.
fn resolve(
    sh: &mut Shell,
    src: &str,
    offset: usize,
    name: &str,
    text: Vec<u8>,
) -> Result<Option<Key>, Flow> {
    let key = if length(sh, name.as_bytes()).is_none() {
        (!text.is_empty()).then_some(Key::Name(text))
    } else {
        let index = integer(sh, src, offset, &text)?;
        index_key(sh, name.as_bytes(), index)
    };
    if key.is_none() {
        report(src, offset, format_args!("{name}: bad array subscript"));
    }
    Ok(key)
}
