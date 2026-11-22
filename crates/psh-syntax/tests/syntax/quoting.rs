use crate::common::{check, check_spans, show, tokens};

const TREES: &[(&str, &str)] = &[
    (r#"echo "\$ \` \" \\ \a \'""#, r#"[echo (dq \$ " " \` " " \" " " \\ " \\a \\'")]"#),
    (r"echo $'a\'b\\' c", r#"[echo (dsq "a\\'b\\\\") c]"#),
    ("echo \"$'a'\"", r#"[echo (dq "$'a'")]"#),
];

#[test]
fn trees() {
    check(show, TREES);
}

const ERRORS: &[(&str, &str)] = &[
];

#[test]
fn errors() {
    check(show, ERRORS);
}

const TOKENS_OF_QUOTES: &[(&str, &str)] = &[
];

#[test]
fn tokens_of_quotes() {
    check(tokens, TOKENS_OF_QUOTES);
}

const SPANS: &[(&str, &str, &[&str])] = &[
    ("echo \"a\nb\\\nc\"", "dq", &["\"a\nb\\\nc\""]),
];

#[test]
fn spans() {
    check_spans(SPANS);
}
