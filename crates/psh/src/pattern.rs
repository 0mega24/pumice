//! Shell patterns (XCU 2.13.1) over bytes.

use std::collections::BTreeSet;
use std::ops::Range;

use psh_syntax::STACK_RAN_OUT;

use crate::field::{Field, Origin};
use crate::shell::Options;
use crate::sys;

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

    /// A bracket expression: inclusive ranges of characters (see [`decode`]), apart from them the
    /// ranges of its character classes, which never fold (bash), and whether `!` or `^` reversed the
    /// set.
    Set {
        negate: bool,
        ranges: Vec<(u32, u32)>,
        classes: Vec<(u32, u32)>,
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

    /// The offset after the character of `text` at `at` when it matches, also as the other case of
    /// its letter when `fold`. `Star` and `Group` are handled by the caller.
    #[inline]
    fn step(&self, text: &[u8], at: usize, (fold, bytes): (bool, bool)) -> Option<usize> {
        let &first = text.get(at)?;
        let rest = || text.get(at..).unwrap_or_default();
        let within =
            |ranges: &[(u32, u32)], c| ranges.iter().any(|&(low, high)| low <= c && c <= high);
        match self {
            Self::Byte(b) => (*b == first).then_some(at + 1),
            Self::Any => Some(at + decode(rest(), bytes).1),
            // The set folds before it is negated.
            Self::Set { negate, ranges, classes } => {
                let (c, len) = decode(rest(), bytes);
                let found = within(ranges, c) || fold && within(ranges, swap_case(c));
                ((found || within(classes, c)) != *negate).then_some(at + len)
            }
            Self::Star | Self::Group { .. } => None,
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

    /// True in the C locale: a character is a byte.
    bytes: bool,
}

impl Pattern {
    /// Compiles `field`. A byte with the origin `Quoted` is a plain byte.
    pub(crate) fn new(field: &Field, options: &Options) -> Self {
        Self::compile(field, false, options)
    }

    /// As [`Self::new`], for `[[ ]]`, where the groups are always on.
    pub(crate) fn test(field: &Field, options: &Options) -> Self {
        Self::compile(field, true, options)
    }

    fn compile(field: &Field, test: bool, options: &Options) -> Self {
        // `[[ ]]` always has groups.
        let extended = test || options.extended();
        let in_c = options.bytes;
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
                    let start = i;
                    i += 1;
                    let before = std::mem::take(&mut items);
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
                (b'[', true, _) => match chars.get(i..).and_then(|rest| parse_set(rest, in_c)) {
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
        Self { items, groups: closed, hides: false, fold: false, bytes: in_c }
    }

    /// True when the pattern is only bytes, so that a cut inside a character can match (bash).
    pub(crate) fn literal(&self) -> bool {
        self.items.iter().all(|item| matches!(item, Item::Byte(_)))
    }

    /// True in the C locale, where a character is a byte.
    pub(crate) const fn bytes(&self) -> bool {
        self.bytes
    }

    /// The case folding and the locale, for [`Item::step`].
    const fn modes(&self) -> (bool, bool) {
        (self.fold, self.bytes)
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

    /// The same pattern, matching without case when `fold` is true: a letter becomes a set of its
    /// two cases.
    pub(crate) fn folded(mut self, fold: bool) -> Self {
        self.fold = fold;
        if fold {
            self.items = fold_items(std::mem::take(&mut self.items));
        }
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
                Item::Star => at
                    .first()
                    .map_or(0..0, |&low| low..text.len() + 1)
                    .filter(|&i| starts(text, i, self.bytes))
                    .collect(),
                Item::Group { kind, alternatives } => self.group(*kind, alternatives, text, at),
                Item::Byte(_) | Item::Any | Item::Set { .. } => {
                    at.into_iter().filter_map(|i| item.step(text, i, self.modes())).collect()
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
        if sys::stack_is_low() {
            return BTreeSet::new();
        }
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
            // A `!` group that had no stack for its content takes each text.
            return self.ends(&self.items, text, BTreeSet::from([0])).contains(&text.len())
                && !STACK_RAN_OUT.get();
        }
        let (mut p, mut t) = (0, 0);
        // The item after the last `*`, and the text index where that `*` ends its next try.
        let mut star: Option<(usize, usize)> = None;
        loop {
            match self.items.get(p) {
                Some(Item::Star) => {
                    p += 1;
                    star = Some((p, t));
                    continue;
                }
                Some(&Item::Byte(b)) => {
                    if text.get(t) == Some(&b) {
                        p += 1;
                        t += 1;
                        continue;
                    }
                }
                Some(item) => {
                    if let Some(next) = item.step(text, t, self.modes()) {
                        p += 1;
                        t = next;
                        continue;
                    }
                }
                None if t == text.len() => return true,
                None => {}
            }
            let Some((after, tried)) = star else { return false };
            let Some(&byte) = text.get(tried) else { return false };
            p = after;
            t = tried
                + if byte.is_ascii() {
                    1
                } else {
                    text.get(tried..).map_or(1, |r| decode(r, self.bytes).1)
                };
            star = Some((after, t));
        }
    }

    /// The length of the longest start of `text` that matches. The parts between the stars match at
    /// the first place, and the last one at the last place.
    pub(crate) fn longest(&self, text: &[u8]) -> Option<usize> {
        if self.grouped() {
            return self.ends(&self.items, text, BTreeSet::from([0])).pop_last();
        }
        // The offset after `part` at `at`.
        let fits = |part: &[Item], at: usize| {
            part.iter().try_fold(at, |at, item| item.step(text, at, self.modes()))
        };
        let mut parts = self.items.split(|item| *item == Item::Star);
        let mut at = fits(parts.next()?, 0)?;
        let Some(last) = parts.next_back() else { return Some(at) };
        for part in parts {
            at = (at..=text.len())
                .filter(|&start| starts(text, start, self.bytes))
                .find_map(|start| fits(part, start))?;
        }
        (at..=text.len())
            .rev()
            .filter(|&start| starts(text, start, self.bytes))
            .find_map(|start| fits(last, start))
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
        let set = chars
            .get(i + 1..)
            .filter(|_| special && b == b'[')
            .and_then(|rest| parse_set(rest, false));
        // A set stays as it is: its quoted bytes need no backslash, also after a backslash from an
        // expansion (bash).
        let used = set.map_or(0, |(_, used)| used);
        if quoted(&(b, special)) {
            out.push(b'\\');
        }
        // The byte, then the rest of a set as it is.
        out.extend(bytes.iter().skip(i).take(1));
        i += 1;
        out.extend(bytes.iter().skip(i).take(used));
        i += used;
    }
    out
}

/// `items` with each ASCII letter as a set of its two cases.
fn fold_items(items: Vec<Item>) -> Vec<Item> {
    let fold = |item| match item {
        Item::Byte(b) => {
            let other = swap_case(u32::from(b));
            // A byte that has no other case stays a byte.
            if other == u32::from(b) {
                return Item::Byte(b);
            }
            Item::Set {
                negate: false,
                ranges: vec![(u32::from(b), u32::from(b)), (other, other)],
                classes: Vec::new(),
            }
        }
        Item::Group { kind, alternatives } => {
            Item::Group { kind, alternatives: alternatives.into_iter().map(fold_items).collect() }
        }
        other @ (Item::Any | Item::Star | Item::Set { .. }) => other,
    };
    items.into_iter().map(fold).collect()
}

/// `c` with its letter case changed; only ASCII letters change.
fn swap_case(c: u32) -> u32 {
    let swap = |b: u8| {
        u32::from(if b.is_ascii_uppercase() {
            b.to_ascii_lowercase()
        } else {
            b.to_ascii_uppercase()
        })
    };
    u8::try_from(c).ok().filter(u8::is_ascii).map_or(c, swap)
}

/// The first character of `text` (not empty) and its length in bytes. A byte that is not part of
/// valid UTF-8 is one character, with a value above every code point (bash). With `bytes` (the C
/// locale) each byte is one character.
#[inline]
pub(crate) fn decode(text: &[u8], bytes: bool) -> (u32, usize) {
    let Some(&b) = text.first() else { return (0, 0) };
    if bytes || b.is_ascii() {
        return (u32::from(b), 1);
    }
    let head = text.get(..4).unwrap_or(text);
    let valid = std::str::from_utf8(head)
        .or_else(|err| std::str::from_utf8(head.get(..err.valid_up_to()).unwrap_or_default()));
    valid
        .ok()
        .and_then(|valid| valid.chars().next())
        .map_or((0x11_0000 + u32::from(b), 1), |c| (u32::from(c), c.len_utf8()))
}

/// How many characters `text` has.
pub(crate) fn count(text: &[u8], bytes: bool) -> usize {
    if text.is_ascii() {
        return text.len();
    }
    // Bounded: each step takes at least one byte.
    let mut at = 0;
    for n in 0..=text.len() {
        let Some(rest) = text.get(at..).filter(|rest| !rest.is_empty()) else { return n };
        at += decode(rest, bytes).1;
    }
    text.len()
}

/// The offset in `text` of character number `n`, or the end.
pub(crate) fn offset(text: &[u8], n: usize, bytes: bool) -> usize {
    if text.is_ascii() {
        return n.min(text.len());
    }
    let mut at = 0;
    for _ in 0..n {
        match text.get(at..).filter(|rest| !rest.is_empty()) {
            Some(rest) => at += decode(rest, bytes).1,
            None => break,
        }
    }
    at
}

/// True when a character of `text` starts at `at`, or `at` is the end: it is not inside a valid
/// multibyte character.
pub(crate) fn starts(text: &[u8], at: usize, bytes: bool) -> bool {
    let inside = |back: usize| {
        at.checked_sub(back)
            .and_then(|from| text.get(from..))
            .is_some_and(|rest| decode(rest, bytes).1 > back)
    };
    bytes || text.get(at).is_none_or(|b| !(0x80..0xc0).contains(b) || !(1..4).any(inside))
}

/// Parses a bracket expression. `chars` starts after the `[`. Returns the set and the number of
/// bytes used, up to and with the closing `]`; `None` when there is no closing `]`. Character
/// classes are ranges of the POSIX locale; collating symbols and equivalence classes are one byte.
fn parse_set(chars: &[(u8, bool)], bytes: bool) -> Option<(Item, usize)> {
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
            classes.extend(class.iter().map(|&(low, high)| (u32::from(low), u32::from(high))));
            i += used;
            continue;
        }
        let (low, used) = element(chars, i, bytes)?;
        i += used;
        // `a-z`, unless the `-` is the last byte before the closing `]`.
        if let (Some(&(b'-', true)), Some(&(next, next_special))) = (chars.get(i), chars.get(i + 1))
            && !(next == b']' && next_special)
        {
            let (high, high_used) = element(chars, i + 1, bytes)?;
            ranges.push((low, high));
            i += 1 + high_used;
        } else {
            ranges.push((low, low));
        }
    }
}

/// The range endpoint at `at`: a character, or a one-byte collating symbol `[.c.]` or equivalence
/// class `[=c=]`. Gives the character and the bytes used.
fn element(chars: &[(u8, bool)], at: usize, bytes: bool) -> Option<(u32, usize)> {
    match chars.get(at..)? {
        [(b'[', true), (kind @ (b'.' | b'='), true), (c, _), (end, true), (b']', true), ..]
            if end == kind =>
        {
            Some((u32::from(*c), 5))
        }
        [] => None,
        rest => {
            let text: Vec<u8> = rest.iter().take(4).map(|&(b, _)| b).collect();
            Some(decode(&text, bytes))
        }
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
