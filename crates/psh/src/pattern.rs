//! Shell patterns (XCU 2.13.1) over bytes.

use std::collections::BTreeSet;
use std::ops::Range;

use crate::field::{Field, Origin};
use crate::shell::Options;

/// The characters that start a group before a `(`.
pub(crate) const MARKS: &[u8] = b"?*+@!";

/// How deep groups nest; the text of a deeper one is plain. Matching recurses once for each level,
/// and a pattern can come from data: this many levels fit in a small part of a 2 MiB stack.
const MAX_GROUPS: usize = 64;

/// One element of a pattern.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Item {
    Byte(u8),

    /// `?`.
    Any,

    /// `*`.
    Star,

    /// A bracket expression: inclusive byte ranges, apart from them the ranges of its character
    /// classes, which never fold (bash), and whether `!` or `^` reversed the set.
    Set {
        negate: bool,
        ranges: Vec<(u8, u8)>,
        classes: Vec<(u8, u8)>,
    },

    /// An extended pattern: the `?`, `*`, `+`, `@` or `!` before its `(`, and its alternatives.
    Group {
        kind: u8,
        alternatives: Vec<Vec<Self>>,
    },
}

impl Item {
    /// What the unquoted byte `b` is outside brackets and groups.
    const fn plain(b: u8) -> Self {
        match b {
            b'*' => Self::Star,
            b'?' => Self::Any,
            _ => Self::Byte(b),
        }
    }

    /// True when the single byte `c` matches, also as the other case of its letter when `fold`.
    /// `Star` and `Group` are handled by the caller.
    fn accepts(&self, c: u8, fold: bool) -> bool {
        let within = |ranges: &[(u8, u8)], byte| {
            ranges.iter().any(|&(low, high)| low <= byte && byte <= high)
        };
        let is = |byte: u8| match self {
            Self::Byte(b) => *b == byte,
            Self::Any => true,
            Self::Star | Self::Group { .. } => false,
            Self::Set { ranges, .. } => within(ranges, byte),
        };
        // The set folds before it is negated.
        let found = is(c) || fold && is(swap_case(c));
        match self {
            Self::Set { negate, classes, .. } => (found || within(classes, c)) != *negate,
            Self::Byte(_) | Self::Any | Self::Star | Self::Group { .. } => found,
        }
    }
}

/// A group that is open while a pattern compiles.
struct Open {
    /// The `kind` of its item.
    kind: u8,

    /// Where it starts in the field.
    start: usize,

    /// The items before the group.
    before: Vec<Item>,

    /// The alternatives before the last one.
    alternatives: Vec<Vec<Item>>,

    /// The `(` in it that start no group and are not closed.
    plain: usize,
}

/// A compiled pattern. Compile once, then match many texts (prefix and suffix removal try each
/// cut).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Pattern {
    items: Vec<Item>,

    /// Where the groups are in the field.
    groups: Vec<Range<usize>>,

    /// True when a leading `.` of the text matches only a `.` of a pattern with groups.
    hides: bool,

    /// True when a byte also matches the same letter in the other case.
    fold: bool,
}

impl Pattern {
    /// Compiles `field`. A byte with the origin `Quoted` is a plain byte.
    pub(crate) fn new(field: &Field, options: &Options) -> Self {
        Self::compile(field, false, options.extended())
    }

    /// As [`Self::new`], for `[[ ]]`, where the groups are always on.
    pub(crate) fn test(field: &Field) -> Self {
        Self::compile(field, true, true)
    }

