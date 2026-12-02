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
    let cases: [(&str, &str, bool); 84] = [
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
        ("?", "\u{e9}", true),
        ("??", "\u{e9}", false),
        ("?", "\u{1f600}", true),
        ("[\u{e9}]", "\u{e9}", true),
        ("[\u{e0}-\u{ff}]", "\u{e9}", true),
        ("[!a]", "\u{e9}", true),
        ("*?", "\u{e9}", true),
        ("a*?", "a\u{e9}", true),
        ("?*?", "\u{e9}", false),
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
    let cases: [(&str, &str, Option<usize>); 18] = [
        ("?", "\u{e9}x", Some(2)),
        ("*?", "\u{e9}", Some(2)),
        ("\u{e9}*", "\u{e9}a", Some(3)),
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
        let got = Pattern::test(&field(pattern), &Options::default());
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
        let got = Pattern::test(&field(pattern), &Options::default())
            .folded(true)
            .matches(text.as_bytes());
        assert_eq!(got, want, "pattern {pattern:?} on text {text:?}");
    }
}

#[test]
fn nested_groups_are_bounded() {
    let start = std::time::Instant::now();
    let deep = |n| format!("{}a{}", "@(".repeat(n), ")".repeat(n));
    assert!(Pattern::test(&field("+(+(+(a)))"), &Options::default()).matches(&[b'a'; 5000]));
    assert!(Pattern::test(&field(&deep(64)), &Options::default()).matches(b"a"));
    assert!(Pattern::test(&field(&deep(66)), &Options::default()).matches(b"@(@(a))"));
    assert!(!Pattern::test(&field(&deep(20_000)), &Options::default()).matches(b"a"));
    assert!(start.elapsed() < std::time::Duration::from_secs(1), "took {:?}", start.elapsed());
}

/// Characters of a text with an invalid byte: each bad byte is one character.
#[test]
fn character_helpers() {
    use super::{count, decode, offset, starts};
    let text = "a\u{e9}\u{1f600}".as_bytes().to_vec();
    let bad = [b'a', 0xff, 0xc3, b'b'];
    assert_eq!(decode(&text[1..], false), (0xe9, 2));
    assert_eq!(decode(&text[3..], false), (0x1f600, 4));
    assert_eq!(decode(&bad[1..], false), (0x11_0000 + 0xff, 1));
    assert_eq!(decode(&bad[2..], false), (0x11_0000 + 0xc3, 1));
    assert_eq!(decode(b"", false), (0, 0));
    assert_eq!((count(&text, false), count(&bad, false), count(b"", false)), (3, 4, 0));
    assert_eq!(
        (offset(&text, 0, false), offset(&text, 2, false), offset(&text, 9, false)),
        (0, 3, 7)
    );
    let at: Vec<bool> = (0..=7).map(|i| starts(&text, i, false)).collect();
    assert_eq!(at, [true, true, false, true, false, false, false, true]);
    assert!(starts(&bad, 2, false) && starts(&bad, 3, false));
    // A lone continuation byte after an ASCII byte is a character of its own.
    assert!(starts(&[b'a', 0xa9], 1, false));
    assert!(!starts(&[0xc3, 0xa9], 1, false) && starts(&[0xc3, 0xa9], 1, true));
}

/// In the C locale a character is a byte.
#[test]
fn c_locale_counts_bytes() {
    use super::{count, decode, offset, starts};
    let text = "\u{e9}".as_bytes();
    assert_eq!((count(text, true), decode(text, true), offset(text, 1, true)), (2, (0xc3, 1), 1));
    assert!(starts(text, 1, true));
    let options = Options { bytes: true, ..Options::default() };
    let pattern = |source: &str| Pattern::new(&field(source), &options);
    assert!(!pattern("?").matches(text) && pattern("??").matches(text));
    assert!(pattern("[\u{e9}]??").matches("\u{e9}a".as_bytes()));
    assert_eq!(pattern("*?").longest(text), Some(2));
}

#[test]
fn literal_and_bytes_flags() {
    let pattern = |text: &str, bytes: bool| {
        Pattern::new(&field(text), &Options { bytes, ..Options::default() })
    };
    assert!(pattern("ab", false).literal() && pattern("", false).literal());
    assert!(!pattern("a?", false).literal() && !pattern("[a]", false).literal());
    assert!(!pattern("a*", false).literal());
    assert!(!pattern("ab", false).bytes() && pattern("ab", true).bytes());
}

/// The regular expression of a word: `(byte, origin)` pairs, `q` for a quoted byte.
#[test]
fn regex_rows() {
    let build = |text: &str| {
        let mut field = Field::default();
        let mut bytes = text.bytes();
        while let Some(b) = bytes.next() {
            let quoted = b == b'q';
            let b = if quoted { bytes.next().expect("a byte after q") } else { b };
            field.push(&[b], if quoted { Origin::Quoted } else { Origin::Literal });
        }
        String::from_utf8(super::regex(&field)).expect("text")
    };
    // A set keeps its quoted bytes as they are; outside a set a quoted special byte is escaped.
    assert_eq!(build("[aq.]"), "[a.]");
    assert_eq!(build("aq.]"), "a\\.]");
    assert_eq!(build("xaq.]"), "xa\\.]");
    assert_eq!(build("\\[aq.]"), "\\[a.]");
    assert_eq!(build("\\q.a"), "\\\\.a");
    // The bytes after a set are still escaped.
    assert_eq!(build("[aq.]q."), "[a.]\\.");
}

/// Matching without case folds each letter of a literal, also in a group.
#[test]
fn folded_literals() {
    let pattern = |text: &str| Pattern::new(&field(text), &Options::default()).folded(true);
    assert!(pattern("aBc").matches(b"AbC") && !pattern("aBc").matches(b"AbD"));
    assert!(pattern("1a").matches(b"1A") && !pattern("1a").matches(b"2A"));
    assert_eq!(pattern("a*B").longest(b"xAb"), None);
    assert_eq!(pattern("a*B").longest(b"AxxB"), Some(4));
    let extended = Options { extglob: true, ..Options::default() };
    let group = Pattern::new(&field("@(ab|c)d"), &extended).folded(true);
    assert!(group.matches(b"AbD") && group.matches(b"Cd"));
}
