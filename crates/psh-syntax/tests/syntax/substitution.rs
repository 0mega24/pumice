use crate::common::{check, check_spans, show, show_arithmetic, tokens};

const TREES: &[(&str, &str)] = &[
    (r"echo `a \$b \\ \a \'`", r#"[echo (bq "a $b \\ \\a \\'" [a $b (w \  \a) \'])]"#),
    ("echo \"`echo \\\"a b\\\"`\"", r#"[echo (dq (bq "echo \"a b\"" [echo (dq "a b")]))]"#),
    ("echo `echo \\\"a\\\"`", r#"[echo (bq "echo \\\"a\\\"" [echo (w \" a \")])]"#),
    ("echo $((1 + (2 * 3)))", r#"[echo (ar "1 + (2 * 3)")]"#),
    ("echo $((a); (b))", "[echo (cs (; (sub [a]) (sub [b])))]"),
    ("echo $(( (b)) )", "[echo (cs (sub (sub [b])))]"),
];

#[test]
fn trees() {
    check(show, TREES);
}

const ERRORS: &[(&str, &str)] = &[
    ("echo $(a", "! 1:9 Incomplete expected `)`, found end of input"),
    ("echo $(case x in x) a;;", "! 1:24 Incomplete expected a pattern, found end of input"),
    ("echo $(a ;; b)", "! 1:10 Unexpected expected a newline or `;`, found `;;`"),
    ("echo `a", "! 1:6 Incomplete unterminated backquote"),
    ("echo `a 'b`", "! 1:9 Unexpected unterminated single quote"),
    ("echo `a $(b`", "! 1:12 Unexpected expected `)`, found end of input"),
    ("echo `a \"b`", "! 1:9 Unexpected unterminated double quote"),
    ("echo `if a; then b`", "! 1:19 Unexpected expected `fi`, found end of input"),
    ("echo `a &&`", "! 1:11 Unexpected expected a command, found end of input"),
    ("echo $((", "! 1:6 Incomplete unterminated arithmetic expansion"),
];

#[test]
fn errors() {
    check(show, ERRORS);
}

const TOKENS_OF_SUBSTITUTIONS: &[(&str, &str)] = &[
];

#[test]
fn tokens_of_substitutions() {
    check(tokens, TOKENS_OF_SUBSTITUTIONS);
}

const SPANS: &[(&str, &str, &[&str])] = &[
    ("echo $((1 + (2 * 3)))", "ar", &["$((1 + (2 * 3)))"]),
    ("echo $( a; b)", "program", &["echo $( a; b)", "a; b"]),
];

#[test]
fn spans() {
    check_spans(SPANS);
}

const ARITHMETIC: &[(&str, &str)] = &[
    ("${x", "! 1:4 Unexpected expected `}` or a parameter operator, found end of input"),
];

#[test]
fn arithmetic_text() {
    check(show_arithmetic, ARITHMETIC);
}
