use psh_syntax::{Command, RedirectKind, SimpleItem, Span};

use crate::common::{check, check_spans, parse_ok, show, tokens};

const TREES: &[(&str, &str)] = &[
    ("cat <<-EOF\n\t\ta\n\tb\nc\n\t\tEOF\n", r#"[cat (<<- EOF "a\nb\nc\n")]"#),
    ("cat <<EOF\n\ta\n\tEOF\nEOF\n", r#"[cat (<< EOF "\ta\n\tEOF\n")]"#),
    ("cat <<EOF\nfoo\\\nEOF\nbar\nEOF\n", r#"[cat (<< EOF "fooEOF\nbar\n")]"#),
    ("cat <<EOF\nfoo\\\\\nEOF\n", r#"[cat (<< EOF foo \\ "\n")]"#),
    ("cat <<'EOF'\nfoo\\\nEOF\necho after\n", r#"[cat (<<q EOF "foo\\\n")] [echo after]"#),
    (
        "cat <<EOF\na $x ${y:-z} $(echo) `echo` $((1+2)) b\nEOF\n",
        r#"[cat (<< EOF "a " $x " " ($ y :- z) " " (cs [echo]) " " (bq "echo" [echo]) " " (ar "1+2") " b\n")]"#,
    ),
    ("cat <<EOF\n\"a\" 'b' $'c'\nEOF\n", r#"[cat (<< EOF "\"a\" 'b' $'c'\n")]"#),
    ("cat <<EOF $(echo a)\nbody\nEOF\n", r#"[cat (<< EOF "body\n") (cs [echo a])]"#),
    ("{ cat <<E\na\nE\n}\ncat <<F\nb\nF\n", r#"(brace [cat (<< E "a\n")]) [cat (<< F "b\n")]"#),
    ("x=$(cat <<E) cat\na\nE\n", r#"[(= x (cs [cat (<< E "a\n")])) cat]"#),
    ("cat <<E\n`echo \\\"a\\\"`\nE\n", r#"[cat (<< E (bq "echo \"a\"" [echo (dq a)]) "\n")]"#),
    ("cat <<A $(cat <<B\nb\nB\n)\na\nA\n", r#"[cat (<< A "a\n") (cs [cat (<< B "b\n")])]"#),
];

#[test]
fn trees() {
    check(show, TREES);
}

const ERRORS: &[(&str, &str)] = &[
    ("cat <<EOF\n", "! 2:1 Incomplete here-document has no end line"),
    ("cat <<EOF", "! 1:10 Incomplete here-document has no body"),
    (
        "cat <<EOF\n$(echo\nEOF\necho next\n",
        "[echo next] ! 3:1 Unexpected expected `)`, found end of input",
    ),
    (
        "cat <<A; fi\na\nA\ncat <<B\nb\nB\n",
        r#"[cat (<< B "b\n")] ! 1:10 Unexpected expected a command, found `fi`"#,
    ),
];

#[test]
fn errors() {
    check(show, ERRORS);
}

const TOKENS_OF_HERE_DOCUMENTS: &[(&str, &str)] = &[
    (
        "cat <<E\na\\\nb\\$\nE\n",
        r#"Word:cat _ Operator:<< Word:E Newline:"\n" HereDocBody:a LineContinuation:"\\\n" HereDocBody:b Escape:"\\$" HereDocBody:"\n" HereDocEnd:"E\n""#,
    ),
    (
        "cat <<-E\n\ta\n\tE\n",
        r#"Word:cat _ Operator:<<- Word:E Newline:"\n" HereDocBody:"\t" HereDocBody:"a\n" HereDocEnd:"\tE\n""#,
    ),
];

#[test]
fn tokens_of_here_documents() {
    check(tokens, TOKENS_OF_HERE_DOCUMENTS);
}

const SPANS: &[(&str, &str, &[&str])] = &[
    ("cat <<$'EOF'\n$x\nEOF\n", "delim", &["$'EOF'"]),
    ("cat <<'EOF'\n$x `y` $(z) \\a\nEOF\n", "lit", &["cat", "$x `y` $(z) \\a\n"]),
    ("cat <<'EOF'\nEOF\n", "body", &["EOF\n"]),
    ("for i in $(cat <<E); do :; done\na\nE\n", "body", &["a\nE\n"]),
    ("case x in $(cat <<E)) :;; esac\na\nE\n", "body", &["a\nE\n"]),
    (
        "a[$(cat <<E)]= b=($(cat <<E) [$(cat <<E)]=${b[$(cat <<E)]})\n1\nE\n2\nE\n3\nE\n4\nE\n",
        "body",
        &["1\nE\n", "2\nE\n", "3\nE\n", "4\nE\n"],
    ),
];

#[test]
fn spans() {
    check_spans(SPANS);
}

#[test]
fn empty_body_span_is_the_end_line() {
    let program = parse_ok("cat <<EOF\nEOF\n");
    let Command::Simple(cat) = &program.commands[0].items[0].and_or.first.commands[0] else {
        panic!("simple command");
    };
    let SimpleItem::Redirect(redirect) = &cat.items[1] else { panic!("redirection") };
    let RedirectKind::HereDoc(doc) = &redirect.kind else { panic!("here-document") };
    assert_eq!(doc.body_span, Span { start: 10, end: 14 }, "the end line after the operator line");
}
