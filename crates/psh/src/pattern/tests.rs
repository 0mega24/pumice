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

#[test]
fn matcher_cases() {
    let cases: [(&str, &str, bool); 78] = [
        ("abc", "abc", true),
        ("abc", "ab", false),
        ("abc", "abcd", false),
        ("a", "b", false),
        ("", "", true),
        ("", "a", false),
        ("a", "", false),
        ("*", "", true),
        ("?", "", false),
        ("*", "abc", true),
        ("a*", "a", true),
        ("a*c", "abbc", true),
        ("a*c", "abbcb", false),
        ("*a*a", "bab", false),
        ("*a*a", "baxa", true),
        ("**", "x", true),
        ("a*b*c", "aXbYbZc", true),
        ("?", "a", true),
        ("?", "ab", false),
        ("a?c", "abc", true),
        ("??", "\u{e9}", true),
        ("\\*", "*", true),
        ("\\*", "a", false),
        ("a\\?", "a?", true),
        ("a\\?", "ab", false),
        ("\\[a]", "[a]", true),
        ("\\[a]", "a", false),
        ("[a\\]]", "]", true),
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
        ("[!a]", "b", true),
        ("[!a]", "a", false),
        ("[^a]", "b", true),
        ("[^a]", "a", false),
        ("[!a-c]", "d", true),
        ("[!]", "!", false),
        ("[a!]", "!", true),
        ("[]a]", "]", true),
        ("[]a]", "a", true),
        ("[]a]", "b", false),
        ("[!]a]", "b", true),
        ("[", "[", true),
        ("[a", "[a", true),
        ("[a", "a", false),
        ("a[", "a[", true),
        ("[!", "[!", true),
        ("[]", "[]", true),
        ("?", "\u{e9}", false),
        ("??", "\u{e9}", true),
        ("[a-z]", "\u{e9}", false),
        ("[[:lower:]]", "a", true),
        ("[[:alnum:]]", "5", true),
        ("[[:alpha:]]", "5", false),
        ("[[:alpha:]]", "q", true),
        ("[[:blank:]]", "\t", true),
        ("[[:cntrl:]]", "\u{1}", true),
        ("[[:graph:]]", "!", true),
        ("[[:print:]]", " ", true),
        ("[[:space:]]", "\n", true),
        ("[[:upper:]]", "A", true),
        ("[[:punct:]]", "!", true),
        ("[[:xdigit:]]", "f", true),
        ("[[.a=]]", "a", false),
        ("[[:lower:]]", "A", false),
        ("[![:digit:]]", "a", true),
        ("[x[:digit:]]", "x", true),
        ("[[.-.]a]", "-", true),
        ("[[.0.]-[.2.]]", "1", true),
        ("[[=a=]]", "a", true),
    ];
    for (pattern, text, want) in cases {
        let got = Pattern::new(&field(pattern)).matches(text.as_bytes());
        assert_eq!(got, want, "pattern {pattern:?} on text {text:?}");
    }
}

#[test]
fn longest_cases() {
    let cases: [(&str, &str, Option<usize>); 15] = [
        ("ab", "abc", Some(2)),
        ("ab", "ac", None),
        ("abc", "ab", None),
        ("", "ab", Some(0)),
        ("*", "abc", Some(3)),
        ("*", "", Some(0)),
        ("a*", "abc", Some(3)),
        ("*b", "abbc", Some(3)),
        ("a*b", "axbxbx", Some(5)),
        ("a*b", "axx", None),
        ("ab*b", "ab", None),
        ("a*b*c", "abcbcx", Some(5)),
        ("a*bc*c", "abc", None),
        ("a*\\*", "ab*c", Some(3)),
        ("?**[b]", "bbab!", Some(4)),
    ];
    for (pattern, text, want) in cases {
        let got = Pattern::new(&field(pattern)).longest(text.as_bytes());
        assert_eq!(got, want, "pattern {pattern:?} on text {text:?}");
    }
}
