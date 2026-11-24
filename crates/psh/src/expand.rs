//! Word expansion (XCU 2.6).

use std::borrow::Cow;

use psh_syntax::{Modifier, ParamFlag, Parameter, Subscript, Word, WordPart};

use crate::field::{Field, Origin};
use crate::shell::{DEFAULT_IFS, Flow, Shell, report};
use crate::{arith, dollar, glob, param, subst, sys};

/// The expansion steps that a word gets (0023).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    /// All steps, for command words: zero or more fields.
    Fields,

    /// No field splitting and no pathname expansion, for assignment values, redirection targets
    /// and pattern words: one field. Its origins stay for the pattern matcher.
    Single,

    /// As [`Self::Single`], for `[[ ]]`: `$@` is joined with spaces (bash).
    Test,

    /// For the word of `${v-word}` and `${v+word}`: the fields of `Fields` before field splitting,
    /// so that `"$@"` in the word keeps its field breaks.
    Pieces,
}

/// Where a tilde-prefix of a word is expanded (XCU 2.6.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tilde {
    /// Nowhere: the word is in double quotes.
    Off,

    /// At the start of the word.
    Word,

    /// At the start and after each `:`, in an assignment.
    Assignment,
}

/// The fields of one word while its parts expand. A field break (`"$@"`) moves `field` to
/// `done`.
#[derive(Debug, Default)]
pub(crate) struct Words {
    pub(crate) done: Vec<Field>,
    pub(crate) field: Field,
}

/// Expands `word`. An expansion error is written, and the result is the change of control flow.
pub(crate) fn expand(
    sh: &mut Shell,
    src: &str,
    word: &Word,
    mode: Mode,
) -> Result<Vec<Field>, Flow> {
    expand_word(sh, src, word, (mode, Tilde::Word))
}

/// Expands `word`; `tilde` tells where a tilde-prefix is expanded.
fn expand_word(
    sh: &mut Shell,
    src: &str,
    word: &Word,
    (mode, tilde): (Mode, Tilde),
) -> Result<Vec<Field>, Flow> {
    let mut words = Words::default();
    for (index, part) in word.parts.iter().enumerate() {
        if let WordPart::Literal(_, text) = part
            && tilde != Tilde::Off
            && text.contains('~')
        {
            let place = TildePlace { start: index == 0, end: index + 1 == word.parts.len() };
            expand_tilde(sh, text, place, tilde == Tilde::Assignment, &mut words.field);
        } else {
            expand_part(sh, src, part, (false, mode), &mut words)?;
        }
    }
    words.done.push(words.field);
    if mode != Mode::Fields {
        return Ok(words.done);
    }
    let ifs = sh.var(b"IFS").unwrap_or(DEFAULT_IFS);
    let mut fields = Vec::with_capacity(words.done.len());
    for field in &words.done {
        for piece in field.split(ifs) {
            if !sh.options.noglob && is_pattern(&piece) {
                match glob::expand(&piece, &sh.options) {
                    Ok(Some(matches)) => {
                        fields.extend(matches);
                        continue;
                    }
                    Ok(None) => {}
                    Err(message) => {
                        report(src, word.span.start, message);
                        return Err(Flow::Fatal(1));
                    }
                }
            }
            fields.push(piece);
        }
    }
    Ok(fields)
}

/// Expands the word of a `${v-word}` operator. In double quotes (`quoted`) it has no tilde-prefix.
pub(crate) fn expand_operand(
    sh: &mut Shell,
    src: &str,
    word: &Word,
    (mode, quoted): (Mode, bool),
) -> Result<Vec<Field>, Flow> {
    expand_word(sh, src, word, (mode, if quoted { Tilde::Off } else { Tilde::Word }))
}

/// Expands `word` to one field ([`Mode::Single`]).
pub(crate) fn expand_single(sh: &mut Shell, src: &str, word: &Word) -> Result<Field, Flow> {
    Ok(expand(sh, src, word, Mode::Single)?.pop().unwrap_or_default())
}

/// Expands the value of an assignment to one field ([`Mode::Single`]).
pub(crate) fn expand_assignment(sh: &mut Shell, src: &str, word: &Word) -> Result<Field, Flow> {
    Ok(expand_word(sh, src, word, (Mode::Single, Tilde::Assignment))?.pop().unwrap_or_default())
}

/// Expands the body of a here-document as in double quotes (XCU 2.7.4).
pub(crate) fn expand_body(sh: &mut Shell, src: &str, body: &[WordPart]) -> Result<Vec<u8>, Flow> {
    let mut words = Words::default();
    for part in body {
        expand_part(sh, src, part, (true, Mode::Single), &mut words)?;
    }
    Ok(words.field.into_bytes())
}

/// Where an unquoted text is in its word.
#[derive(Debug, Clone, Copy)]
struct TildePlace {
    /// The text starts the word.
    start: bool,

    /// Nothing follows the text in the word, so a tilde-prefix can end with it.
    end: bool,
}

