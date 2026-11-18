//! Word expansion (XCU 2.6).

use psh_syntax::{Word, WordPart};

use crate::field::{Field, Origin};
use crate::shell::{Flow, Shell, unsupported};
use crate::{dollar, param};

/// The expansion steps that a word gets (0023).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    /// All steps, for command words: zero or more fields.
    Fields,

    /// No field splitting and no pathname expansion, for assignment values, redirection targets
    /// and pattern words: one field. Its origins stay for the pattern matcher.
    Single,
}

/// The fields of one word while its parts expand. A field break (`"$@"`) moves `field` to
/// `done`.
#[derive(Debug, Default)]
struct Words {
    done: Vec<Field>,
    field: Field,
}

/// Expands `word`. An expansion error is written, and the result is the change of control flow.
pub(crate) fn expand(
    sh: &mut Shell,
    src: &str,
    word: &Word,
    mode: Mode,
) -> Result<Vec<Field>, Flow> {
    let mut words = Words::default();
    for (index, part) in word.parts.iter().enumerate() {
        if index == 0
            && let WordPart::Literal(span, text) = part
            && text.starts_with('~')
        {
            return unsupported(src, span.start, "tilde expansion");
        }
        expand_part(sh, src, part, false, &mut words)?;
    }
    words.done.push(words.field);
    if mode == Mode::Single {
        return Ok(words.done);
    }
    let mut fields = Vec::with_capacity(words.done.len());
    for field in words.done {
        if is_pattern(&field) {
            return unsupported(src, word.span.start, "pathname expansion");
        }
        // An unquoted expansion that is empty gives no field; `""` gives one.
        if !field.parts().0.is_empty() || field.has_quoted_part() {
            fields.push(field);
        }
    }
    Ok(fields)
}

/// Expands `word` to one field ([`Mode::Single`]).
pub(crate) fn expand_single(sh: &mut Shell, src: &str, word: &Word) -> Result<Field, Flow> {
    Ok(expand(sh, src, word, Mode::Single)?.pop().unwrap_or_default())
}

/// Appends the expansion of `part`. `quoted` is true inside double quotes.
fn expand_part(
    sh: &mut Shell,
    src: &str,
    part: &WordPart,
    quoted: bool,
    words: &mut Words,
) -> Result<(), Flow> {
    let field = &mut words.field;
    match part {
        WordPart::Literal(_, text) if !quoted => field.push(text.as_bytes(), Origin::Literal),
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
                expand_part(sh, src, inner, true, words)?;
            }
        }
        WordPart::DollarSingleQuoted(_, text) => {
            field.mark_quoted();
            field.push(&dollar::decode(text), Origin::Quoted);
        }
        WordPart::Parameter(p) => param::expand(sh, src, p, quoted, field)?,
        WordPart::CommandSubstitution(span, _) => {
            return unsupported(src, span.start, "command substitution");
        }
        WordPart::Backquoted(b) => return unsupported(src, b.span.start, "command substitution"),
        WordPart::Arithmetic(span, _) => {
            return unsupported(src, span.start, "arithmetic expansion");
        }
    }
    Ok(())
}

/// True when `field` has a pattern character that is not quoted, so that pathname expansion
/// applies (XCU 2.13): `*`, `?`, or `[` with a `]` after it.
fn is_pattern(field: &Field) -> bool {
    let (bytes, origin) = field.parts();
    let mut open = false;
    for (&b, &o) in bytes.iter().zip(origin) {
        if o == Origin::Quoted {
            continue;
        }
        match b {
            b'*' | b'?' => return true,
            b'[' => open = true,
            b']' if open => return true,
            _ => {}
        }
    }
    false
}
