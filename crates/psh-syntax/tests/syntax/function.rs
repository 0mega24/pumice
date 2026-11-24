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
    ("f() ;", "! 1:5 Unexpected expected a compound command, found `;`"),
    ("f( x) { :; }", "! 1:4 Unexpected expected `)`, found `x`"),
    ("f()", "! 1:4 Incomplete expected a compound command, found end of input"),
    ("f(", "! 1:3 Incomplete expected `)`, found end of input"),
    ("f() { :;", "! 1:9 Incomplete expected `}`, found end of input"),
    ("f() (", "! 1:6 Incomplete expected a command, found end of input"),
    (">x f() { :; }", "! 1:5 Unexpected expected a newline or `;`, found `(`"),
    ("f?() { :; }", "! 1:1 Unexpected invalid function name"),
    ("if() { :; }", "! 1:4 Unexpected expected a command, found `)`"),
];

#[test]
fn errors() {
    check(show, ERRORS);
}

const SPANS: &[(&str, &str, &[&str])] =
    &[("f() { :; } >out 2>&1", "fn", &["f() { :; } >out 2>&1"])];

#[test]
fn spans() {
    check_spans(SPANS);
}
