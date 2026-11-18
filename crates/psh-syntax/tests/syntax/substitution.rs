use crate::common::{check, check_spans, show, show_arithmetic, tokens};

const TREES: &[(&str, &str)] = &[
    ("echo $(a; b)", "[echo (cs (; [a] [b]))]"),
    ("echo $(a # ) not the end\n\nb\n)", "[echo (cs [a] [b])]"),
    ("echo $()", "[echo (cs)]"),
    ("echo $(case x in x) a;; (y) b;; esac)", "[echo (cs (case x ((x) [a] ;;) ((y) [b] ;;)))]"),
    ("echo $(a ')' \")\" \\) '\"')", r#"[echo (cs [a (sq ")") (dq ")") \) (sq "\"")])]"#),
    ("echo $(a $(b $(c)) \"$(d)\")", "[echo (cs [a (cs [b (cs [c])]) (dq (cs [d]))])]"),
    ("echo \"a$(b)\"", "[echo (dq a (cs [b]))]"),
    (r"echo `a \$b \\ \a \'`", r#"[echo (bq "a $b \\ \\a \\'" [a $b (w \  \a) \'])]"#),
    ("echo `a; b`", r#"[echo (bq "a; b" (; [a] [b]))]"#),
    (
        r"echo `a \`b \\\`c\\\` \``",
        r#"[echo (bq "a `b \\`c\\` `" [a (bq "b `c` " [b (bq "c" [c])])])]"#,
    ),
    ("echo \"`echo \\\"a b\\\"`\"", r#"[echo (dq (bq "echo \"a b\"" [echo (dq "a b")]))]"#),
    ("echo `echo \\\"a\\\"`", r#"[echo (bq "echo \\\"a\\\"" [echo (w \" a \")])]"#),
    ("echo $((1 + (2 * 3)))", r#"[echo (ar "1 + (2 * 3)")]"#),
    ("echo $(())", r#"[echo (ar "")]"#),
    ("echo $((1+\\\n2))", r#"[echo (ar "1+2")]"#),
    ("echo $(\\\n(1))", r#"[echo (ar "1")]"#),
    ("echo $((a) | b)", "[echo (cs (| (sub [a]) [b]))]"),
    ("echo $((a); (b))", "[echo (cs (; (sub [a]) (sub [b])))]"),
    ("echo \"$((1))\"", r#"[echo (dq (ar "1"))]"#),
    ("echo $(( (b)) )", "[echo (cs (sub (sub [b])))]"),
];

#[test]
fn trees() {
    check(show, TREES);
}

const ERRORS: &[(&str, &str)] = &[
    ("echo $(a", "! 1:9 Incomplete expected `)`, found end of input"),
    ("echo $(a;", "! 1:10 Incomplete expected `)`, found end of input"),
    ("echo $(a\n", "! 2:1 Incomplete expected `)`, found end of input"),
    ("echo $(case x in x) a;;", "! 1:24 Incomplete expected a pattern, found end of input"),
    ("echo $(a ;; b)", "! 1:10 Unexpected expected a newline or `;`, found `;;`"),
    ("echo `a '` b", "! 1:9 Unexpected unterminated single quote"),
    ("echo `a \\$b ;; c`", "! 1:13 Unexpected expected a newline or `;`, found `;;`"),
    (r"echo `a \`b\` ;;`", "! 1:15 Unexpected expected a newline or `;`, found `;;`"),
    ("echo `a", "! 1:6 Incomplete unterminated backquote"),
    ("echo `a 'b`", "! 1:9 Unexpected unterminated single quote"),
    ("echo `a $(b`", "! 1:12 Unexpected expected `)`, found end of input"),
    ("echo `a \"b`", "! 1:9 Unexpected unterminated double quote"),
    ("echo `if a; then b`", "! 1:19 Unexpected expected `fi`, found end of input"),
    ("echo `a &&`", "! 1:11 Unexpected expected a command, found end of input"),
    ("echo $((1", "! 1:6 Incomplete unterminated arithmetic expansion"),
    ("echo $((1)", "! 1:11 Incomplete expected `)`, found end of input"),
    ("echo $((1) ", "! 1:12 Incomplete expected `)`, found end of input"),
    ("echo $((", "! 1:6 Incomplete unterminated arithmetic expansion"),
];

#[test]
fn errors() {
    check(show, ERRORS);
}

const TOKENS_OF_SUBSTITUTIONS: &[(&str, &str)] = &[
    ("echo $(a)", "Word:echo _ CommandSubstitution:$( Word:a CommandSubstitution:)"),
    ("echo `a; b`", r#"Word:echo _ Backquoted:"`a; b`""#),
    ("echo $((1 + (2 * 3)))", r#"Word:echo _ Arithmetic:"$((1 + (2 * 3)))""#),
    ("echo $((1+\\\n2))", r#"Word:echo _ Arithmetic:$((1+ LineContinuation:"\\\n" Arithmetic:2))"#),
];

#[test]
fn tokens_of_substitutions() {
    check(tokens, TOKENS_OF_SUBSTITUTIONS);
}

const SPANS: &[(&str, &str, &[&str])] = &[
    ("echo $(a; b)", "cs", &["$(a; b)"]),
    (
        "echo $(a $(b $(c)) \"$(d)\")",
        "cs",
        &[r#"$(a $(b $(c)) "$(d)")"#, "$(b $(c))", "$(c)", "$(d)"],
    ),
    ("echo `a; b`", "bq", &["`a; b`"]),
    ("echo `a; b`", "item", &["echo `a; b`"]),
    ("echo $((1 + (2 * 3)))", "ar", &["$((1 + (2 * 3)))"]),
    ("echo $( a; b)", "program", &["echo $( a; b)", "a; b"]),
];

#[test]
fn spans() {
    check_spans(SPANS);
}

const ARITHMETIC: &[(&str, &str)] = &[
    ("1 + x", r#""1 + x""#),
    ("$x * ${y:-2}", r#"(w $x " * " ($ y :- 2))"#),
    ("$(a) + `b`", r#"(w (cs [a]) " + " (bq "b" [b]))"#),
    (r#""1" + '2' \$ \a"#, r#"(w "\"1\" + '2' " \$ " \\a")"#),
    ("${x", "! 1:4 Unexpected expected `}` or a parameter operator, found end of input"),
];

#[test]
fn arithmetic_text() {
    check(show_arithmetic, ARITHMETIC);
}
