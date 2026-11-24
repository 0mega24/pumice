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

/// The parts of each word. `None` in the functions below is an expansion that is past a limit.
type Words = Vec<Vec<WordPart>>;

/// The fields of `word` after brace expansion and the other expansions.
pub(crate) fn fields(sh: &mut Shell, src: &str, word: &Word) -> Result<Vec<Vec<u8>>, Flow> {
    let mut fields = Vec::new();
    for word in words(sh, src, word)?.iter() {
        fields.extend(expand_word(sh, src, word, Mode::Fields)?.into_iter().map(Field::into_bytes));
    }
    Ok(fields)
}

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
            WordPart::Literal(_, text) => units.extend(text.chars().map(literal)),
            _ => units.push(part.clone()),
        }
    }
    if let Some(all) = expand(&units, LIMIT / units.len().max(1), 0) {
        return Ok(all.into_iter().map(|parts| Word { span: word.span, parts }).collect());
    }
    report(src, word.span.start, "brace expansion: too many words or too deep");
    Err(Flow::Fatal(2))
}

fn literal(text: impl ToString) -> WordPart {
    WordPart::Literal(Span::default(), text.to_string())
}

/// The words of `units`, where each character of a literal text is a part.
fn expand(units: &[WordPart], limit: usize, depth: usize) -> Option<Words> {
    let groups = groups(units);
    let mut words = vec![Vec::new()];
    let mut at = 0;
    while let Some(unit) = units.get(at) {
        let cuts = groups.get(&at).map_or(&[][..], Vec::as_slice);
        let tails = alternatives(units, cuts, limit, depth)?;
        if tails.is_empty() {
            words.iter_mut().for_each(|word| push(word, unit));
        } else if words.len().saturating_mul(tails.len()) > limit {
            return None;
        } else {
            at = cuts.last().copied().unwrap_or(at);
            let joined = |head: &Vec<WordPart>, tail: &Vec<WordPart>| {
                let mut word = head.clone();
                tail.iter().for_each(|part| push(&mut word, part));
                word
            };
            words = words.iter().flat_map(|head| tails.iter().map(|t| joined(head, t))).collect();
        }
        at += 1;
    }
    Some(words)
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

/// The words of the group at `cuts`: none when it stays text.
fn alternatives(units: &[WordPart], cuts: &[usize], limit: usize, depth: usize) -> Option<Words> {
    let mut words = Vec::new();
    for cut in cuts.windows(2) {
        let [start, end] = cut else { continue };
        let item = units.get(start + 1..*end).filter(|_| depth < MAX_DEPTH)?;
        if cuts.len() == 2 {
            return range(item, limit);
        }
        words.extend(expand(item, limit, depth + 1)?);
    }
    Some(words)
}

/// `first..last` or `first..last..step`, of numbers or letters. The sign of the step has no effect.
/// A leading zero pads each number to the longer text.
fn range(units: &[WordPart], limit: usize) -> Option<Words> {
    let texts = units.iter().map(|unit| match unit {
        WordPart::Literal(_, text) => text.as_str(),
        _ => "", // the group is then no range: these parts are between its characters
    });
    let text: String = texts.collect();
    let mut items = text.splitn(3, "..");
    let (first, last) = (items.next()?, items.next().unwrap_or_default());
    let letter = |text: &str| match text.as_bytes() {
        [b] if b.is_ascii_alphabetic() => Some(i64::from(*b)),
        _ => None,
    };
    let numbers = first.parse::<i64>().ok().zip(last.parse::<i64>().ok());
    let ends = numbers.or_else(|| letter(first).zip(letter(last)));
    let (Some((from, to)), Ok(step)) = (ends, items.next().unwrap_or("1").parse::<i64>()) else {
        return Some(Vec::new());
    };
    let step = step.unsigned_abs().max(1);
    let count = usize::try_from(from.abs_diff(to) / step).ok().filter(|count| *count < limit)?;
    let padded = |t: &str| matches!(t.trim_start_matches('-').as_bytes(), [b'0', _, ..]);
    let width = if padded(first) || padded(last) { first.len().max(last.len()) } else { 0 };
    let word = |distance: i128| {
        let value = i128::from(from) + if from <= to { distance } else { -distance };
        let letter = u32::try_from(value).ok().and_then(char::from_u32);
        vec![match letter.filter(|_| numbers.is_none()) {
            Some(letter) => WordPart::Escaped(Span::default(), letter),
            None => literal(format_args!("{value:0width$}")),
        }]
    };
    let distances = (0..).step_by(usize::try_from(step).ok()?);
    Some(distances.take(count + 1).map(word).collect())
}
