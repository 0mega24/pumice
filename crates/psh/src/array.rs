//! Assignments and the subscripts of arrays (0008 L2).

use std::collections::BTreeMap;

use psh_syntax::{ArrayItem, Assignment, AssignmentValue, Word};

use crate::arith;
use crate::expand::{Mode, expand, expand_assignment, expand_operand};
use crate::shell::{Flow, Key, Shell, Value, report};

/// The expanded value of an assignment.
pub(crate) enum New {
    Word(Vec<u8>),
    Items(Vec<Item>),
}

/// An expanded item of an array literal.
pub(crate) struct Item {
    key: Option<Vec<u8>>,
    append: bool,
    value: Vec<u8>,
}

/// The error of an L2 form of `assignment` in posix mode (0034).
pub(crate) fn check_posix(sh: &Shell, src: &str, assignment: &Assignment) -> Result<(), Flow> {
    let array =
        assignment.subscript.is_some() || matches!(assignment.value, AssignmentValue::Array(_));
    if !sh.options.posix || !(array || assignment.append) {
        return Ok(());
    }
    let what = if array { "arrays are" } else { "`+=` is" };
    report(src, assignment.span.start, format_args!("{what} off in posix mode"));
    Err(Flow::Fatal(2))
}

/// Expands the value of `assignment`.
pub(crate) fn expand_value(
    sh: &mut Shell,
    src: &str,
    assignment: &Assignment,
) -> Result<New, Flow> {
    check_posix(sh, src, assignment)?;
    match &assignment.value {
        AssignmentValue::Word(word) => {
            Ok(New::Word(expand_assignment(sh, src, word)?.into_bytes()))
        }
        AssignmentValue::Array(items) => Ok(New::Items(expand_items(sh, src, items)?)),
    }
}

/// Expands the items of an array literal. An item with no key can give more than one value.
fn expand_items(sh: &mut Shell, src: &str, items: &[ArrayItem]) -> Result<Vec<Item>, Flow> {
    let mut out = Vec::with_capacity(items.len());
    for ArrayItem { key, append, value } in items {
        if let Some(key) = key {
            let key = Some(subscript_text(sh, src, key)?);
            let value = expand_assignment(sh, src, value)?.into_bytes();
            out.push(Item { key, append: *append, value });
        } else {
            let fields = expand(sh, src, value, Mode::Fields)?.into_iter();
            out.extend(fields.map(|f| Item { key: None, append: false, value: f.into_bytes() }));
        }
    }
    Ok(out)
}

/// Assigns `value`, the expanded value of `assignment`. False when a subscript or an item is not
/// valid: it is reported, and the status is 1.
pub(crate) fn store(
    sh: &mut Shell,
    src: &str,
    assignment: &Assignment,
    value: New,
) -> Result<bool, Flow> {
    let Assignment { span, name, subscript, append, .. } = assignment;
    let items = match (subscript, value) {
        (None, New::Word(value)) => {
            let old = append.then(|| sh.var(name.as_bytes()).unwrap_or_default().to_vec());
            let value = evaluate(sh, src, span.start, name, old, value)?;
            if sh.set_var(name.as_bytes(), value).is_err() {
                return read_only(src, assignment);
            }
            return Ok(true);
        }
        (Some(word), New::Word(value)) => {
            let key = subscript_text(sh, src, word)?;
            vec![Item { key: Some(key), append: *append, value }]
        }
        (None, New::Items(items)) => {
            let current = sh.vars.get(name.as_bytes()).and_then(|var| var.value.as_ref());
            if !append || current.is_none() {
                let assoc = matches!(current, Some(Value::Assoc(_)));
                let empty = if assoc {
                    Value::Assoc(BTreeMap::new())
                } else {
                    Value::Indexed(BTreeMap::new())
                };
                if sh.set_array(name.as_bytes(), empty).is_err() {
                    return read_only(src, assignment);
                }
            }
            items
        }
        (Some(_), New::Items(_)) => {
            report(src, span.start, format_args!("{name}: cannot assign a list to an element"));
            return Ok(false);
        }
    };
    let mut next = length(sh, name).unwrap_or(0);
    for Item { key, append, value } in items {
        let key = match key {
            Some(text) => resolve(sh, src, span.start, name, text)?,
            None if length(sh, name).is_none() => {
                report(src, span.start, format_args!("{name}: an item has no key"));
                None
            }
            None => Some(Key::Index(next)),
        };
        let Some(key) = key else { return Ok(false) };
        if let Key::Index(index) = key {
            next = index + 1;
        }
        let old = append.then(|| sh.element(name.as_bytes(), &key).unwrap_or_default().to_vec());
        let value = evaluate(sh, src, span.start, name, old, value)?;
        if sh.set_element(name.as_bytes(), key, value).is_err() {
            return read_only(src, assignment);
        }
    }
    Ok(true)
}

pub(crate) fn read_only<T>(src: &str, assignment: &Assignment) -> Result<T, Flow> {
    report(src, assignment.span.start, format_args!("{}: is read only", assignment.name));
    Err(Flow::Fatal(2))
}

/// The value to store for `value`: after `old` with `+=`, and for an integer variable the result of
/// the expression (the sum with `+=`).
pub(crate) fn evaluate(
    sh: &mut Shell,
    src: &str,
    offset: usize,
    name: &str,
    old: Option<Vec<u8>>,
    value: Vec<u8>,
) -> Result<Vec<u8>, Flow> {
    if !sh.vars.get(name.as_bytes()).is_some_and(|var| var.integer) {
        return Ok(match old {
            Some(old) => [old, value].concat(),
            None => value,
        });
    }
    let old = arith::integer(sh, src, offset, &old.unwrap_or_default())?;
    let sum = old.wrapping_add(arith::integer(sh, src, offset, &value)?);
    Ok(sum.to_string().into_bytes())
}

/// The element of `name` that the subscript `word` gives. `None` after it reports one that is
/// before the start of the array.
pub(crate) fn key(sh: &mut Shell, src: &str, name: &str, word: &Word) -> Result<Option<Key>, Flow> {
    let text = subscript_text(sh, src, word)?;
    resolve(sh, src, word.span.start, name, text)
}

fn subscript_text(sh: &mut Shell, src: &str, word: &Word) -> Result<Vec<u8>, Flow> {
    let field = expand_operand(sh, src, word, (Mode::Single, true))?.pop();
    Ok(field.unwrap_or_default().into_bytes())
}

/// The index after the last element of `name`, or `None` for an associative array.
fn length(sh: &Shell, name: &str) -> Option<usize> {
    match sh.vars.get(name.as_bytes()).and_then(|var| var.value.as_ref()) {
        Some(Value::Assoc(_)) => None,
        Some(Value::Indexed(items)) => Some(items.last_key_value().map_or(0, |(last, _)| last + 1)),
        Some(Value::Scalar(_)) => Some(1),
        None => Some(0),
    }
}

/// The key for the expanded subscript `text`: an expression, or text for an associative array.
fn resolve(
    sh: &mut Shell,
    src: &str,
    offset: usize,
    name: &str,
    text: Vec<u8>,
) -> Result<Option<Key>, Flow> {
    if length(sh, name).is_none() {
        return Ok(Some(Key::Name(text)));
    }
    let index = arith::integer(sh, src, offset, &text)?;
    // The expression can change the array.
    let from_end = || length(sh, name)?.checked_sub(usize::try_from(index.unsigned_abs()).ok()?);
    let key = usize::try_from(index).ok().or_else(from_end);
    if key.is_none() {
        report(src, offset, format_args!("{name}: bad array subscript"));
    }
    Ok(key.map(Key::Index))
}
