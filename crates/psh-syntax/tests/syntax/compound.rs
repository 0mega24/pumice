use crate::common::{check, check_spans, show, tokens};

const TREES: &[(&str, &str)] = &[
    ("(a; b\nc)", "(sub (; [a] [b] [c]))"),
    ("((a); (b))", "(sub (; (sub [a]) (sub [b])))"),
    ("{ a; b\n}", "(brace (; [a] [b]))"),
    ("{ a & }", "(brace (& [a]))"),
    ("if a; then b; fi", "(if [a] [b])"),
    (
        "if a; then b; elif c; then d; elif e; then f; else g; h; fi",
        "(if [a] [b] (elif [c] [d]) (elif [e] [f]) (else (; [g] [h])))",
    ),
    ("if a\n\nthen\n b\nelse\n c\nfi", "(if [a] [b] (else [c]))"),
    ("if a; b && c\n d; then :; fi", "(if (; [a] (&& [b] [c]) [d]) [:])"),
    ("while a; b; do c; done", "(while (; [a] [b]) [c])"),
    ("until a\ndo\n b\n c\ndone", "(until [a] (; [b] [c]))"),
    ("for x in a 'b c' $d; do :; done", r#"(for x (in a (sq "b c") $d) [:])"#),
    ("for x in; do :; done", "(for x (in) [:])"),
    ("for x do :; done", "(for x [:])"),
    ("for x; do :; done", "(for x [:])"),
    ("for x\ndo :; done", "(for x [:])"),
    ("for x\n\n do :; done", "(for x [:])"),
    ("for x\nin a b\ndo :; done", "(for x (in a b) [:])"),
    ("for x in a b;\n\ndo :; done", "(for x (in a b) [:])"),
    ("for x in if then fi in do2 { } !; do :; done", "(for x (in if then fi in do2 { } !) [:])"),
    ("for in in a; do :; done", "(for in (in a) [:])"),
    ("case x in esac", "(case x)"),
    ("case x\n\nin\n\nesac", "(case x)"),
    ("case x in a|b) c; d;; (e) f;& esac", "(case x ((a b) (; [c] [d]) ;;) ((e) [f] ;&))"),
    ("case \"$x y\" in esac", r#"(case (dq $x " y"))"#),
    ("case if in a) ;; esac", "(case if ((a) ;;))"),
    ("case x in a) b\nesac", "(case x ((a) [b]))"),
    ("case x in a) b; esac", "(case x ((a) [b]))"),
    ("case x in a) esac", "(case x ((a)))"),
    ("case x in a) ;; b) esac", "(case x ((a) ;;) ((b)))"),
    ("case x in a) ;; (b) ;& c) esac", "(case x ((a) ;;) ((b) ;&) ((c)))"),
    ("case x in a) ;; esac", "(case x ((a) ;;))"),
    ("case x in\n a)\n b\n ;;\n\n c)\n d\n ;;\nesac", "(case x ((a) [b] ;;) ((c) [d] ;;))"),
    ("case x in (esac) ;; a|esac) ;; esac", "(case x ((esac) ;;) ((a esac) ;;))"),
    ("case x in if|then|{|!) ;; done) esac", "(case x ((if then { !) ;;) ((done)))"),
    (
        "case x in a) b && c; d & ;; e) f\nesac",
        "(case x ((a) (; (&& [b] [c]) (& [d])) ;;) ((e) [f]))",
    ),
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
    ("(a;", "! 1:4 Incomplete expected `)`, found end of input"),
    ("(", "! 1:2 Incomplete expected a command, found end of input"),
    ("(a;;)", "! 1:3 Unexpected expected `)`, found `;;`"),
    ("{ a }", "! 1:6 Incomplete expected `}`, found end of input"),
    ("{ a; b }", "! 1:9 Incomplete expected `}`, found end of input"),
    ("{a; }", "! 1:5 Unexpected expected a command, found `}`"),
    ("{ }", "! 1:3 Unexpected expected a command, found `}`"),
    ("{ a;", "! 1:5 Incomplete expected `}`, found end of input"),
    ("{", "! 1:2 Incomplete expected a command, found end of input"),
    ("{ a; ) }", "! 1:6 Unexpected expected `}`, found `)`"),
    ("if a; fi", "! 1:7 Unexpected expected `then`, found `fi`"),
    ("if a; then fi", "! 1:12 Unexpected expected a command, found `fi`"),
    ("if; then b; fi", "! 1:3 Unexpected expected a command, found `;`"),
    ("if a; then b; else fi", "! 1:20 Unexpected expected a command, found `fi`"),
    ("if a; then b; elif c; fi", "! 1:23 Unexpected expected `then`, found `fi`"),
    ("if a then b; fi", "! 1:14 Unexpected expected `then`, found `fi`"),
    ("if", "! 1:3 Incomplete expected a command, found end of input"),
    ("if a", "! 1:5 Incomplete expected `then`, found end of input"),
    ("if a;", "! 1:6 Incomplete expected `then`, found end of input"),
    ("if a; then", "! 1:11 Incomplete expected a command, found end of input"),
    ("if a; then b", "! 1:13 Incomplete expected `fi`, found end of input"),
    ("if a; then b;", "! 1:14 Incomplete expected `fi`, found end of input"),
    ("if a; then b; elif", "! 1:19 Incomplete expected a command, found end of input"),
    ("if a; then b; elif c; then d;", "! 1:30 Incomplete expected `fi`, found end of input"),
    ("if a; then b; else", "! 1:19 Incomplete expected a command, found end of input"),
    ("if a; then b; else c;", "! 1:22 Incomplete expected `fi`, found end of input"),
    ("while a; do done", "! 1:13 Unexpected expected a command, found `done`"),
    ("while; do a; done", "! 1:6 Unexpected expected a command, found `;`"),
    ("until a; done", "! 1:10 Unexpected expected `do`, found `done`"),
    ("while a; do b; fi", "! 1:16 Unexpected expected `done`, found `fi`"),
    ("while", "! 1:6 Incomplete expected a command, found end of input"),
    ("while a", "! 1:8 Incomplete expected `do`, found end of input"),
    ("while a;", "! 1:9 Incomplete expected `do`, found end of input"),
    ("until a; do", "! 1:12 Incomplete expected a command, found end of input"),
    ("until a; do b", "! 1:14 Incomplete expected `done`, found end of input"),
    ("while a; do b;", "! 1:15 Incomplete expected `done`, found end of input"),
    ("for 1x in a; do :; done", "! 1:5 Unexpected invalid loop variable name"),
    ("for a=b in a; do :; done", "! 1:5 Unexpected invalid loop variable name"),
    ("for 'x' in a; do :; done", "! 1:5 Unexpected invalid loop variable name"),
    ("for x-y in a; do :; done", "! 1:5 Unexpected invalid loop variable name"),
    ("for $x in a; do :; done", "! 1:5 Unexpected invalid loop variable name"),
    ("for a b in c; do :; done", "! 1:7 Unexpected expected `do`, found `b`"),
    ("for ; do :; done", "! 1:5 Unexpected expected loop variable name, found `;`"),
    ("for x in a b do :; done", "! 1:20 Unexpected expected `do`, found `done`"),
    ("for x in a; done", "! 1:13 Unexpected expected `do`, found `done`"),
    ("for x in a; do done", "! 1:16 Unexpected expected a command, found `done`"),
    ("for x in a; then", "! 1:13 Unexpected expected `do`, found `then`"),
    ("for x in a & do", "! 1:12 Unexpected expected `;` or a newline, found `&`"),
    ("for", "! 1:4 Incomplete expected loop variable name, found end of input"),
    ("for x", "! 1:6 Incomplete expected `do`, found end of input"),
    ("for x in", "! 1:9 Incomplete expected `;` or a newline, found end of input"),
    ("for x in a b", "! 1:13 Incomplete expected `;` or a newline, found end of input"),
    ("for x in a;", "! 1:12 Incomplete expected `do`, found end of input"),
    ("for x; do", "! 1:10 Incomplete expected a command, found end of input"),
    ("for x do :;", "! 1:12 Incomplete expected `done`, found end of input"),
    ("for x\n", "! 2:1 Incomplete expected `do`, found end of input"),
    ("case x in a b) ;; esac", "! 1:13 Unexpected expected `)`, found `b`"),
    ("case x in a ;; esac", "! 1:13 Unexpected expected `)`, found `;;`"),
    ("case x in ) ;; esac", "! 1:11 Unexpected expected a pattern, found `)`"),
    ("case x in a|) ;; esac", "! 1:13 Unexpected expected a pattern, found `)`"),
    ("case x a) ;; esac", "! 1:8 Unexpected expected `in`, found `a`"),
    ("case in esac", "! 1:9 Unexpected expected `in`, found `esac`"),
    ("case x in a) b;; c esac", "! 1:20 Unexpected expected `)`, found `esac`"),
    ("case x in a) b done", "! 1:20 Incomplete expected `esac`, found end of input"),
    ("case x in a) b;; fi esac", "! 1:21 Unexpected expected `)`, found `esac`"),
    ("case", "! 1:5 Incomplete expected a word, found end of input"),
    ("case x", "! 1:7 Incomplete expected `in`, found end of input"),
    ("case x in", "! 1:10 Incomplete expected a pattern, found end of input"),
    ("case x in a", "! 1:12 Incomplete expected `)`, found end of input"),
    ("case x in a|", "! 1:13 Incomplete expected a pattern, found end of input"),
    ("case x in a)", "! 1:13 Incomplete expected `esac`, found end of input"),
    ("case x in (", "! 1:12 Incomplete expected a pattern, found end of input"),
    ("case x in a) b", "! 1:15 Incomplete expected `esac`, found end of input"),
    ("case x in a) b;;", "! 1:17 Incomplete expected a pattern, found end of input"),
    ("case x in a) b;& ", "! 1:18 Incomplete expected a pattern, found end of input"),
    ("case x in\n", "! 2:1 Incomplete expected a pattern, found end of input"),
    ("case x in a) b\n", "! 2:1 Incomplete expected `esac`, found end of input"),
];

#[test]
fn errors() {
    check(show, ERRORS);
}

const TOKENS_OF_RESERVED_WORDS: &[(&str, &str)] = &[
    (
        "if a; then b; fi",
        "Reserved:if _ Word:a Operator:; _ Reserved:then _ Word:b Operator:; _ Reserved:fi",
    ),
    (
        "case x in a) b;; esac",
        "Reserved:case _ Word:x _ Reserved:in _ Word:a Operator:) _ Word:b Operator:;; _ Reserved:esac",
    ),
    (
        "while a\ndo\n b\ndone",
        r#"Reserved:while _ Word:a Newline:"\n" Reserved:do Newline:"\n" _ Word:b Newline:"\n" Reserved:done"#,
    ),
];

#[test]
fn tokens_of_reserved_words() {
    check(tokens, TOKENS_OF_RESERVED_WORDS);
}

const SPANS: &[(&str, &str, &[&str])] = &[
    ("(a; b\nc)", "compound", &["(a; b\nc)"]),
    ("{ a; b\n}", "compound", &["{ a; b\n}"]),
    ("if a; then b; fi", "compound", &["if a; then b; fi"]),
    ("for x in a 'b c' $d; do :; done", "name", &["x"]),
    ("case x in a|b) c; d;; (e) f;& esac", "case-item", &["a|b) c; d;;", "(e) f;&"]),
    ("case if in a) ;; esac", "word", &["if", "a"]),
    ("case x in a) b\nesac", "case-item", &["a) b"]),
    ("case x in a|bc) esac", "case-item", &["a|bc"]),
    (
        "if a; then for x in 1 2; do while b; do case $x in 1) ( c; { d; } );; esac; done; done; fi",
        "compound",
        &[
            "if a; then for x in 1 2; do while b; do case $x in 1) ( c; { d; } );; esac; done; done; fi",
            "for x in 1 2; do while b; do case $x in 1) ( c; { d; } );; esac; done; done",
            "while b; do case $x in 1) ( c; { d; } );; esac; done",
            "case $x in 1) ( c; { d; } );; esac",
            "( c; { d; } )",
            "{ d; }",
        ],
    ),
];

#[test]
fn spans() {
    check_spans(SPANS);
}
