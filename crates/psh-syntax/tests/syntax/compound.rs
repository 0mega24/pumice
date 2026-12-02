use crate::common::{check, show};

const TREES: &[(&str, &str)] = &[
    ("{ a; } always { b; } >f", "(always [a] [b] (> f))"),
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
    (
        "case x in a) b;;& c) ;;\\\n& d) e\n;;& esac",
        "(case x ((a) [b] ;;&) ((c) ;;&) ((d) [e] ;;&))",
    ),
    ("((i++ < (2))) >f", r#"(arith "i++ < (2)" (> f))"#),
    ("(\\\n(1)\\\n)", r#"(arith "1")"#),
    ("((a); (b))", "(sub (; (sub [a]) (sub [b])))"),
    ("((a) )", "(sub (sub [a]))"),
    (r#"((a = ")" + "(" + `)` ))"#, r#"(arith "a = \")\" + \"(\" + `)` ")"#),
    (r#"((a = "$(b ")")" + "it's" ))"#, r#"(arith "a = \"$(b \")\")\" + \"it's\" ")"#),
    (r"((a = \) + '\' + ')' ))", r#"(arith "a = \\) + '\\' + ')' ")"#),
    (r#"((a = '"' + { + ${a#)} + ${a#(} ))"#, r#"(arith "a = '\"' + { + ${a#)} + ${a#(} ")"#),
    ("((16#f + 1))", r#"(arith "16#f + 1")"#),
    ("((a # (\n) | (b))", "(sub (| (sub [a]) (sub [b])))"),
    ("((a <<E\nit's\nE\n) | b)", "(sub (| (sub [a (<< E \"it's\\n\")]) [b]))"),
    ("for ((i=$(a; b); ;)) do c; done", r#"(arith-for "i=$(a; b)" " " "" [c])"#),
    ("f() ((1)); g() [[ a ]]", r#"(; (fn f (arith "1")) (fn g (cond a)))"#),
    ("for ((i=(0); ;i++)) do a; done", r#"(arith-for "i=(0)" " " "i++" [a])"#),
    ("for  ((;;));\ndo a; done", r#"(arith-for "" "" "" [a])"#),
    ("for ((;;))\n{ a; } <f", r#"(arith-for "" "" "" [a] (< f))"#),
    ("[[ -f a || ! b == c* && (d =~ e) ]]", "(cond (|| (-f a) (&& (! (== b c*)) (=~ d e))))"),
    ("[[ a<b&&c > d||(e)]] 2>f", "(cond (|| (&& (< a b) (> c d)) e) (2> f))"),
    ("[[\n(\na\n)\n&&\nb = c\n||\n! d\n]]", "(cond (|| (&& a (= b c)) (! d)))"),
    ("[[ = ]]; [[ -f == ]]; [[ '-f' ]]", r#"(; (cond =) (cond (-f ==)) (cond (sq "-f")))"#),
    ("[[ -q -nt x ]]; [[ a -eq b ]]", "(; (cond (-nt -q x)) (cond (-eq a b)))"),
    ("[[ a =~ (b c|;<)$x[(]) ]]", r#"(cond (=~ a (w "(b c|;<)" $x "[(])")))"#),
    ("[[ (a =~ b|c) ]]", "(cond (=~ a b|c))"),
    ("[[ !(a == b) && c != !(d|e f) ]]", r#"(cond (&& (! (== a b)) (!= c "!(d|e f)")))"#),
    ("echo [[ a ]] [ b ]", r#"[echo "[[" a "]]" "[" b "]"]"#),
    (
        "[[ $(a <<E\nx\nE\n) == $(b <<F\ny\nF\n) && -n $(c <<G\nz\nG\n) ]]",
        r#"(cond (&& (== (cs [a (<< E "x\n")]) (cs [b (<< F "y\n")])) (-n (cs [c (<< G "z\n")]))))"#,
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
    ("case x in a) ;;&", "! 1:17 Incomplete expected a pattern, found end of input"),
    ("a ;;& b", "! 1:3 Unexpected expected a newline or `;`, found `;;&`"),
    ("((1", "! 1:1 Incomplete unterminated arithmetic expansion"),
    ("((1)", "! 1:1 Incomplete unterminated arithmetic expansion"),
    ("for ((1;2)) do", "! 1:5 Unexpected expected `((init; condition; step))`"),
    ("for ((1;2;3;4)) do", "! 1:5 Unexpected expected `((init; condition; step))`"),
    ("for ((;;)) a", "! 1:12 Unexpected expected `do`, found `a`"),
    ("for ((;;)) { a;", "! 1:16 Incomplete expected `}`, found end of input"),
    ("[[ ]]", "! 1:4 Unexpected expected an operand, found `]]`"),
    ("[[ && ]]", "! 1:4 Unexpected expected an operand, found `&&`"),
    ("[[ -n ]]", "! 1:7 Unexpected expected an operand, found `]]`"),
    ("[[ a == ]]", "! 1:9 Unexpected expected an operand, found `]]`"),
    ("[[ a <", "! 1:7 Incomplete expected an operand, found end of input"),
    ("[[ a &&", "! 1:8 Incomplete expected an operand, found end of input"),
    ("[[ a", "! 1:5 Incomplete expected `]]`, found end of input"),
    ("[[ a b ]]", "! 1:6 Unexpected expected `]]`, found `b`"),
    ("[[ a =~ b c ]]", "! 1:11 Unexpected expected `]]`, found `c`"),
    ("[[ a =~ b; ]]", "! 1:10 Unexpected expected `]]`, found `;`"),
    ("[[ (a ]]", "! 1:7 Unexpected expected `)`, found `]]`"),
    ("]] a", "! 1:1 Unexpected expected a command, found `]]`"),
];

#[test]
fn errors() {
    check(show, ERRORS);
}

#[test]
fn posix_has_no_test_next_terminator() {
    for (posix, errors) in [(false, 0), (true, 1)] {
        let next = psh_syntax::parse_next("case a in a) ;;& esac", 0, posix, &|_, _, _| false);
        assert_eq!(next.errors.len(), errors, "posix={posix}");
    }
}
