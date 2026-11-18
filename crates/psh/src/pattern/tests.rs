use super::Pattern;
use crate::field::{Field, Origin};

/// A pattern from `text`; a byte after `\` is quoted.
fn field(text: &str) -> Field {
    let mut field = Field::default();
    let mut bytes = text.bytes();
    while let Some(b) = bytes.next() {
        if b == b'\\' {
            field.push(&[bytes.next().expect("a byte after the backslash")], Origin::Quoted);
        } else {
            field.push(&[b], Origin::Literal);
        }
    }
    field
}

fn check(cases: &[(&str, &str, bool)]) {
    for &(pattern, text, want) in cases {
        let got = Pattern::new(&field(pattern)).matches(text.as_bytes());
        assert_eq!(got, want, "pattern {pattern:?} on text {text:?}");
    }
}

#[test]
fn plain_bytes_match_whole_text_only() {
    check(&[("abc", "abc", true), ("abc", "ab", false), ("abc", "abcd", false), ("a", "b", false)]);
}

#[test]
fn empty_pattern_and_text() {
    check(&[("", "", true), ("", "a", false), ("a", "", false), ("*", "", true), ("?", "", false)]);
}

#[test]
fn star_matches_any_run() {
    check(&[
        ("*", "abc", true),
        ("a*", "a", true),
        ("a*c", "abbc", true),
        ("a*c", "abbcb", false),
        ("*a*a", "bab", false),
        ("*a*a", "baxa", true),
        ("**", "x", true),
        ("a*b*c", "aXbYbZc", true),
    ]);
}

#[test]
fn question_mark_matches_one_byte() {
    check(&[("?", "a", true), ("?", "ab", false), ("a?c", "abc", true), ("??", "\u{e9}", true)]);
}

#[test]
fn quoted_characters_are_plain() {
    check(&[
        ("\\*", "*", true),
        ("\\*", "a", false),
        ("a\\?", "a?", true),
        ("a\\?", "ab", false),
        ("\\[a]", "[a]", true),
        ("\\[a]", "a", false),
        ("[a\\]]", "]", true),
    ]);
}

#[test]
fn bracket_sets_and_ranges() {
    check(&[
        ("[abc]", "b", true),
        ("[abc]", "d", false),
        ("[a-c]", "b", true),
        ("[a-c]", "d", false),
        ("[a-cx-z]", "y", true),
        ("[c-a]", "b", false),
        ("[a-]", "-", true),
        ("[a-]", "a", true),
        ("[-a]", "-", true),
        ("[a\\-c]", "b", false),
        ("[a\\-c]", "-", true),
    ]);
}

#[test]
fn bracket_negation() {
    check(&[
        ("[!a]", "b", true),
        ("[!a]", "a", false),
        ("[^a]", "b", true),
        ("[^a]", "a", false),
        ("[!a-c]", "d", true),
        ("[!]", "!", false),
        ("[a!]", "!", true),
    ]);
}

#[test]
fn closing_bracket_first_is_a_member() {
    check(&[("[]a]", "]", true), ("[]a]", "a", true), ("[]a]", "b", false), ("[!]a]", "b", true)]);
}

#[test]
fn unmatched_open_bracket_is_plain() {
    check(&[
        ("[", "[", true),
        ("[a", "[a", true),
        ("[a", "a", false),
        ("a[", "a[", true),
        ("[!", "[!", true),
        ("[]", "[]", true),
    ]);
}

#[test]
fn matches_bytes_not_characters() {
    check(&[("?", "\u{e9}", false), ("??", "\u{e9}", true), ("[a-z]", "\u{e9}", false)]);
}
