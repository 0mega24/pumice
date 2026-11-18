//! Word expansion (XCU 2.6).

use psh_syntax::{Modifier, Parameter, Word, WordPart};

use crate::field::{Field, Origin};
use crate::shell::{DEFAULT_IFS, Flow, Shell, unsupported};
use crate::{arith, dollar, param, subst};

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
        expand_part(sh, src, part, (false, mode), &mut words)?;
    }
    words.done.push(words.field);
    if mode == Mode::Single {
        return Ok(words.done);
    }
    let ifs = sh.var(b"IFS").unwrap_or(DEFAULT_IFS);
    let mut fields = Vec::with_capacity(words.done.len());
    for field in &words.done {
        for piece in field.split(ifs) {
            if is_pattern(&piece) {
                return unsupported(src, word.span.start, "pathname expansion");
            }
            fields.push(piece);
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
    (quoted, mode): (bool, Mode),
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
            // `"$@"` alone gives no field when there is no parameter.
            if !matches!(parts.as_slice(), [WordPart::Parameter(p)] if is_at(p)) {
                field.mark_quoted();
            }
            for inner in parts {
                expand_part(sh, src, inner, (true, mode), words)?;
            }
        }
        WordPart::DollarSingleQuoted(_, text) => {
            field.mark_quoted();
            field.push(&dollar::decode(text), Origin::Quoted);
        }
        WordPart::Parameter(p) if is_positional_list(p) => {
            expand_positional(sh, is_at(p), quoted, mode, words);
        }
        WordPart::Parameter(p) => param::expand(sh, src, p, quoted, field)?,
        WordPart::CommandSubstitution(span, program) => {
            field.push(&subst::output(sh, src, span.start, program)?, origin(quoted));
        }
        // The spans of a backquoted program are offsets into its own text.
        WordPart::Backquoted(b) => {
            field.push(&subst::output(sh, &b.text, 0, &b.program)?, origin(quoted));
        }
        WordPart::Arithmetic(span, text) => {
            field.push(&arith::expand(sh, src, span.start, text)?, origin(quoted));
        }
    }
    Ok(())
}

/// The origin of the bytes of an expansion, inside double quotes or not.
const fn origin(quoted: bool) -> Origin {
    if quoted { Origin::Quoted } else { Origin::Expanded }
}

/// True for `$@` (also `${@}`).
fn is_at(param: &Parameter) -> bool {
    matches!(param.modifier, Modifier::Plain) && param.name == "@"
}

/// True for `$@` and `$*` without a modifier. The other forms use the joined value of
/// `Shell::param`.
fn is_positional_list(param: &Parameter) -> bool {
    is_at(param) || (matches!(param.modifier, Modifier::Plain) && param.name == "*")
}

/// Appends `$@` (`at`) or `$*` (XCU 2.5.2). Where a word is one field, and for `"$*"`, the
/// parameters are joined by the first byte of `IFS`. Otherwise each parameter is a field: the
/// field breaks are made here, and the split of unquoted ones is made later.
fn expand_positional(sh: &Shell, at: bool, quoted: bool, mode: Mode, words: &mut Words) {
    let origin = origin(quoted);
    if mode == Mode::Single || (quoted && !at) {
        let separator = match sh.var(b"IFS") {
            None => b" ",
            Some(ifs) => ifs.get(..1).unwrap_or_default(),
        };
        words.field.push(&sh.positional.join(separator), origin);
        return;
    }
    for (index, value) in sh.positional.iter().enumerate() {
        if index > 0 {
            words.done.push(std::mem::take(&mut words.field));
        }
        words.field.push(value, origin);
    }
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
