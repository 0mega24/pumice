use serde_json::{Value, json};

use super::field;

#[test]
fn number_rule() {
    for (text, want) in [
        ("0", json!(0)),
        ("-7", json!(-7)),
        ("007", json!(7)),
        ("9223372036854775807", json!(i64::MAX)),
        ("9223372036854775808", json!(9_223_372_036_854_775_808.0)),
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
    ] {
        assert_eq!(field(text), Value::String(text.to_owned()), "{text:?}");
    }
}
