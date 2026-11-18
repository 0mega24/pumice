use crate::common::{check, check_spans, show, tokens};

const TREES: &[(&str, &str)] = &[
    ("echo  a   b", "[echo a b]"),
    ("a=1 b=2 cmd x", "[(= a 1) (= b 2) cmd x]"),
    ("cmd a=1", "[cmd a=1]"),
    ("a=1 b=", "[(= a 1) (= b (w))]"),
    (">f cmd", "[(> f) cmd]"),
    ("cmd >f arg", "[cmd (> f) arg]"),
    ("a=1 >f b=2 cmd", "[(= a 1) (> f) (= b 2) cmd]"),
    (">f", "[(> f)]"),
    ("cmd >f b=2", "[cmd (> f) b=2]"),
    ("a=x$y'z'", r#"[(= a (w x $y (sq "z")))]"#),
    ("a=\"x y\" b", r#"[(= a (dq "x y")) b]"#),
    ("1a=x", "[1a=x]"),
    ("a-b=x", "[a-b=x]"),
    ("=x", "[=x]"),
    ("a.b=x", "[a.b=x]"),
    ("'a'=x", r#"[(w (sq "a") =x)]"#),
    ("a\\=x", r"[(w a \= x)]"),
    ("\"a\"=x", "[(w (dq a) =x)]"),
    ("a$b=x", "[(w a $b =x)]"),
    ("_=x", "[(= _ x)]"),
    ("A9_z=x", "[(= A9_z x)]"),
    ("a=b=c", "[(= a b=c)]"),
    ("echo if then fi { } ! done", "[echo if then fi { } ! done]"),
    ("'if' x", r#"[(sq "if") x]"#),
    ("\"if\" x", "[(dq if) x]"),
    ("i\\f x", r"[(w i \f) x]"),
    ("\\if x", r"[(w \i f) x]"),
    ("if$x y", "[(w if $x) y]"),
    ("iff x", "[iff x]"),
    ("fif x", "[fif x]"),
    ("{x", "[{x]"),
    ("}x", "[}x]"),
    ("{}", "[{}]"),
    ("echo {", "[echo {]"),
    ("i\\\nf true; then :; fi", "(if [true] [:])"),
    ("ifx", "[ifx]"),
    ("whiles", "[whiles]"),
    ("untilx", "[untilx]"),
    ("echo a#b", "[echo a#b]"),
    ("echo a #b", "[echo a]"),
    ("echo ';' '&&' \"|\" \\> \\(", r#"[echo (sq ";") (sq "&&") (dq |) \> \(]"#),
    ("a \\\n b", "[a b]"),
    ("a\\\nb c", "[ab c]"),
];

#[test]
fn trees() {
    check(show, TREES);
}

const ERRORS: &[(&str, &str)] = &[
    ("}", "! 1:1 Unexpected expected a command, found `}`"),
    ("fi", "! 1:1 Unexpected expected a command, found `fi`"),
    ("done", "! 1:1 Unexpected expected a command, found `done`"),
    ("esac", "! 1:1 Unexpected expected a command, found `esac`"),
    ("then", "! 1:1 Unexpected expected a command, found `then`"),
    ("else", "! 1:1 Unexpected expected a command, found `else`"),
    ("elif", "! 1:1 Unexpected expected a command, found `elif`"),
    ("do", "! 1:1 Unexpected expected a command, found `do`"),
    ("in", "! 1:1 Unexpected expected a command, found `in`"),
    ("a\nfi", "[a] ! 2:1 Unexpected expected a command, found `fi`"),
    ("echo )", "! 1:6 Unexpected expected a newline or `;`, found `)`"),
    ("echo a ()", "! 1:8 Unexpected expected a newline or `;`, found `(`"),
    ("a=1 f ()", "! 1:7 Unexpected expected a newline or `;`, found `(`"),
];

#[test]
fn errors() {
    check(show, ERRORS);
}

const TOKENS_OF_NAMES_AND_RESERVED_WORDS: &[(&str, &str)] = &[
    ("a_1=x", "AssignmentName:a_1= Word:x"),
    ("echo if { }", "Word:echo _ Word:if _ Word:{ _ Word:}"),
    (
        "echo; if true; then :; fi",
        "Word:echo Operator:; _ Reserved:if _ Word:true Operator:; _ Reserved:then _ Word:: Operator:; _ Reserved:fi",
    ),
    (
        "i\\\nf true; then :; fi",
        r#"Reserved:i LineContinuation:"\\\n" Reserved:f _ Word:true Operator:; _ Reserved:then _ Word:: Operator:; _ Reserved:fi"#,
    ),
];

#[test]
fn tokens_of_names_and_reserved_words() {
    check(tokens, TOKENS_OF_NAMES_AND_RESERVED_WORDS);
}

const SPANS: &[(&str, &str, &[&str])] = &[
    ("echo  a   b", "cmd", &["echo  a   b"]),
    ("echo  a   b", "word", &["echo", "a", "b"]),
    ("a=1 b=", "=", &["a=1", "b="]),
    ("a=x$y'z'", "word", &["x$y'z'"]),
];

#[test]
fn spans() {
    check_spans(SPANS);
}
