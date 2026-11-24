//! Shell patterns (XCU 2.13.1) over bytes.

use crate::field::{Field, Origin};

/// One element of a pattern.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Item {
    Byte(u8),

    /// `?`.
    Any,

    /// `*`.
    Star,

    /// A bracket expression: inclusive byte ranges, and whether `!` or `^` reversed them.
    Set {
        negate: bool,
        ranges: Vec<(u8, u8)>,
    },
}

impl Item {
    /// True when the single byte `c` matches, also as the other case of its letter when `fold`.
    /// `Star` is handled by the caller.
    fn accepts(&self, c: u8, fold: bool) -> bool {
        let is = |byte: u8| match self {
            Self::Byte(b) => *b == byte,
            Self::Any => true,
            Self::Star => false,
            Self::Set { ranges, .. } => {
                ranges.iter().any(|&(low, high)| low <= byte && byte <= high)
            }
        };
        // The set folds before it is negated.
        let found = is(c) || fold && is(swap_case(c));
        match self {
            Self::Set { negate, .. } => found != *negate,
            Self::Byte(_) | Self::Any | Self::Star => found,
        }
    }
}

/// A compiled pattern. Compile once, then match many texts (prefix and suffix removal try each
/// cut).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Pattern {
    items: Vec<Item>,

    /// True when a byte also matches the same letter in the other case.
    fold: bool,
}

impl Pattern {
    /// Compiles `field`. A byte with the origin `Quoted` is a plain byte.
    pub(crate) fn new(field: &Field) -> Self {
        Self::compile(field, false)
    }

    /// As [`Self::new`], for `[[ ]]`.
    pub(crate) fn test(field: &Field) -> Self {
        Self::compile(field, true)
    }

    fn compile(field: &Field, test: bool) -> Self {
        let (bytes, origin) = field.parts();
        let chars: Vec<(u8, bool)> =
            bytes.iter().zip(origin).map(|(&b, &o)| (b, o != Origin::Quoted)).collect();
        let mut items = Vec::new();
        let mut i = 0;
        while let Some(&(b, special)) = chars.get(i) {
            i += 1;
            items.push(match (b, special) {
                // A backslash that came from an expansion escapes the next byte (XCU 2.13.1), in
                // `[[ ]]` not a quoted special one (bash).
                (b'\\', true) => match chars.get(i) {
                    Some(&(next, unquoted))
                        if unquoted || !test || !b"-.:=()*?[]|!^#%\\".contains(&next) =>
                    {
                        i += 1;
                        Item::Byte(next)
                    }
                    _ => Item::Byte(b),
                },
                (b'*', true) => Item::Star,
                (b'?', true) => Item::Any,
                (b'[', true) => match chars.get(i..).and_then(parse_set) {
                    Some((set, used)) => {
                        i += used;
                        set
                    }
                    None => Item::Byte(b),
                },
                _ => Item::Byte(b),
            });
        }
        Self { items, fold: false }
    }

    /// The same pattern, matching without case when `fold` is true.
    pub(crate) const fn folded(mut self, fold: bool) -> Self {
        self.fold = fold;
        self
    }

    /// True when the whole of `text` matches.
    pub(crate) fn matches(&self, text: &[u8]) -> bool {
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
    let mut ranges = Vec::new();
    loop {
        let &(byte, special) = chars.get(i)?;
        if byte == b']' && special && i > first {
            return Some((Item::Set { negate, ranges }, i + 1));
        }
        if let Some((class, used)) = class(chars.get(i..)?) {
            ranges.extend_from_slice(class);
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
