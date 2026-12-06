use super::{Field, Origin};

#[test]
fn push_gives_each_byte_its_origin() {
    let mut field = Field::default();
    field.push(b"ab", Origin::Literal);
    field.push(b"c", Origin::Quoted);
    field.push(b"", Origin::Literal);
    field.push(b"d", Origin::Literal);
    let (bytes, origin) = field.parts();
    assert_eq!(bytes, b"abcd", "bytes in push order");
    assert_eq!(
        origin,
        [Origin::Literal, Origin::Literal, Origin::Quoted, Origin::Literal],
        "one origin for each byte"
    );
}

#[test]
fn has_quoted_part() {
    // The parts, whether `""` marks the field, the answer.
    type Parts = &'static [(&'static str, Origin)];
    let rows: [(Parts, bool, bool); 3] = [
        (&[("a", Origin::Literal)], false, false),
        (&[("a", Origin::Literal), ("b", Origin::Quoted)], false, true),
        (&[], true, true),
    ];
    for (parts, marked, want) in rows {
        let mut field = field(parts);
        if marked {
            field.mark_quoted();
        }
        assert_eq!(field.has_quoted_part(), want, "{parts:?}, marked: {marked}");
        let text: String = parts.iter().map(|part| part.0).collect();
        assert_eq!(field.into_bytes(), text.as_bytes(), "\"\" gives no byte");
    }
}

#[test]
fn quote_removal_keeps_the_bytes() {
    let mut field = Field::default();
    field.push(b"x", Origin::Quoted);
    field.push(b"y", Origin::Literal);
    assert_eq!(field.into_bytes(), b"xy", "bytes after quote removal");
}

/// Builds a field from parts, each with one origin.
fn field(parts: &[(&str, Origin)]) -> Field {
    let mut field = Field::default();
    for &(text, origin) in parts {
        field.push(text.as_bytes(), origin);
    }
    field
}

/// The bytes of each field that `split` gives.
fn split(parts: &[(&str, Origin)], ifs: &str) -> Vec<String> {
    field(parts)
        .split(ifs.as_bytes())
        .into_iter()
        .map(|f| String::from_utf8(f.into_bytes()).unwrap())
        .collect()
}

#[test]
fn split_table() {
    use Origin::{Expanded as E, Literal as L, Quoted as Q};
    type Case = (&'static str, &'static [(&'static str, Origin)], &'static [&'static str]);
    let cases: &[Case] = &[
        // White space IFS.
        (" \t\n", &[("a b", E)], &["a", "b"]),
        (" \t\n", &[("  a \t\n b  ", E)], &["a", "b"]),
        (" \t\n", &[("a\tb\nc", E)], &["a", "b", "c"]),
        (" \t\n", &[("   ", E)], &[]),
        (" \t\n", &[("", E)], &[]),
        (" ", &[("a\tb", E)], &["a\tb"]),
        // Non-white-space IFS.
        (":", &[("a:b", E)], &["a", "b"]),
        (":", &[("a::b", E)], &["a", "", "b"]),
        (":", &[(":a", E)], &["", "a"]),
        (":", &[("a:", E)], &["a"]),
        (":", &[("a::", E)], &["a", ""]),
        (":", &[(":", E)], &[""]),
        (":", &[("a b", E)], &["a b"]),
        // White space next to a non-white-space byte is one separator.
        (" :", &[("a :b", E)], &["a", "b"]),
        (" :", &[("a: b", E)], &["a", "b"]),
        (" :", &[("a : b", E)], &["a", "b"]),
        (" :", &[("a : :b", E)], &["a", "", "b"]),
        (" :", &[(" :a", E)], &["", "a"]),
        (" :", &[("a: ", E)], &["a"]),
        (" :", &[("a:b  c", E)], &["a", "b", "c"]),
        // Empty IFS: no split.
        ("", &[("a b:c", E)], &["a b:c"]),
        // Only expanded bytes split.
        (" ", &[("a b", Q)], &["a b"]),
        (" ", &[("a b", L)], &["a b"]),
        (" ", &[("a", L), (" b", E)], &["a", "b"]),
        (" ", &[("a b", E), ("c", Q)], &["a", "bc"]),
        (" ", &[("a", Q), (" ", E), ("b", Q)], &["a", "b"]),
        (":", &[("a", L), (":", L), ("b", E)], &["a:b"]),
        // Empty fields.
        (" ", &[("", L)], &[]),
        (" ", &[("", Q)], &[""]),
        // Several bytes of IFS.
        (":;", &[("a;b:c", E)], &["a", "b", "c"]),
    ];
    for &(ifs, parts, want) in cases {
        assert_eq!(split(parts, ifs), want, "ifs {ifs:?}, parts {parts:?}");
    }
}

#[test]
fn split_keeps_the_origins() {
    let fields = field(&[("a", Origin::Literal), ("b c", Origin::Expanded), ("d", Origin::Quoted)])
        .split(b" ");
    assert_eq!(fields.len(), 2, "two fields");
    assert_eq!(fields[0].parts().1, [Origin::Literal, Origin::Expanded], "first field");
    assert_eq!(fields[1].parts().1, [Origin::Expanded, Origin::Quoted], "second field");
}

#[test]
fn split_quoted_part_gives_a_field_when_empty() {
    let mut empty = Field::default();
    empty.mark_quoted();
    empty.push(b" ", Origin::Expanded);
    let fields = empty.split(b" ");
    assert_eq!(fields.len(), 1, "the quotes make one field");
    assert!(fields[0].parts().0.is_empty(), "and it is empty");
}

#[test]
fn a_word_appended_unquoted_is_split_later_except_its_quoted_bytes() {
    let mut word = Field::default();
    word.push(b"a", Origin::Literal);
    word.push(b"b", Origin::Quoted);
    word.push(b"c", Origin::Expanded);
    let mut field = Field::default();
    field.append_word(&word, false);
    assert_eq!(field.parts().0, b"abc", "bytes");
    assert_eq!(
        field.parts().1,
        [Origin::Expanded, Origin::Quoted, Origin::Expanded],
        "unquoted bytes are Expanded; a quoted byte stays Quoted"
    );
    assert!(field.has_quoted_part(), "the word had a quoted part");
}

#[test]
fn a_word_appended_in_quotes_is_all_quoted() {
    let mut word = Field::default();
    word.push(b"ab", Origin::Literal);
    let mut field = Field::default();
    field.append_word(&word, true);
    assert_eq!(field.parts().1, [Origin::Quoted; 2], "all bytes Quoted");
    let mut empty = Field::default();
    let mut quoted_empty = Field::default();
    quoted_empty.mark_quoted();
    empty.append_word(&quoted_empty, false);
    assert!(empty.has_quoted_part(), "an empty quoted word keeps the quoted part");
}
