//! Brace expansion (0008 L2). Posix mode turns it off (0034).

use std::borrow::Cow;
use std::collections::HashMap;

use psh_syntax::{Span, Word, WordPart};

use crate::expand::{Mode, expand as expand_word};
use crate::field::Field;
use crate::shell::{Flow, Shell, report};

/// The limit of the number of words times the length of the text, so that it fits in the memory.
const LIMIT: usize = 1 << 24;

const MAX_DEPTH: usize = 100;

/// The expansion is past a limit.
struct TooLarge;

/// The words that the braces in `word` give: `{a,b}` and `{1..5}`. A group with no comma and no
/// range stays text.
pub(crate) fn words<'a>(sh: &Shell, src: &str, word: &'a Word) -> Result<Cow<'a, [Word]>, Flow> {
    let opens = |part: &WordPart| matches!(part, WordPart::Literal(_, text) if text.contains('{'));
    if sh.options.posix || !word.parts.iter().any(opens) {
        return Ok(Cow::Borrowed(std::slice::from_ref(word)));
    }
    let mut units = Vec::new();
    for part in &word.parts {
        match part {
            WordPart::Literal(span, text) => {
                units.extend(text.chars().map(|c| WordPart::Literal(*span, c.to_string())));
            }
            _ => units.push(part.clone()),
        }
    }
    if let Ok(all) = expand(&units, LIMIT / units.len().max(1), 0) {
        return Ok(all.into_iter().map(|parts| Word { span: word.span, parts }).collect());
    }
    report(src, word.span.start, "brace expansion: too many words or too deep");
    Err(Flow::Fatal(2))
}

/// The fields of `word` after brace expansion and the other expansions.
pub(crate) fn fields(sh: &mut Shell, src: &str, word: &Word) -> Result<Vec<Vec<u8>>, Flow> {
    let mut fields = Vec::new();
    for word in words(sh, src, word)?.iter() {
        fields.extend(expand_word(sh, src, word, Mode::Fields)?.into_iter().map(Field::into_bytes));
    }
    Ok(fields)
}

/// The words of `units`, where each character of a literal text is a part.
fn expand(units: &[WordPart], limit: usize, depth: usize) -> Result<Vec<Vec<WordPart>>, TooLarge> {
    if depth > MAX_DEPTH {
        return Err(TooLarge);
    }
    let groups = groups(units);
    let mut words = vec![Vec::new()];
    let mut at = 0;
    while let Some(unit) = units.get(at) {
        let group = match groups.get(&at) {
            Some(cuts) => alternatives(units, cuts, limit, depth)?.zip(cuts.last()),
            None => None,
        };
        if let Some((tails, end)) = group {
            at = *end;
            if words.len().saturating_mul(tails.len()) > limit {
                return Err(TooLarge);
            }
            let joined = |head: &Vec<WordPart>, tail: &Vec<WordPart>| {
                let mut word = head.clone();
                tail.iter().for_each(|part| push(&mut word, part));
                word
            };
            words = words.iter().flat_map(|head| tails.iter().map(|t| joined(head, t))).collect();
        } else {
            words.iter_mut().for_each(|word| push(word, unit));
        }
        at += 1;
    }
    Ok(words)
}

/// Literal texts join, so that a tilde-prefix is one text.
fn push(word: &mut Vec<WordPart>, part: &WordPart) {
    match (word.last_mut(), part) {
        (Some(WordPart::Literal(_, text)), WordPart::Literal(_, more)) => text.push_str(more),
        _ => word.push(part.clone()),
    }
}

/// The closed groups by the index of their `{`: that index, the ones of its commas and of its `}`.
fn groups(units: &[WordPart]) -> HashMap<usize, Vec<usize>> {
    let mut open: Vec<Vec<usize>> = Vec::new();
    let mut groups = HashMap::new();
    for (index, unit) in units.iter().enumerate() {
        let WordPart::Literal(_, text) = unit else { continue };
        match (text.as_str(), open.last_mut()) {
            ("{", _) => open.push(vec![index]),
            ("," | "}", Some(cuts)) => cuts.push(index),
            _ => {}
        }
        if text == "}"
            && let Some(cuts) = open.pop()
        {
            drop(groups.insert(cuts.first().copied().unwrap_or(0), cuts));
        }
    }
    groups
}

/// The words of the group at `cuts`, or `None` when it stays text.
fn alternatives(
    units: &[WordPart],
    cuts: &[usize],
    limit: usize,
    depth: usize,
) -> Result<Option<Vec<Vec<WordPart>>>, TooLarge> {
    let mut items = cuts.windows(2).filter_map(|cut| match cut {
        [start, end] => units.get(start + 1..*end),
        _ => None,
    });
    if cuts.len() == 2 {
        return items.next().map_or(Ok(None), |item| range(item, limit));
    }
    let mut words = Vec::new();
    for item in items {
        words.extend(expand(item, limit, depth + 1)?);
    }
    Ok(Some(words))
}

/// `first..last` or `first..last..step`, of numbers or letters. The sign of the step has no effect.
/// A leading zero pads each number to the longer text.
fn range(units: &[WordPart], limit: usize) -> Result<Option<Vec<Vec<WordPart>>>, TooLarge> {
    let literal = units.iter().map(|unit| match unit {
        WordPart::Literal(_, text) => Some(text.as_str()),
        _ => None,
    });
    let Some(text) = literal.collect::<Option<String>>() else { return Ok(None) };
    let items: Vec<&str> = text.split("..").collect();
    let (first, last, step) = match items.as_slice() {
        [first, last] => (*first, *last, Ok(1)),
        [first, last, step] => (*first, *last, step.parse::<i64>()),
        _ => return Ok(None),
    };
    let letter = |text: &str| match text.as_bytes() {
        [b] if b.is_ascii_alphabetic() => Some(i64::from(*b)),
        _ => None,
    };
    let numbers = first.parse::<i64>().ok().zip(last.parse::<i64>().ok());
    let ends = numbers.or_else(|| letter(first).zip(letter(last)));
    let (Some((from, to)), Ok(step)) = (ends, step) else { return Ok(None) };
    let step = step.unsigned_abs().max(1);
    let count = from.abs_diff(to) / step;
    if usize::try_from(count).map_or(true, |count| count >= limit) {
        return Err(TooLarge);
    }
    let padded = |text: &str| {
        let digits = text.trim_start_matches('-');
        digits.len() > 1 && digits.starts_with('0')
    };
    let width = if padded(first) || padded(last) { first.len().max(last.len()) } else { 0 };
    let word = |index: u64| {
        let distance = i128::from(index) * i128::from(step);
        let value = i128::from(from) + if from <= to { distance } else { -distance };
        let letter = u32::try_from(value).ok().and_then(char::from_u32);
        vec![match letter.filter(|_| numbers.is_none()) {
            Some(letter) => WordPart::Escaped(Span::default(), letter),
            None => WordPart::Literal(Span::default(), format!("{value:0width$}")),
        }]
    };
    Ok(Some((0..=count).map(word).collect()))
}
