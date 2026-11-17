//! Word expansion (XCU 2.6).

use psh_syntax::{Word, WordPart};

use crate::dollar;
use crate::field::{Field, Origin};

/// A word part or a form that the shell can not expand yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Unsupported {
    /// The byte offset of the part in the source.
    pub(crate) offset: usize,

    /// The name of the feature, for the error message.
    pub(crate) feature: &'static str,
}

/// Expands `word` to one field.
pub(crate) fn expand(word: &Word) -> Result<Field, Unsupported> {
    let mut field = Field::default();
    for (index, part) in word.parts.iter().enumerate() {
        if let WordPart::Literal(span, text) = part {
            if index == 0 && text.starts_with('~') {
                return Err(unsupported(span.start, "tilde expansion"));
            }
            if is_pattern(text) {
                return Err(unsupported(span.start, "pathname expansion"));
            }
            field.push(text.as_bytes(), Origin::Literal);
        } else {
            quoted_part(&mut field, part)?;
        }
    }
    Ok(field)
}

/// Appends a part that is quoted or inside double quotes.
fn quoted_part(field: &mut Field, part: &WordPart) -> Result<(), Unsupported> {
    match part {
        WordPart::Literal(_, text) | WordPart::SingleQuoted(_, text) => {
            field.mark_quoted();
            field.push(text.as_bytes(), Origin::Quoted);
        }
        WordPart::Escaped(_, c) => {
            field.push(c.encode_utf8(&mut [0; 4]).as_bytes(), Origin::Quoted);
        }
        WordPart::DoubleQuoted(_, parts) => {
            field.mark_quoted();
            for inner in parts {
                quoted_part(field, inner)?;
            }
        }
        WordPart::DollarSingleQuoted(_, text) => {
            field.mark_quoted();
            field.push(&dollar::decode(text), Origin::Quoted);
        }
        WordPart::Parameter(p) => return Err(unsupported(p.span.start, "parameter expansion")),
        WordPart::CommandSubstitution(span, _) => {
            return Err(unsupported(span.start, "command substitution"));
        }
        WordPart::Backquoted(b) => return Err(unsupported(b.span.start, "command substitution")),
        WordPart::Arithmetic(span, _) => {
            return Err(unsupported(span.start, "arithmetic expansion"));
        }
    }
    Ok(())
}

const fn unsupported(offset: usize, feature: &'static str) -> Unsupported {
    Unsupported { offset, feature }
}

/// True when unquoted `text` has a pattern character, so that pathname expansion applies
/// (XCU 2.13): `*`, `?`, or `[` with a `]` after it.
fn is_pattern(text: &str) -> bool {
    text.contains(['*', '?'])
        || text
            .find('[')
            .is_some_and(|i| text.get(i..).is_some_and(|t| t.contains(']')))
}