    fn compile(field: &Field, test: bool, extended: bool) -> Self {
        let (bytes, origin) = field.parts();
        let chars: Vec<(u8, bool)> =
            bytes.iter().zip(origin).map(|(&b, &o)| (b, o != Origin::Quoted)).collect();
        let mut items = Vec::new();
        let mut groups: Vec<Open> = Vec::new();
        let mut closed = Vec::new();
        let mut i = 0;
        while let Some(&(b, special)) = chars.get(i) {
            i += 1;
            let group = extended
                && groups.len() < MAX_GROUPS
                && MARKS.contains(&b)
                && chars.get(i) == Some(&(b'(', true));
            items.push(match (b, special, groups.last_mut()) {
                (_, true, _) if group => {
                    i += 1;
                    let before = std::mem::take(&mut items);
                    let start = i - 1;
                    groups.push(Open {
                        kind: b,
                        start,
                        before,
                        alternatives: Vec::new(),
                        plain: 0,
                    });
                    continue;
                }
                (b'|', true, Some(open)) if open.plain == 0 => {
                    open.alternatives.push(std::mem::take(&mut items));
                    continue;
                }
                (b')', true, Some(Open { plain: 0, .. })) => {
                    let item = groups.pop().map(|mut open| {
                        closed.push(open.start..i);
                        open.alternatives.push(std::mem::replace(&mut items, open.before));
                        Item::Group { kind: open.kind, alternatives: open.alternatives }
                    });
                    items.extend(item);
                    continue;
                }
                (b'(' | b')', true, Some(open)) => {
                    open.plain = if b == b'(' { open.plain + 1 } else { open.plain - 1 };
                    Item::Byte(b)
                }
                // A backslash that came from an expansion escapes the next byte (XCU 2.13.1), in
                // `[[ ]]` not a quoted special one (bash).
                (b'\\', true, _) => match chars.get(i) {
                    Some(&(next, unquoted))
                        if unquoted || !test || !b"-.:=()*?[]|!^#%\\".contains(&next) =>
                    {
                        i += 1;
                        Item::Byte(next)
                    }
                    _ => Item::Byte(b),
                },
                (b'[', true, _) => match chars.get(i..).and_then(parse_set) {
                    Some((set, used)) => {
                        i += used;
                        set
                    }
                    None => Item::Byte(b),
                },
                (_, true, _) => Item::plain(b),
                _ => Item::Byte(b),
            });
        }
        // A group that is not closed is plain text.
        while let Some(open) = groups.pop() {
            let last = std::mem::replace(&mut items, open.before);
            items.extend([Item::plain(open.kind), Item::Byte(b'(')]);
            for alternative in open.alternatives {
                items.extend(alternative);
                items.push(Item::Byte(b'|'));
            }
            items.extend(last);
        }
        Self { items, groups: closed, hides: false, fold: false }
    }

    /// True when the pattern has a group.
    pub(crate) const fn grouped(&self) -> bool {
        !self.groups.is_empty()
    }

    /// True when the byte `at` of the field is in a group.
    pub(crate) fn in_group(&self, at: usize) -> bool {
        self.groups.iter().any(|group| group.contains(&at))
    }

    /// True when `${v/pattern/}` can match in the empty text `v` (bash).
    pub(crate) fn takes_empty(&self) -> bool {
        !self.grouped()
            || matches!(self.items.first(), Some(Item::Star | Item::Group { kind: b'*', .. }))
    }

    /// The same pattern, matching without case when `fold` is true.
    pub(crate) const fn folded(mut self, fold: bool) -> Self {
        self.fold = fold;
        self
    }

    /// The same pattern, where a group gives no leading `.` to a wildcard when `hides` is true.
    pub(crate) const fn hiding(mut self, hides: bool) -> Self {
        self.hides = hides;
        self
    }

    /// The offsets of `text` after `items` from each offset of `at`. A set and not backtracking: no
    /// offset is tried twice for an item, so repeats in repeats stay polynomial.
    fn ends(&self, items: &[Item], text: &[u8], mut at: BTreeSet<usize>) -> BTreeSet<usize> {
        for item in items {
            let wild = !matches!(
                item,
                Item::Byte(_) | Item::Group { kind: b'?' | b'*' | b'+' | b'@', .. }
            );
            if wild && self.hides && text.first() == Some(&b'.') {
                at.remove(&0);
            }
            at = match item {
                Item::Star => at.first().map_or(0..0, |&low| low..text.len() + 1).collect(),
                Item::Group { kind, alternatives } => self.group(*kind, alternatives, text, at),
                Item::Byte(_) | Item::Any | Item::Set { .. } => {
                    let fits =
                        |i: &usize| text.get(*i).is_some_and(|&c| item.accepts(c, self.fold));
                    at.into_iter().filter(fits).map(|i| i + 1).collect()
                }
            };
        }
        at
    }

