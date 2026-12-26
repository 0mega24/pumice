use std::borrow::Cow;

use super::{byte, decode, encode, shown};

#[test]
fn table() {
    // (input, encoded text, borrowed by both)
    let rows: [(&[u8], &str, bool); 6] = [
        (b"", "", true),
        (b"echo hi\n", "echo hi\n", true),
        ("abc\u{e9}".as_bytes(), "abc\u{e9}", true),
        (b"abc\xe9", "abc\u{10ffe9}", false),
        ("\u{10ff80}".as_bytes(), "\u{10fff4}\u{10ff8f}\u{10ffbe}\u{10ff80}", false),
        (b"a\xff\xfe\xc3\xa9\x80\xf4", "a\u{10ffff}\u{10fffe}\u{e9}\u{10ff80}\u{10fff4}", false),
    ];
    for (src, text, borrowed) in rows {
        let encoded = encode(src);
        assert_eq!(encoded, text, "{src:?}");
        assert_eq!(matches!(encoded, Cow::Borrowed(_)), borrowed, "{src:?}");
        let decoded = decode(&encoded);
        assert_eq!(decoded, src, "{src:?}");
        assert_eq!(matches!(decoded, Cow::Borrowed(_)), borrowed, "{src:?}");
    }
}

#[test]
fn bytes() {
    let rows =
        [('a', None), ('\u{10ff7f}', None), ('\u{10ff80}', Some(0x80)), ('\u{10ffff}', Some(0xff))];
    for (c, b) in rows {
        assert_eq!(byte(c), b, "{c:?}");
    }
}

#[test]
fn shown_has_no_control() {
    // (input, controls that stay, shown)
    let rows: [(&[u8], &str, &[u8]); 5] = [
        (b"a b\x1b\n\t", "", b"a b\\u{1b}\\n\\t"),
        (b"a\n\t\r\x7f", "\n\t", b"a\n\t\\r\\u{7f}"),
        (
            "\u{80}\u{9f}\u{a0}\u{65e5}e\u{301}".as_bytes(),
            "",
            "\\u{80}\\u{9f}\u{a0}\u{65e5}e\u{301}".as_bytes(),
        ),
        (b"\x80\x9f\xa0\xe9", "", b"\\x80\\x9f\xa0\xe9"),
        (b"\xe2\x9b", "", b"\xe2\\x9b"),
    ];
    for (text, keep, want) in rows {
        assert_eq!(shown(text, keep), want, "{text:?}");
    }
}
