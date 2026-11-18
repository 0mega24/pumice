use crate::common::{check, check_spans, show};

const TREES: &[(&str, &str)] = &[
    ("f() { :; }", "(fn f (brace [:]))"),
    ("f () { :; }", "(fn f (brace [:]))"),
    ("f ( ) { :; }", "(fn f (brace [:]))"),
    ("f()\n{ :; }", "(fn f (brace [:]))"),
    ("f()\n\n\n{ :; }", "(fn f (brace [:]))"),
    ("f(){ :; }", "(fn f (brace [:]))"),
    ("f()#c\n{ :; }", "(fn f (brace [:]))"),
    ("f() ( :; )", "(fn f (sub [:]))"),
    ("f() if a; then b; fi", "(fn f (if [a] [b]))"),
    ("f() while a; do b; done", "(fn f (while [a] [b]))"),
    ("f() until a; do b; done", "(fn f (until [a] [b]))"),
    ("f() for x in a; do b; done", "(fn f (for x (in a) [b]))"),
    ("f() case x in a) b;; esac", "(fn f (case x ((a) [b] ;;)))"),
    ("f() { :; } >out 2>&1", "(fn f (brace [:] (> out) (2>& 1)))"),
    ("_f1_() { :; }", "(fn _f1_ (brace [:]))"),
    ("f() { g() { :; }; }", "(fn f (brace (fn g (brace [:]))))"),
    ("f() { :; }; f\ng() ( : )\n", "(; (fn f (brace [:])) [f]) (fn g (sub [:]))"),
];

#[test]
fn trees() {
    check(show, TREES);
}

const ERRORS: &[(&str, &str)] = &[
    ("1f() { :; }", "! 1:1 Unexpected invalid function name"),
    ("'f'() { :; }", "! 1:1 Unexpected invalid function name"),
    ("a-b() { :; }", "! 1:1 Unexpected invalid function name"),
    ("\"f\"() { :; }", "! 1:1 Unexpected invalid function name"),
    ("$f() { :; }", "! 1:1 Unexpected invalid function name"),
    ("f\\g() { :; }", "! 1:1 Unexpected invalid function name"),
    ("f() echo", "! 1:5 Unexpected expected a compound command, found `echo`"),
    ("f() a=1", "! 1:5 Unexpected expected a compound command, found `a=1`"),
    ("f() >x", "! 1:5 Unexpected expected a compound command, found `>`"),
    ("f() 2>x", "! 1:5 Unexpected expected a compound command, found `2`"),
    ("f() !", "! 1:5 Unexpected expected a compound command, found `!`"),
    ("f() ;", "! 1:5 Unexpected expected a compound command, found `;`"),
    ("f() }", "! 1:5 Unexpected expected a compound command, found `}`"),
    ("f( x) { :; }", "! 1:4 Unexpected expected `)`, found `x`"),
    ("f(( ) { :; }", "! 1:3 Unexpected expected `)`, found `(`"),
    ("f()", "! 1:4 Incomplete expected a compound command, found end of input"),
    ("f(", "! 1:3 Incomplete expected `)`, found end of input"),
    ("f()\n", "! 2:1 Incomplete expected a compound command, found end of input"),
    ("f() {", "! 1:6 Incomplete expected a command, found end of input"),
    ("f() { :;", "! 1:9 Incomplete expected `}`, found end of input"),
    ("f() (", "! 1:6 Incomplete expected a command, found end of input"),
    ("f() if a; then", "! 1:15 Incomplete expected a command, found end of input"),
    ("echo f() { :; }", "! 1:7 Unexpected expected a newline or `;`, found `(`"),
    ("a=1 f() { :; }", "! 1:6 Unexpected expected a newline or `;`, found `(`"),
    (">x f() { :; }", "! 1:5 Unexpected expected a newline or `;`, found `(`"),
    ("if() { :; }", "! 1:4 Unexpected expected a command, found `)`"),
];

#[test]
fn errors() {
    check(show, ERRORS);
}

const SPANS: &[(&str, &str, &[&str])] = &[
    ("f() { :; }", "name", &["f"]),
    ("f() { :; }", "fn", &["f() { :; }"]),
    ("f() { :; } >out 2>&1", "fn", &["f() { :; } >out 2>&1"]),
];

#[test]
fn spans() {
    check_spans(SPANS);
}
