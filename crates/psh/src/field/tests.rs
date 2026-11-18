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
fn literal_text_is_not_a_quoted_part() {
    let mut field = Field::default();
    field.push(b"a", Origin::Literal);
    assert!(!field.has_quoted_part(), "literal text only");
}

#[test]
fn quoted_text_is_a_quoted_part() {
    let mut field = Field::default();
    field.push(b"a", Origin::Literal);
    field.push(b"b", Origin::Quoted);
    assert!(field.has_quoted_part(), "quoted byte");
}

#[test]
fn empty_quotes_are_a_quoted_part() {
    let mut field = Field::default();
    field.mark_quoted();
    assert!(field.has_quoted_part(), "\"\" counts as a quoted part");
    assert!(field.into_bytes().is_empty(), "and gives no byte");
}

#[test]
fn quote_removal_keeps_the_bytes() {
    let mut field = Field::default();
    field.push(b"x", Origin::Quoted);
    field.push(b"y", Origin::Literal);
    assert_eq!(field.into_bytes(), b"xy", "bytes after quote removal");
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
