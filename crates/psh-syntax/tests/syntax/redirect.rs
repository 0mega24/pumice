use crate::common::{check, check_spans, show, tokens};

const TREES: &[(&str, &str)] = &[
    ("cmd < target", "[cmd (< target)]"),
    ("cmd > target", "[cmd (> target)]"),
    ("cmd >> target", "[cmd (>> target)]"),
    ("cmd >| target", "[cmd (>| target)]"),
    ("cmd <> target", "[cmd (<> target)]"),
    ("cmd <& target", "[cmd (<& target)]"),
    ("cmd >& target", "[cmd (>& target)]"),
    ("cmd >f", "[cmd (> f)]"),
    ("cmd 2>x", "[cmd (2> x)]"),
    ("cmd 12>x", "[cmd (12> x)]"),
    ("cmd 0<x", "[cmd (0< x)]"),
    ("cmd 3>&1", "[cmd (3>& 1)]"),
    ("2>x cmd", "[(2> x) cmd]"),
    ("cmd 2 >x", "[cmd 2 (> x)]"),
    ("a2>x", "[a2 (> x)]"),
    ("cmd 2a>x", "[cmd 2a (> x)]"),
    ("cmd 1\\\n2>x", "[cmd (12> x)]"),
    ("cmd 4294967295>x", "[cmd (4294967295> x)]"),
    ("cmd >a 2>&1 <b", "[cmd (> a) (2>& 1) (< b)]"),
    ("cat <<EOF\nbody\nEOF\n", r#"[cat (<< EOF "body\n")]"#),
    ("cat 3<<-EOF\n\tbody\n\tEOF\n", r#"[cat (3<<- EOF "body\n")]"#),
    ("cat << EOF\nEOF\n", "[cat (<< EOF)]"),
    ("{ a; } >f 2>g", "(brace [a] (> f) (2> g))"),
    ("( a ) <f", "(sub [a] (< f))"),
    ("if a; then b; fi >f", "(if [a] [b] (> f))"),
    ("while a; do b; done >f", "(while [a] [b] (> f))"),
    ("until a; do b; done >f", "(until [a] [b] (> f))"),
    ("for x in a; do b; done >f", "(for x (in a) [b] (> f))"),
    ("case x in a) b;; esac >f", "(case x ((a) [b] ;;) (> f))"),
    ("cmd >\"a b\" <$f", r#"[cmd (> (dq "a b")) (< $f)]"#),
];

#[test]
fn trees() {
    check(show, TREES);
}

const ERRORS: &[(&str, &str)] = &[
    ("cmd 99999999999>x", "! 1:5 Unexpected file descriptor number too large"),
    ("cat >", "! 1:6 Incomplete expected a file name, found end of input"),
    ("cat <", "! 1:6 Incomplete expected a file name, found end of input"),
    ("cat >>", "! 1:7 Incomplete expected a file name, found end of input"),
    ("cat >|", "! 1:7 Incomplete expected a file name, found end of input"),
    ("cat <>", "! 1:7 Incomplete expected a file name, found end of input"),
    ("cat <&", "! 1:7 Incomplete expected a file name, found end of input"),
    ("cat >&", "! 1:7 Incomplete expected a file name, found end of input"),
    ("cat <<", "! 1:7 Incomplete expected a here-document delimiter, found end of input"),
    ("cat <<-", "! 1:8 Incomplete expected a here-document delimiter, found end of input"),
    ("cat 2>", "! 1:7 Incomplete expected a file name, found end of input"),
    ("cat > ;", "! 1:7 Unexpected expected a file name, found `;`"),
    ("cat >\n", "! 1:6 Unexpected expected a file name, found newline"),
    ("cat > | x", "! 1:7 Unexpected expected a file name, found `|`"),
    ("cat > > x", "! 1:7 Unexpected expected a file name, found `>`"),
    ("cat < )", "! 1:7 Unexpected expected a file name, found `)`"),
    ("cat <<\n", "! 1:7 Unexpected expected a here-document delimiter, found newline"),
    ("cat > &&", "! 1:7 Unexpected expected a file name, found `&&`"),
    ("cat << ;", "! 1:8 Unexpected expected a here-document delimiter, found `;`"),
    ("( a ) b", "! 1:7 Unexpected expected a newline or `;`, found `b`"),
    ("{ a; } >f b", "! 1:11 Unexpected expected a newline or `;`, found `b`"),
];

#[test]
fn errors() {
    check(show, ERRORS);
}

const TOKENS_OF_IO_NUMBERS: &[(&str, &str)] = &[
    ("cmd 2>x", "Word:cmd _ IoNumber:2 Operator:> Word:x"),
    ("cmd 2 >x", "Word:cmd _ Word:2 _ Operator:> Word:x"),
    ("a2>x", "Word:a2 Operator:> Word:x"),
];

#[test]
fn tokens_of_io_numbers() {
    check(tokens, TOKENS_OF_IO_NUMBERS);
}

const SPANS: &[(&str, &str, &[&str])] = &[
    ("cmd < target", "redir", &["< target"]),
    ("cmd > target", "redir", &["> target"]),
    ("cmd >> target", "redir", &[">> target"]),
    ("cmd >| target", "redir", &[">| target"]),
    ("cmd <> target", "redir", &["<> target"]),
    ("cmd <& target", "redir", &["<& target"]),
    ("cmd >& target", "redir", &[">& target"]),
    ("cmd >f", "word", &["cmd", "f"]),
    ("cmd 2>x", "redir", &["2>x"]),
    ("cat <<EOF\nbody\nEOF\n", "redir", &["<<EOF"]),
    ("cat <<EOF\nbody\nEOF\n", "delim", &["EOF"]),
    ("{ a; } >f 2>g", "compound", &["{ a; } >f 2>g"]),
    ("cmd >\"a b\" <$f", "word", &["cmd", r#""a b""#, "$f"]),
];

#[test]
fn spans() {
    check_spans(SPANS);
}
