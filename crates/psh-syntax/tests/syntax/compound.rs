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
    ("( )", "! 1:3 Unexpected expected a command, found `)`"),
    ("(a", "! 1:3 Incomplete expected `)`, found end of input"),
    ("(", "! 1:2 Incomplete expected a command, found end of input"),
    ("(a;;)", "! 1:3 Unexpected expected `)`, found `;;`"),
    ("{ a;", "! 1:5 Incomplete expected `}`, found end of input"),
    ("{ a; ) }", "! 1:6 Unexpected expected `}`, found `)`"),
    ("if a; fi", "! 1:7 Unexpected expected `then`, found `fi`"),
    ("if a", "! 1:5 Incomplete expected `then`, found end of input"),
    ("if a; then b", "! 1:13 Incomplete expected `fi`, found end of input"),
    ("until a; done", "! 1:10 Unexpected expected `do`, found `done`"),
    ("while a; do b; fi", "! 1:16 Unexpected expected `done`, found `fi`"),
    ("for a=b in a; do :; done", "! 1:5 Unexpected invalid loop variable name"),
    ("for ; do :; done", "! 1:5 Unexpected expected loop variable name, found `;`"),
    ("for x in a & do", "! 1:12 Unexpected expected `;` or a newline, found `&`"),
    ("for", "! 1:4 Incomplete expected loop variable name, found end of input"),
    ("for x", "! 1:6 Incomplete expected `do`, found end of input"),
    ("for x in", "! 1:9 Incomplete expected `;` or a newline, found end of input"),
    ("for x do :;", "! 1:12 Incomplete expected `done`, found end of input"),
    ("case x in ) ;; esac", "! 1:11 Unexpected expected a pattern, found `)`"),
    ("case in esac", "! 1:9 Unexpected expected `in`, found `esac`"),
    ("case", "! 1:5 Incomplete expected a word, found end of input"),
    ("case x", "! 1:7 Incomplete expected `in`, found end of input"),
    ("case x in", "! 1:10 Incomplete expected a pattern, found end of input"),
    ("case x in a)", "! 1:13 Incomplete expected `esac`, found end of input"),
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
