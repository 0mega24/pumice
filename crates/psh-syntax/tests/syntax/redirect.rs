use crate::common::{check, check_spans, show, tokens};

const TREES: &[(&str, &str)] = &[
    ("cmd >> target", "[cmd (>> target)]"),
    ("cmd >| target", "[cmd (>| target)]"),
    ("cmd <> target", "[cmd (<> target)]"),
    ("cmd <& target", "[cmd (<& target)]"),
    ("cmd 0<x", "[cmd (0< x)]"),
];

#[test]
fn trees() {
    check(show, TREES);
}

const ERRORS: &[(&str, &str)] = &[
    ("cmd 99999999999>x", "! 1:5 Unexpected file descriptor number too large"),
    ("cat >>", "! 1:7 Incomplete expected a file name, found end of input"),
    ("cat >|", "! 1:7 Incomplete expected a file name, found end of input"),
    ("cat <>", "! 1:7 Incomplete expected a file name, found end of input"),
    ("cat <<", "! 1:7 Incomplete expected a here-document delimiter, found end of input"),
    ("cat >\n", "! 1:6 Unexpected expected a file name, found newline"),
    ("cat < )", "! 1:7 Unexpected expected a file name, found `)`"),
    ("cat <<\n", "! 1:7 Unexpected expected a here-document delimiter, found newline"),
    ("cat << ;", "! 1:8 Unexpected expected a here-document delimiter, found `;`"),
    ("( a ) b", "! 1:7 Unexpected expected a newline or `;`, found `b`"),
];

#[test]
fn errors() {
    check(show, ERRORS);
}

const TOKENS_OF_IO_NUMBERS: &[(&str, &str)] = &[
];

#[test]
fn tokens_of_io_numbers() {
    check(tokens, TOKENS_OF_IO_NUMBERS);
}

const SPANS: &[(&str, &str, &[&str])] = &[
    ("cmd <& target", "redir", &["<& target"]),
];

#[test]
fn spans() {
    check_spans(SPANS);
}
