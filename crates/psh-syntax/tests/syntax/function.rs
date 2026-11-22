use crate::common::{check, check_spans, show};

const TREES: &[(&str, &str)] = &[
    ("f() { :; } >out 2>&1", "(fn f (brace [:] (> out) (2>& 1)))"),
    ("f() { :; }; f\ng() ( : )\n", "(; (fn f (brace [:])) [f]) (fn g (sub [:]))"),
];

#[test]
fn trees() {
    check(show, TREES);
}

const ERRORS: &[(&str, &str)] = &[
    ("a-b() { :; }", "! 1:1 Unexpected invalid function name"),
    ("f() (", "! 1:6 Incomplete expected a command, found end of input"),
];

#[test]
fn errors() {
    check(show, ERRORS);
}

const SPANS: &[(&str, &str, &[&str])] = &[
    ("f() { :; } >out 2>&1", "fn", &["f() { :; } >out 2>&1"]),
];

#[test]
fn spans() {
    check_spans(SPANS);
}
