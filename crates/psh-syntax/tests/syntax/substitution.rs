use crate::common::{check, check_spans, show, show_arithmetic};

const TREES: &[(&str, &str)] = &[
    (r"echo `a \$b \\ \a \'`", r#"[echo (bq "a $b \\ \\a \\'" [a $b (w \  \a) \'])]"#),
    ("echo \"`echo \\\"a b\\\"`\"", r#"[echo (dq (bq "echo \"a b\"" [echo (dq "a b")]))]"#),
    ("echo `echo \\\"a\\\"`", r#"[echo (bq "echo \\\"a\\\"" [echo (w \" a \")])]"#),
    ("echo $((1 + (2 * 3)))", r#"[echo (ar "1 + (2 * 3)")]"#),
    ("echo $((a); (b))", "[echo (cs (; (sub [a]) (sub [b])))]"),
    ("echo $(( (b)) )", "[echo (cs (sub (sub [b])))]"),
    ("cat <(a) >(b; c) x<(d)y", "[cat (ps< [a]) (ps> (; [b] [c])) (w x (ps< [d]) y)]"),
    ("<(a) b <\\\n(c)", "[(ps< [a]) b (ps< [c])]"),
    ("cat <((a))", "[cat (ps< (sub [a]))]"),
    ("a=<(b) c=(<(d))", "[(= a (ps< [b])) (= c (array (ps< [d])))]"),
    ("a < <(e) 2> >(f)", "[a (< (ps< [e])) (2> (ps> [f]))]"),
    ("cat < (a", "! 1:7 Unexpected expected a file name, found `(`"),
    ("echo \"<(a)\" ${x-<(a)}", r#"[echo (dq "<(a)") ($ x - (ps< [a]))]"#),
    ("echo \"${x-<(a)}\"", r#"[echo (dq ($ x - "<(a)"))]"#),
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
    ("cat <(a", "! 1:8 Incomplete expected `)`, found end of input"),
    ("cat > >(a ;; b)", "! 1:11 Unexpected expected a newline or `;`, found `;;`"),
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

const SPANS: &[(&str, &str, &[&str])] = &[
    ("echo $((1 + (2 * 3)))", "ar", &["$((1 + (2 * 3)))"]),
    ("echo $( a; b)", "program", &["echo $( a; b)", "a; b"]),
    ("cat x<( a)", "ps", &["<( a)"]),
];

#[test]
fn spans() {
    check_spans(SPANS);
}

const ARITHMETIC: &[(&str, &str)] =
    &[("${x", "! 1:4 Unexpected expected `}` or a parameter operator, found end of input")];

#[test]
fn arithmetic_text() {
    check(show_arithmetic, ARITHMETIC);
}
