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
