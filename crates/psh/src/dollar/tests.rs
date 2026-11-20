use super::decode;

#[test]
fn plain_text_is_unchanged() {
    assert_eq!(decode("abc é"), "abc é".as_bytes(), "plain text");
    assert_eq!(decode(""), b"", "empty text");
}

#[test]
fn simple_escapes() {
    let cases: [(&str, &[u8]); 11] = [
        (r#"\""#, b"\""),
        (r"\'", b"'"),
        (r"\\", b"\\"),
        (r"\a", b"\x07"),
        (r"\b", b"\x08"),
        (r"\e", b"\x1b"),
        (r"\f", b"\x0c"),
        (r"\n", b"\n"),
        (r"\r", b"\r"),
        (r"\t", b"\t"),
        (r"\v", b"\x0b"),
    ];
    for (text, want) in cases {
        assert_eq!(decode(text), want, "escape {text}");
    }
}

#[test]
fn control_escape() {
    assert_eq!(decode(r"\cA"), b"\x01", "upper case");
    assert_eq!(decode(r"\ca"), b"\x01", "lower case");
    assert_eq!(decode(r"\c["), b"\x1b", "bracket");
    assert_eq!(decode(r"\c?"), b"\x7f", "question mark");
    assert_eq!(decode(r"\c\\x"), b"\x1cx", "double backslash is one operand");
    assert_eq!(decode(r"aaaa\c\\x"), b"aaaa\x1cx", "double backslash after text");
    assert_eq!(decode(r"\c\q"), b"\x1cq", "single backslash is the operand");
    assert_eq!(decode(r"\cab"), b"\x01b", "one operand only");
    assert_eq!(decode(r"\c"), b"\\c", "no operand");
}

#[test]
fn hex_escape() {
    assert_eq!(decode(r"\x41"), b"A", "two digits");
    assert_eq!(decode(r"\x4a\x4A"), b"JJ", "both cases");
    assert_eq!(decode(r"\x414"), b"A4", "at most two digits");
    assert_eq!(decode(r"\x4g"), b"\x04g", "one digit");
    assert_eq!(decode(r"\xff"), b"\xff", "high byte");
    assert_eq!(decode(r"\xg"), b"g", "no digit drops the escape");
    assert_eq!(decode(r"\x"), b"", "no digit at the end");
}

#[test]
fn octal_escape() {
    assert_eq!(decode(r"\101"), b"A", "three digits");
    assert_eq!(decode(r"\1011"), b"A1", "at most three digits");
    assert_eq!(decode(r"\0071"), b"\x071", "leading zero");
    assert_eq!(decode(r"\18"), b"\x018", "stops at a non-octal digit");
    assert_eq!(decode(r"\7"), b"\x07", "one digit");
    assert_eq!(decode(r"\400"), b"\0", "value wraps");
    assert_eq!(decode(r"\777"), b"\xff", "value wraps to 255");
}

#[test]
fn nul_stays_in_the_result() {
    assert_eq!(decode(r"a\0b"), b"a\0b", "octal NUL");
    assert_eq!(decode(r"a\x00b"), b"a\0b", "hex NUL");
}

#[test]
fn unknown_escape_keeps_the_backslash() {
    assert_eq!(decode(r"\q"), b"\\q", "letter");
    assert_eq!(decode(r"\8"), b"\\8", "digit 8");
    assert_eq!(decode(r"\E"), b"\\E", "upper case E");
    assert_eq!(decode("\\\n"), b"\\\n", "newline");
    assert_eq!(decode("a\\"), b"a\\", "trailing backslash");
}

#[test]
fn unicode_escapes() {
    let cases: [(&str, &[u8]); 7] = [
        (r"é", "é".as_bytes()),
        (r"\u41", b"A"),
        (r"\u0e9x", "éx".as_bytes()),
        (r"ée", "ée".as_bytes()),
        (r"\U0001F600", "😀".as_bytes()),
        (r"\U41", b"A"),
        (r"\uZ", b"\\uZ"),
    ];
    for (text, want) in cases {
        assert_eq!(decode(text), want, "escape {text}");
    }
}
