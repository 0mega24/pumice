//! Assignments and the subscripts of arrays (0008 L2).

use std::collections::BTreeMap;

use psh_syntax::{ArrayItem, Assignment, AssignmentValue, Word};

use crate::arith;
use crate::expand::{Mode, expand, expand_assignment, expand_operand};
use crate::shell::{Flow, Key, Shell, Value, report};

/// An expanded item of an array literal, or the value of another assignment.
pub(crate) struct Item {
    key: Option<Vec<u8>>,
    append: bool,
    pub(crate) value: Vec<u8>,
}

/// The error of an L2 form of `assignment` in posix mode (0034).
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
            let fields = expand(sh, src, value, Mode::Fields)?.into_iter();
            out.extend(fields.map(|f| Item { key: None, append: false, value: f.into_bytes() }));
        }
    }
    Ok(out)
}

/// Assigns `items`, the expanded value of `assignment`. False when a subscript or an item is not
/// valid: it is reported, and the status is 1.
pub(crate) fn store(
    sh: &mut Shell,
    src: &str,
    assignment: &Assignment,
    mut items: Vec<Item>,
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
    if literal && !(assignment.append && sh.vars.get(bytes).is_some_and(|var| var.value.is_some()))
    {
        let empty = match length(sh, name) {
            None => Value::Assoc(BTreeMap::new()),
            Some(_) => Value::Indexed(BTreeMap::new()),
        };
        sh.set_array(bytes, empty).map_err(|_| read_only(src, assignment))?;
    }
    let mut next = length(sh, name).unwrap_or(0);
    for Item { key, append, value } in items {
        let key = match key {
            Some(text) => match resolve(sh, src, span.start, name, text)? {
                None => return Ok(false),
                found => found,
            },
            None if !literal => None,
            None if length(sh, name).is_none() => {
                report(src, span.start, format_args!("{name}: an item has no key"));
                return Ok(false);
            }
            None => Some(Key::Index(next)),
        };
        if let Some(Key::Index(index)) = key {
            next = index + 1;
        }
        let value = evaluate(sh, src, (span.start, name), (key.as_ref(), append), value)?;
        sh.set_element(bytes, key, value).map_err(|_| read_only(src, assignment))?;
    }
    Ok(true)
}

pub(crate) fn read_only(src: &str, assignment: &Assignment) -> Flow {
    report(src, assignment.span.start, format_args!("{}: is read only", assignment.name));
    Flow::Fatal(2)
}

/// What an assignment of `value` to the variable `name`, or to the element `key`, stores: for an
/// integer variable the result of the expression; with `append` after (or added to) the old value.
pub(crate) fn evaluate(
    sh: &mut Shell,
    src: &str,
    (offset, name): (usize, &str),
    (key, append): (Option<&Key>, bool),
    value: Vec<u8>,
) -> Result<Vec<u8>, Flow> {
    let Some(var) = sh.vars.get(name.as_bytes()) else { return Ok(value) };
    let key = key.unwrap_or(&Key::Index(0));
    let old = var.value.as_ref().filter(|_| append).and_then(|old| old.get(key));
    if !var.integer {
        return Ok(match old {
            Some(old) => [old, &value].concat(),
            None => value,
        });
    }
    let old = old.unwrap_or_default().to_vec();
    let old = arith::integer(sh, src, offset, &old)?;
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