    /// As [`Self::ends`], for a group.
    // shortcut: a nested repeat starts again at each new offset, so the degree of the cost grows with the
    // nesting (`*(@(a|*(a)b))`); keep the ends of each group and offset when a real pattern needs it.
    fn group(
        &self,
        kind: u8,
        alternatives: &[Vec<Item>],
        text: &[u8],
        at: BTreeSet<usize>,
    ) -> BTreeSet<usize> {
        let once = |from: &BTreeSet<usize>| -> BTreeSet<usize> {
            alternatives.iter().flat_map(|items| self.ends(items, text, from.clone())).collect()
        };
        match kind {
            b'@' => once(&at),
            b'?' => &once(&at) | &at,
            b'!' => at
                .into_iter()
                .flat_map(|start| {
                    let not = once(&BTreeSet::from([start]));
                    (start..=text.len()).filter(move |end| !not.contains(end))
                })
                .collect(),
            _ => {
                let mut found = if kind == b'*' { at.clone() } else { BTreeSet::new() };
                let mut new = at;
                while !new.is_empty() {
                    new = &once(&new) - &found;
                    found.extend(&new);
                }
                found
            }
        }
    }

    /// True when the whole of `text` matches.
    pub(crate) fn matches(&self, text: &[u8]) -> bool {
        if self.grouped() {
            return self.ends(&self.items, text, BTreeSet::from([0])).contains(&text.len());
        }
        let (mut p, mut t) = (0, 0);
        // The item after the last `*`, and the text index where that `*` ends its next try.
        let mut star: Option<(usize, usize)> = None;
        loop {
            match (self.items.get(p), text.get(t)) {
                (Some(Item::Star), _) => {
                    p += 1;
                    star = Some((p, t));
                    continue;
                }
                (Some(item), Some(&c)) if item.accepts(c, self.fold) => {
                    p += 1;
                    t += 1;
                    continue;
                }
                (None, None) => return true,
                _ => {}
            }
            match star {
                Some((after, tried)) if text.get(tried).is_some() => {
                    p = after;
                    t = tried + 1;
                    star = Some((after, t));
                }
                _ => return false,
            }
        }
    }

    /// The length of the longest start of `text` that matches. The parts between the stars match at
    /// the first place, and the last one at the last place.
    pub(crate) fn longest(&self, text: &[u8]) -> Option<usize> {
        if self.grouped() {
            return self.ends(&self.items, text, BTreeSet::from([0])).pop_last();
        }
        let fits = |part: &[Item], at: usize| {
            let bytes = text.get(at..at + part.len());
            bytes.is_some_and(|bytes| {
                part.iter().zip(bytes).all(|(item, &c)| item.accepts(c, self.fold))
            })
        };
        let mut parts = self.items.split(|item| *item == Item::Star);
        let first = parts.next().filter(|first| fits(first, 0))?;
        let mut at = first.len();
        let Some(last) = parts.next_back() else { return Some(at) };
        for part in parts {
            at = (at..=text.len()).find(|&start| fits(part, start))? + part.len();
        }
        (at..=text.len()).rev().find(|&start| fits(last, start)).map(|start| start + last.len())
    }
}

/// The POSIX extended regular expression of `field`, the right side of `=~`. A quoted byte is
/// literal; in a bracket expression it needs no backslash (bash).
pub(crate) fn regex(field: &Field) -> Vec<u8> {
    let (bytes, origin) = field.parts();
    // A `!` does not reverse a set here.
    let chars: Vec<(u8, bool)> =
        bytes.iter().zip(origin).map(|(&b, &o)| (b, o != Origin::Quoted && b != b'!')).collect();
    let quoted = |c: &(u8, bool)| !c.1 && b".[]()*+?{}|^$\\".contains(&c.0);
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(&(b, special)) = chars.get(i) {
        let set = chars.get(i + 1..).filter(|_| special && b == b'[').and_then(parse_set);
        // A set, or a backslash from an expansion and its byte, stay as they are.
        let len = match set {
            Some((_, used)) => 1 + used,
            None if special && b == b'\\' && !chars.get(i + 1).is_some_and(quoted) => 2,
            None => 1,
        };
        if quoted(&(b, special)) {
            out.push(b'\\');
        }
        out.extend(bytes.iter().skip(i).take(len));
        i += len;
    }
    out
}

