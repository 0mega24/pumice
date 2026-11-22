use crate::common::{check, check_spans, show, tokens};

const TREES: &[(&str, &str)] = &[
    ("until a\ndo\n b\n c\ndone", "(until [a] (; [b] [c]))"),
    ("for x\nin a b\ndo :; done", "(for x (in a b) [:])"),
    (
        "if a; then for x in 1 2; do while b; do case $x in 1) ( c; { d; } );; esac; done; done; fi",
        "(if [a] (for x (in 1 2) (while [b] (case $x ((1) (sub (; [c] (brace [d]))) ;;)))))",
    ),
    (
        "{ a; } | (b) && if c; then d; fi || ! while e; do f; done &",
        "(& (|| (&& (| (brace [a]) (sub [b])) (if [c] [d])) (! (while [e] [f]))))",
    ),
];

#[test]
fn trees() {
    check(show, TREES);
}

const ERRORS: &[(&str, &str)] = &[
    ("for a=b in a; do :; done", "! 1:5 Unexpected invalid loop variable name"),
    ("for x in a & do", "! 1:12 Unexpected expected `;` or a newline, found `&`"),
];

#[test]
fn errors() {
    check(show, ERRORS);
}

const TOKENS_OF_RESERVED_WORDS: &[(&str, &str)] = &[
];

#[test]
fn tokens_of_reserved_words() {
    check(tokens, TOKENS_OF_RESERVED_WORDS);
}

const SPANS: &[(&str, &str, &[&str])] = &[
];

#[test]
fn spans() {
    check_spans(SPANS);
}
