use crate::common::{check, check_spans, show, tokens};

const TREES: &[(&str, &str)] = &[
    ("_=x", "[(= _ x)]"),
];

#[test]
fn trees() {
    check(show, TREES);
}

const ERRORS: &[(&str, &str)] = &[
    ("}", "! 1:1 Unexpected expected a command, found `}`"),
    ("echo )", "! 1:6 Unexpected expected a newline or `;`, found `)`"),
];

#[test]
fn errors() {
    check(show, ERRORS);
}

const TOKENS_OF_NAMES_AND_RESERVED_WORDS: &[(&str, &str)] = &[
    ("a_1=x", "AssignmentName:a_1= Word:x"),
];

#[test]
fn tokens_of_names_and_reserved_words() {
    check(tokens, TOKENS_OF_NAMES_AND_RESERVED_WORDS);
}

const SPANS: &[(&str, &str, &[&str])] = &[
];

#[test]
fn spans() {
    check_spans(SPANS);
}