/// Appends the unquoted `text` and expands its tilde-prefixes (XCU 2.6.1). A prefix runs from `~`
/// to the first `/` (in an assignment also `:`); a quoted or expanded part after it, in the same
/// word, ends the chance. `HOME` unset, or a user that does not exist, leaves the text as it is.
fn expand_tilde(sh: &Shell, text: &str, place: TildePlace, assignment: bool, field: &mut Field) {
    let mut rest = text;
    let mut start = place.start;
    while !rest.is_empty() {
        if start
            && rest.starts_with('~')
            && let Some(stop) = rest
                .find(|c| c == '/' || (assignment && c == ':'))
                .or(place.end.then_some(rest.len()))
            && let Some(home) = home(sh, rest.get(1..stop).unwrap_or_default())
        {
            rest = rest.get(stop..).unwrap_or_default();
            // The result counts as quoted, so an empty `HOME` still gives one empty field. A
            // trailing slash of `HOME` is not doubled by the slash of the word.
            field.mark_quoted();
            let cut = home.len() - usize::from(rest.starts_with('/') && home.ends_with(b"/"));
            field.push(home.get(..cut).unwrap_or_default(), Origin::Quoted);
            start = false;
            continue;
        }
        let cut =
            if assignment { rest.find(':').map_or(rest.len(), |i| i + 1) } else { rest.len() };
        let (run, after) = rest.split_at(cut);
        field.push(run.as_bytes(), Origin::Literal);
        // Without `assignment` the run is all of the text, and the loop ends.
        start = run.ends_with(':');
        rest = after;
    }
}

/// The folder for the tilde-prefix `name`: the value of `HOME` when empty, else the home folder
/// of the user.
fn home(sh: &Shell, name: &str) -> Option<Vec<u8>> {
    if name.is_empty() {
        return sh.var(b"HOME").map(<[u8]>::to_vec);
    }
    sys::home_of(name)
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
            // `"$@"` or `"${a[@]}"` alone gives no field when there is no value.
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
            let values: Vec<_> = sh.positional.iter().map(|v| Cow::from(v.as_slice())).collect();
            push_list(sh, &values, is_at(p), (quoted, mode), words);
        }
        WordPart::Parameter(p) => param::expand_param(sh, src, p, (quoted, mode), words)?,
        WordPart::CommandSubstitution(span, program) => {
            // shortcut: a text that defines an alias without the word "alias" (through eval or a
            // variable) is not read again line by line; upgrade when a case needs it.
            let inner = src.get(span.start + 2..span.end - 1);
            let again = inner.filter(|text| !sh.aliases.is_empty() || text.contains("alias"));
            field.push(&subst::output(sh, src, span.start, (program, again))?, origin(quoted));
        }
        // The spans of a backquoted program are offsets into its own text.
        WordPart::Backquoted(b) => {
            field.push(&subst::output(sh, &b.text, 0, (&b.program, None))?, origin(quoted));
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

/// True for `$@` (also `${@}`), and for `${a[@]}` in the forms that give each element.
fn is_at(param: &Parameter) -> bool {
    let elements =
        param.subscript == Some(Subscript::At) || param.flags().contains(&ParamFlag::Each);
    match param.modifier {
        Modifier::Plain => elements || param.name == "@",
        Modifier::Op { op, .. } => elements && op.is_pattern(),
        Modifier::Keys => elements,
        Modifier::Length => false,
    }
}

/// True for `$@` and `$*` without a modifier. The other forms use the joined value of
/// `Shell::param`.
fn is_positional_list(param: &Parameter) -> bool {
    matches!(param.modifier, Modifier::Plain)
        && param.flags().is_empty()
        && matches!(param.name.as_str(), "@" | "*")
}

/// Appends the values of `$@` (`at`) or `$*` (XCU 2.5.2), or of an array. Where a word is one
/// field, and for `"$*"`, the values are joined by the first byte of `IFS`. Otherwise each value is
/// a field: the field breaks are made here, and the split of unquoted ones is made later.
pub(crate) fn push_list(
    sh: &Shell,
    values: &[Cow<'_, [u8]>],
    at: bool,
    (quoted, mode): (bool, Mode),
    words: &mut Words,
) {
    let origin = origin(quoted);
    if matches!(mode, Mode::Single | Mode::Test) || (quoted && !at) {
        let separator = if at && mode == Mode::Test { b" " } else { join_separator(sh) };
        words.field.push(&values.join(separator), origin);
        return;
    }
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            words.done.push(std::mem::take(&mut words.field));
        }
        words.field.push(value, origin);
    }
}

/// The bytes between the values that are joined into one field: the first byte of `IFS`.
pub(crate) fn join_separator(sh: &Shell) -> &[u8] {
    match sh.var(b"IFS") {
        None => b" ",
        Some(ifs) => ifs.get(..1).unwrap_or_default(),
    }
}

/// True when `field` has a pattern character that is not quoted, so that pathname expansion
/// applies (XCU 2.13): `*`, `?`, or `[` with a `]` after it.
pub(crate) fn is_pattern(field: &Field) -> bool {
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
