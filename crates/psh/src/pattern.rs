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
    /// True when the single byte `c` matches. `Star` is handled by the caller.
    fn accepts(&self, c: u8) -> bool {
        match self {
            Self::Byte(b) => *b == c,
            Self::Any => true,
            Self::Star => false,
            Self::Set { negate, ranges } => {
                ranges.iter().any(|&(low, high)| low <= c && c <= high) != *negate
            }
        }
    }
}

/// A compiled pattern. Compile once, then match many texts (prefix and suffix removal try each
/// cut).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Pattern {
    items: Vec<Item>,
}

impl Pattern {
    /// Compiles `field`. A byte with the origin `Quoted` is a plain byte.
    pub(crate) fn new(field: &Field) -> Self {
        let (bytes, origin) = field.parts();
        let chars: Vec<(u8, bool)> =
            bytes.iter().zip(origin).map(|(&b, &o)| (b, o != Origin::Quoted)).collect();
        let mut items = Vec::new();
        let mut i = 0;
        while let Some(&(b, special)) = chars.get(i) {
            i += 1;
            items.push(match (b, special) {
                // A backslash that came from an expansion escapes the next byte (XCU 2.13.1).
                (b'\\', true) => match chars.get(i) {
                    Some(&(next, _)) => {
                        i += 1;
                        Item::Byte(next)
                    }
                    None => Item::Byte(b),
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
        Self { items }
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
                (Some(item), Some(&c)) if item.accepts(c) => {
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
}

/// Parses a bracket expression. `chars` starts after the `[`. Returns the set and the number of
/// bytes used, up to and with the closing `]`; `None` when there is no closing `]`.
fn parse_set(chars: &[(u8, bool)]) -> Option<(Item, usize)> {
    let mut i = 0;
    let negate = matches!(chars.first(), Some(&(b'!' | b'^', true)));
    if negate {
        i += 1;
    }
    let first = i;
    let mut ranges = Vec::new();
    loop {
        let &(low, special) = chars.get(i)?;
        if low == b']' && special && i > first {
            return Some((Item::Set { negate, ranges }, i + 1));
        }
        // `a-z`, unless the `-` is the last byte before the closing `]`.
        if let (Some(&(b'-', true)), Some(&(high, high_special))) =
            (chars.get(i + 1), chars.get(i + 2))
            && !(high == b']' && high_special)
        {
            ranges.push((low, high));
            i += 3;
        } else {
            ranges.push((low, low));
            i += 1;
        }
    }
}

#[cfg(test)]
mod tests;
