use super::*;

fn text(s: &str) -> Piece {
    Piece::Text(s.as_bytes().to_vec())
}

fn conv(flags: &str, width: Option<Count>, precision: Option<Count>, letter: u8) -> Piece {
    let flags = flags.as_bytes().to_vec();
    Piece::Conversion(Spec { flags, width, precision, conversion: letter })
}

#[test]
fn format_parts() {
    let cases = [
        ("", vec![]),
        ("a%%b", vec![text("a%b")]),
        ("a\\tb\\101\\q", vec![text("a\tbA\\q")]),
        ("%d", vec![conv("", None, None, b'd')]),
        (
            "x%-05.3sy",
            vec![
                text("x"),
                conv("-0", Some(Count::Fixed(5)), Some(Count::Fixed(3)), b's'),
                text("y"),
            ],
        ),
        ("%*.*x", vec![conv("", Some(Count::Star), Some(Count::Star), b'x')]),
        ("%.b", vec![conv("", None, Some(Count::Fixed(0)), b'b')]),
        ("a%z\\n", vec![text("a"), Piece::Bad("%z: invalid directive".to_owned())]),
        ("%5%", vec![Piece::Bad("%5%: invalid directive".to_owned())]),
        ("%-", vec![Piece::Bad("missing format character".to_owned())]),
    ];
    for (format, want) in cases {
        assert_eq!(parse(format.as_bytes()), want, "format {format:?}");
    }
}

type Escape = Option<(u8, usize)>;

#[test]
fn escapes() {
    let cases: [(&[u8], bool, Escape); 9] = [
        (b"n", false, Some((b'\n', 1))),
        (b"\\", false, Some((b'\\', 1))),
        (b"101", false, Some((b'A', 3))),
        (b"1013", false, Some((b'A', 3))),
        (b"0101", true, Some((b'A', 4))),
        (b"0", true, Some((0, 1))),
        (b"018", true, Some((1, 2))),
        (b"q", true, None),
        (b"", true, None),
    ];
    for (input, zero, want) in cases {
        assert_eq!(escape(input, zero), want, "escape {input:?}");
    }
}

#[test]
fn numbers() {
    let cases: [(&str, i64, bool); 12] = [
        ("", 0, true),
        ("42", 42, true),
        ("-42", -42, true),
        ("+7", 7, true),
        ("0x1f", 31, true),
        ("017", 15, true),
        ("'a", 97, true),
        ("\"b", 98, true),
        ("'", 0, true),
        ("12x", 12, false),
        ("abc", 0, false),
        ("0x", 0, false),
    ];
    for (arg, value, clean) in cases {
        let (got, note) = number(arg.as_bytes());
        assert_eq!((got, note.is_none()), (value, clean), "number {arg:?}");
    }
    assert_eq!(number(b"abc").1.as_deref(), Some("abc: expected numeric value"));
    assert_eq!(number(b"0x").1.as_deref(), Some("0x: not completely converted"));
    assert_eq!(number(b"12x").1.as_deref(), Some("12x: not completely converted"));
}

fn run(format: &str, args: &[&str]) -> (String, u8) {
    let args: Vec<Vec<u8>> = args.iter().map(|a| a.as_bytes().to_vec()).collect();
    let done = render(&parse(format.as_bytes()), &args);
    (String::from_utf8_lossy(&done.out).into_owned(), done.status)
}

#[test]
fn rendering() {
    let cases: [(&str, &[&str], &str, u8); 20] = [
        ("%d|%i", &["-5", "6"], "-5|6", 0),
        ("%5d|%-5d|%05d", &["1", "2", "3"], "    1|2    |00003", 0),
        ("%+d|% d", &["1", "2"], "+1| 2", 0),
        ("%.3d|%8.3d|%08.3d", &["5", "5", "5"], "005|     005|     005", 0),
        ("%.0d|", &["0"], "|", 0),
        ("%#o|%#x|%#X|%#x", &["8", "255", "255", "0"], "010|0xff|0XFF|0", 0),
        ("%x|%u", &["-1", "-1"], "ffffffffffffffff|18446744073709551615", 0),
        ("%#08x", &["255"], "0x0000ff", 0),
        ("%*d|%-*d|%*d", &["3", "1", "3", "1", "-3", "1"], "  1|1  |1  ", 0),
        ("%.*s", &["2", "abc"], "ab", 0),
        ("[%5.2s][%-4c][%c]", &["abc", "xy", ""], "[   ab][x   ][\0]", 0),
        ("%b|%5b|", &["a\\tb", "x\\c"], "a\tb|    x", 0),
        ("%b|", &["a\\0101\\101"], "aAA|", 0),
        ("%s %s\n", &["a"], "a \n", 0),
        ("%s\n", &["a", "b"], "a\nb\n", 0),
        ("%d %d", &["1"], "1 0", 0),
        ("none", &["x"], "none", 0),
        ("%d|", &["12x"], "12|", 1),
        ("a%zb", &[], "a", 2),
        ("%s|", &[], "|", 0),
    ];
    for (format, args, want, status) in cases {
        assert_eq!(run(format, args), (want.to_owned(), status), "format {format:?}");
    }
}