/// `c` with its letter case changed.
const fn swap_case(c: u8) -> u8 {
    if c.is_ascii_uppercase() { c.to_ascii_lowercase() } else { c.to_ascii_uppercase() }
}

/// Parses a bracket expression. `chars` starts after the `[`. Returns the set and the number of
/// bytes used, up to and with the closing `]`; `None` when there is no closing `]`. Character
/// classes are ranges of the POSIX locale; collating symbols and equivalence classes are one byte.
fn parse_set(chars: &[(u8, bool)]) -> Option<(Item, usize)> {
    let mut i = 0;
    let negate = matches!(chars.first(), Some(&(b'!' | b'^', true)));
    if negate {
        i += 1;
    }
    let first = i;
    let (mut ranges, mut classes) = (Vec::new(), Vec::new());
    loop {
        let &(byte, special) = chars.get(i)?;
        if byte == b']' && special && i > first {
            return Some((Item::Set { negate, ranges, classes }, i + 1));
        }
        if let Some((class, used)) = class(chars.get(i..)?) {
            classes.extend_from_slice(class);
            i += used;
            continue;
        }
        let (low, used) = element(chars, i)?;
        i += used;
        // `a-z`, unless the `-` is the last byte before the closing `]`.
        if let (Some(&(b'-', true)), Some(&(next, next_special))) = (chars.get(i), chars.get(i + 1))
            && !(next == b']' && next_special)
        {
            let (high, high_used) = element(chars, i + 1)?;
            ranges.push((low, high));
            i += 1 + high_used;
        } else {
            ranges.push((low, low));
        }
    }
}

/// The range endpoint at `at`: a byte, or a one-byte collating symbol `[.c.]` or equivalence
/// class `[=c=]`. Gives the byte and the bytes used.
fn element(chars: &[(u8, bool)], at: usize) -> Option<(u8, usize)> {
    match chars.get(at..)? {
        [(b'[', true), (kind @ (b'.' | b'='), true), (c, _), (end, true), (b']', true), ..]
            if end == kind =>
        {
            Some((*c, 5))
        }
        [(b, _), ..] => Some((*b, 1)),
        [] => None,
    }
}

/// A character class `[:name:]` at the start of `chars`: its ranges and the bytes used.
fn class(chars: &[(u8, bool)]) -> Option<(&'static [(u8, u8)], usize)> {
    let [(b'[', true), (b':', true), rest @ ..] = chars else {
        return None;
    };
    let end = rest.windows(2).position(|pair| matches!(pair, [(b':', true), (b']', true)]))?;
    let name: Vec<u8> = rest.get(..end)?.iter().map(|&(b, _)| b).collect();
    let ranges: &[(u8, u8)] = match name.as_slice() {
        b"alnum" => &[(b'0', b'9'), (b'A', b'Z'), (b'a', b'z')],
        b"alpha" => &[(b'A', b'Z'), (b'a', b'z')],
        b"blank" => &[(b'\t', b'\t'), (b' ', b' ')],
        b"cntrl" => &[(0, 31), (127, 127)],
        b"digit" => &[(b'0', b'9')],
        b"graph" => &[(33, 126)],
        b"lower" => &[(b'a', b'z')],
        b"print" => &[(32, 126)],
        b"punct" => &[(33, 47), (58, 64), (91, 96), (123, 126)],
        b"space" => &[(9, 13), (b' ', b' ')],
        b"upper" => &[(b'A', b'Z')],
        b"xdigit" => &[(b'0', b'9'), (b'A', b'F'), (b'a', b'f')],
        _ => return None,
    };
    Some((ranges, end + 4))
}

#[cfg(test)]
mod tests;
