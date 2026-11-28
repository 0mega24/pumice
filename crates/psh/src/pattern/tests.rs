use super::Pattern;
use crate::field::{Field, Origin};
use crate::shell::Options;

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
        let got = Pattern::new(&field(pattern), &Options::default()).matches(text.as_bytes());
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
        let got = Pattern::new(&field(pattern), &Options::default()).longest(text.as_bytes());
        assert_eq!(got, want, "pattern {pattern:?} on text {text:?}");
    }
}

/// Each text, the length of its longest start that matches. The whole matches when that is all.
#[test]
fn extended_cases() {
    for (pattern, text, want) in [
        ("*(ab)", "ababa", Some(4)),
        ("+(a|b)", "c", None),
        ("+(a*)b", "aXaXb", Some(5)),
        ("!(a|ab)", "ab", Some(0)),
        ("@(a[)|]b)", "a)b", Some(3)),
        ("@(a((b|))c)d", "a((b|))cd", Some(9)),
        ("@(a|b", "@(a|b", Some(5)),
        ("?(a|*(b", "x(a|yy(b", Some(8)),
        ("@(a\\|b\\))", "a|b)", Some(4)),
        ("\\@(a)", "@(a)", Some(4)),
        ("?(*)x", "x", Some(1)),
    ] {
        let got = Pattern::test(&field(pattern));
        assert_eq!(got.longest(text.as_bytes()), want, "pattern {pattern:?} on text {text:?}");
        let whole = want == Some(text.len());
        assert_eq!(got.matches(text.as_bytes()), whole, "pattern {pattern:?} on text {text:?}");
    }
    // With no case, the bytes and ranges of a set fold, not its classes (bash).
    for (pattern, text, want) in [
        ("@(a|[b-c])", "B", true),
        ("[[:upper:]]", "a", false),
        ("[![:upper:]]", "a", true),
        ("[a[:digit:]]", "A", true),
        ("[![:digit:]a]", "A", false),
    ] {
        let got = Pattern::test(&field(pattern)).folded(true).matches(text.as_bytes());
        assert_eq!(got, want, "pattern {pattern:?} on text {text:?}");
    }
}

#[test]
fn nested_groups_are_bounded() {
    let start = std::time::Instant::now();
    let deep = |n| format!("{}a{}", "@(".repeat(n), ")".repeat(n));
    assert!(Pattern::test(&field("+(+(+(a)))")).matches(&[b'a'; 5000]));
    assert!(Pattern::test(&field(&deep(64))).matches(b"a"));
    assert!(Pattern::test(&field(&deep(66))).matches(b"@(@(a))"));
    assert!(!Pattern::test(&field(&deep(20_000))).matches(b"a"));
    assert!(start.elapsed() < std::time::Duration::from_secs(1), "took {:?}", start.elapsed());
}
