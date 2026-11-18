use crate::common::{check, check_spans, show, tokens};

const TREES: &[(&str, &str)] = &[
    (r"echo a\ b\;c", r"[echo (w a \  b \; c)]"),
    ("echo a\\", r#"[echo (w a "\\")]"#),
    ("echo a\\\nb", "[echo ab]"),
    ("echo 'a\\ \"$x\n`b'", r#"[echo (sq "a\\ \"$x\n`b")]"#),
    (r#"echo "\$ \` \" \\ \a \'""#, r#"[echo (dq \$ " " \` " " \" " " \\ " \\a \\'")]"#),
    ("echo \"a\nb\\\nc\"", r#"[echo (dq "a\nbc")]"#),
    (r"echo $'a\'b\\' c", r#"[echo (dsq "a\\'b\\\\") c]"#),
    ("echo $'\\n\\x41\n'", r#"[echo (dsq "\\n\\x41\n")]"#),
    ("echo \"$'a'\"", r#"[echo (dq "$'a'")]"#),
    ("echo a$", r#"[echo "a$"]"#),
    ("echo $ b", r#"[echo "$" b]"#),
    ("echo $\"x\"", r#"[echo (w "$" (dq x))]"#),
    ("echo $=", r#"[echo "$="]"#),
    ("echo $.", r#"[echo "$."]"#),
    ("echo $\\x", r#"[echo (w "$" \x)]"#),
    ("echo a'b'\"c\"\\d", r#"[echo (w a (sq "b") (dq c) \d)]"#),
];

#[test]
fn trees() {
    check(show, TREES);
}

const ERRORS: &[(&str, &str)] = &[
    ("echo 'a\nb", "! 1:6 Incomplete unterminated single quote"),
    ("echo \"a $(b)", "! 1:6 Incomplete unterminated double quote"),
    ("echo $'a\\'", "! 1:6 Incomplete unterminated `$'`"),
];

#[test]
fn errors() {
    check(show, ERRORS);
}

const TOKENS_OF_QUOTES: &[(&str, &str)] = &[
    (r"echo a\ b\;c", r#"Word:echo _ Word:a Escape:"\\ " Word:b Escape:"\\;" Word:c"#),
    ("echo a\\", r#"Word:echo _ Word:a Escape:"\\""#),
    ("echo 'a\\ \"$x\n`b'", r#"Word:echo _ SingleQuoted:"'a\\ \"$x\n`b'""#),
    ("echo \"a$b\"", r#"Word:echo _ DoubleQuote:"\"" QuotedText:a Parameter:$b DoubleQuote:"\"""#),
    (r"echo $'a\'b\\' c", r#"Word:echo _ DollarSingleQuoted:"$'a\\'b\\\\'" _ Word:c"#),
];

#[test]
fn tokens_of_quotes() {
    check(tokens, TOKENS_OF_QUOTES);
}

const SPANS: &[(&str, &str, &[&str])] = &[
    (r"echo a\ b\;c", "esc", &[r"\ ", r"\;"]),
    ("echo a\\", "lit", &["echo", "a", r"\"]),
    ("echo 'a\\ \"$x\n`b'", "sq", &["'a\\ \"$x\n`b'"]),
    ("echo \"a\nb\\\nc\"", "dq", &["\"a\nb\\\nc\""]),
    (r"echo $'a\'b\\' c", "dsq", &[r"$'a\'b\\'"]),
];

#[test]
fn spans() {
    check_spans(SPANS);
}
