use serde_json::{Value, json};

use super::{age, field};

#[test]
fn number_rule() {
    for (text, want) in [
        ("0", json!(0)),
        ("-7", json!(-7)),
        ("-0", json!(0)),
        ("007.5", json!(7.5)),
        ("9223372036854775807", json!(i64::MAX)),
        ("2.5", json!(2.5)),
        (".5", json!(0.5)),
        ("1e3", json!(1000.0)),
        ("-1.5E-2", json!(-0.015)),
    ] {
        assert_eq!(field(text), want, "{text:?}");
    }
    for text in [
        "",
        "-",
        ".",
        "e3",
        "+1",
        "+1.5",
        "0x10",
        "1_000",
        " 1",
        "1 ",
        "NaN",
        "inf",
        "-infinity",
        "1e999",
        "1-2",
        "1.2.3",
        "007",
        "-01",
        "00",
        "9223372036854775808",
    ] {
        assert_eq!(field(text), Value::String(text.to_owned()), "{text:?}");
    }
}

#[test]
fn age_rule() {
    const NOW: i64 = 1_796_311_340;
    for (secs, want) in [
        (NOW, "now"),
        (NOW - 59, "now"),
        (NOW - 120, "2 min ago"),
        (NOW - 7200, "2 h ago"),
        (NOW - 3 * 86_400, "3 days ago"),
        (NOW - 30 * 86_400, "2026-11-03"),
        (NOW + 1, "2026-12-03"),
        (0, "1970-01-01"),
        (951_782_400, "2000-02-29"),
        (-86_400, "1969-12-31"),
    ] {
        assert_eq!(age(secs, NOW), want, "{secs}");
    }
}
