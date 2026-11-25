use crate::common::{check, check_spans, show};

const TREES: &[(&str, &str)] = &[
    ("f() { :; } >out 2>&1", "(fn f (brace [:] (> out) (2>& 1)))"),
    ("function f { :; } >x; f", "(; (function f (brace [:] (> x))) [f])"),
    ("function a-b () ( : )", "(function a-b (sub [:]))"),
    ("function f (a)", "(function f (sub [a]))"),
    ("function f(\\\n )\n\nif a; then b; fi", "(function f (if [a] [b]))"),
    ("echo function; 'function' f", "(; [echo function] [(sq \"function\") f])"),
    ("a-b() { :; }; f?() { :; }", "(; (fn a-b (brace [:])) (fn f? (brace [:])))"),
    ("+() { :; }; function f@()\n(a)", "(; (fn + (brace [:])) (function f@ (sub [a])))"),
    ("f@( \t\\\n) (a); *( ) (b)", "(; (fn f@ (sub [a])) (fn * (sub [b])))"),
    ("f@( a); +(b )", r#"(; ["f@( a)"] ["+(b )"])"#),
    ("a=1 +()", r#"[(= a 1) "+()"]"#),
    ("f() { :; }; f\ng() ( : )\n", "(; (fn f (brace [:])) [f]) (fn g (sub [:]))"),
];

#[test]
fn trees() {
    check(show, TREES);
}

const ERRORS: &[(&str, &str)] = &[
    ("function", "! 1:9 Incomplete expected function name, found end of input"),
    ("function $x { :; }", "! 1:10 Unexpected invalid function name"),
    ("function 'f' { :; }", "! 1:10 Unexpected invalid function name"),
    ("function f", "! 1:11 Incomplete expected a compound command, found end of input"),
    ("function f a", "! 1:12 Unexpected expected a compound command, found `a`"),
    ("f() ;", "! 1:5 Unexpected expected a compound command, found `;`"),
    ("f( x) { :; }", "! 1:4 Unexpected expected `)`, found `x`"),
    ("f()", "! 1:4 Incomplete expected a compound command, found end of input"),
    ("f(", "! 1:3 Incomplete expected `)`, found end of input"),
    ("f() { :;", "! 1:9 Incomplete expected `}`, found end of input"),
    ("f() (", "! 1:6 Incomplete expected a command, found end of input"),
    (">x f() { :; }", "! 1:5 Unexpected expected a newline or `;`, found `(`"),
    ("'f'() { :; }", "! 1:1 Unexpected invalid function name"),
    ("if() { :; }", "! 1:4 Unexpected expected a command, found `)`"),
];

#[test]
fn errors() {
    check(show, ERRORS);
}

const SPANS: &[(&str, &str, &[&str])] = &[
    ("f() { :; } >out 2>&1", "fn", &["f() { :; } >out 2>&1"]),
    ("function f { :; }", "fn", &["function f { :; }"]),
];

#[test]
fn spans() {
    check_spans(SPANS);
}
