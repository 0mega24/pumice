use psh_syntax::{Command, RedirectKind, SimpleItem, Span};

use crate::common::{check, check_spans, parse_ok, show, tokens};

const TREES: &[(&str, &str)] = &[
    ("cat <<'EOF'\n$x\nEOF\n", r#"[cat (<<q EOF "$x\n")]"#),
    ("cat <<\"EOF\"\n$x\nEOF\n", r#"[cat (<<q EOF "$x\n")]"#),
    ("cat <<\\EOF\n$x\nEOF\n", r#"[cat (<<q EOF "$x\n")]"#),
    ("cat <<E\"O\"F\n$x\nEOF\n", r#"[cat (<<q EOF "$x\n")]"#),
    ("cat <<E'O'F\n$x\nEOF\n", r#"[cat (<<q EOF "$x\n")]"#),
    ("cat <<$'EOF'\n$x\nEOF\n", r#"[cat (<<q EOF "$x\n")]"#),
    ("cat <<EOF\nEOF\n", "[cat (<< EOF)]"),
    ("cat <<$x\n$x\n", r#"[cat (<< "$x")]"#),
    ("cat <<\"a$x\"\n$y\na$x\n", r#"[cat (<<q "a$x" "$y\n")]"#),
    ("cat <<-EOF\n\t\ta\n\tb\nc\n\t\tEOF\n", r#"[cat (<<- EOF "a\nb\nc\n")]"#),
    ("cat <<EOF\n\ta\n\tEOF\nEOF\n", r#"[cat (<< EOF "\ta\n\tEOF\n")]"#),
    ("cat <<-EOF\n \ta\n \tEOF\nEOF\n", r#"[cat (<<- EOF " \ta\n \tEOF\n")]"#),
    ("cat <<EOF\nEOF \nEOFx\nxEOF\nEOF\n", r#"[cat (<< EOF "EOF \nEOFx\nxEOF\n")]"#),
    ("cat <<EOF\nfoo\\\nEOF\nbar\nEOF\n", r#"[cat (<< EOF "fooEOF\nbar\n")]"#),
    ("cat <<EOF\nEO\\\nF\nbar\nEOF\n", r#"[cat (<< EOF "EOF\nbar\n")]"#),
    ("cat <<EOF\nfoo\\\\\nEOF\n", r#"[cat (<< EOF foo \\ "\n")]"#),
    ("cat <<'EOF'\nfoo\\\nEOF\necho after\n", r#"[cat (<<q EOF "foo\\\n")] [echo after]"#),
    ("cat <<-EOF\n\tfoo\\\n\tbar\nEOF\n", r#"[cat (<<- EOF "foo\tbar\n")]"#),
    (
        "cat <<EOF\na $x ${y:-z} $(echo) `echo` $((1+2)) b\nEOF\n",
        r#"[cat (<< EOF "a " $x " " ($ y :- z) " " (cs [echo]) " " (bq "echo" [echo]) " " (ar "1+2") " b\n")]"#,
    ),
    (
        "cat <<EOF\n\\$x \\`a\\` \\\\ \\a \\\"\nEOF\n",
        r#"[cat (<< EOF \$ "x " \` a \` " " \\ " \\a \\\"\n")]"#,
    ),
    ("cat <<EOF\n\"a\" 'b' $'c'\nEOF\n", r#"[cat (<< EOF "\"a\" 'b' $'c'\n")]"#),
    ("cat <<EOF\ncost $ 5 $\nEOF\n", r#"[cat (<< EOF "cost $ 5 $\n")]"#),
    ("cat <<'EOF'\n$x `y` $(z) \\a\nEOF\n", r#"[cat (<<q EOF "$x `y` $(z) \\a\n")]"#),
    ("cat <<-'EOF'\n\ta $x\n\t\tb\n\tEOF\n", r#"[cat (<<-q EOF "a $x\nb\n")]"#),
    ("cat <<'EOF'\nEOF\n", "[cat (<<q EOF)]"),
    ("cat <<EOF\na\nEOF", r#"[cat (<< EOF "a\n")]"#),
    (
        "cat <<A <<'B'; cat <<C\n1\nA\n$2\nB\n3\nC\n",
        r#"(; [cat (<< A "1\n") (<<q B "$2\n")] [cat (<< C "3\n")])"#,
    ),
    ("cat <<EOF\n$(cat <<X\nin\nX\n)\nEOF\n", r#"[cat (<< EOF (cs [cat (<< X "in\n")]) "\n")]"#),
    ("echo $(cat <<EOF\nin\nEOF\n)\n", r#"[echo (cs [cat (<< EOF "in\n")])]"#),
    (
        "echo `cat <<EOF\nin\nEOF\n`\n",
        r#"[echo (bq "cat <<EOF\nin\nEOF\n" [cat (<< EOF "in\n")])]"#,
    ),
    ("cat <<EOF $(echo a)\nbody\nEOF\n", r#"[cat (<< EOF "body\n") (cs [echo a])]"#),
    ("cat <<E | cat <<F\na\nE\nb\nF\n", r#"(| [cat (<< E "a\n")] [cat (<< F "b\n")])"#),
    (
        "true && cat <<E || cat <<F\na\nE\nb\nF\n",
        r#"(|| (&& [true] [cat (<< E "a\n")]) [cat (<< F "b\n")])"#,
    ),
    ("{ cat <<E\na\nE\n}\ncat <<F\nb\nF\n", r#"(brace [cat (<< E "a\n")]) [cat (<< F "b\n")]"#),
    ("(cat <<E\na\nE\n)\ncat <<F\nb\nF\n", r#"(sub [cat (<< E "a\n")]) [cat (<< F "b\n")]"#),
    ("if cat <<E; then cat <<F\na\nE\nb\nF\nfi\n", r#"(if [cat (<< E "a\n")] [cat (<< F "b\n")])"#),
    (
        "if false; then :; elif cat <<E; then :; else cat <<F\na\nE\nb\nF\nfi\n",
        r#"(if [false] [:] (elif [cat (<< E "a\n")] [:]) (else [cat (<< F "b\n")]))"#,
    ),
    (
        "while cat <<E; do cat <<F; break; done\na\nE\nb\nF\n",
        r#"(while [cat (<< E "a\n")] (; [cat (<< F "b\n")] [break]))"#,
    ),
    (
        "until cat <<E; do cat <<F; break; done\na\nE\nb\nF\n",
        r#"(until [cat (<< E "a\n")] (; [cat (<< F "b\n")] [break]))"#,
    ),
    (
        "for i in 1; do cat <<E; cat <<F; done\na\nE\nb\nF\n",
        r#"(for i (in 1) (; [cat (<< E "a\n")] [cat (<< F "b\n")]))"#,
    ),
    (
        "case x in x) cat <<E;; y) cat <<F;; esac\na\nE\nb\nF\n",
        r#"(case x ((x) [cat (<< E "a\n")] ;;) ((y) [cat (<< F "b\n")] ;;))"#,
    ),
    (
        "f() { cat <<E; cat <<F; }\na\nE\nb\nF\n",
        r#"(fn f (brace (; [cat (<< E "a\n")] [cat (<< F "b\n")])))"#,
    ),
    ("{ :; } <<E; cat <<F\na\nE\nb\nF\n", r#"(; (brace [:] (<< E "a\n")) [cat (<< F "b\n")])"#),
    (
        "f() { :; } <<E\na\nE\ncat <<F\nb\nF\n",
        r#"(fn f (brace [:] (<< E "a\n"))) [cat (<< F "b\n")]"#,
    ),
    ("for i in $(cat <<E); do :; done\na\nE\n", r#"(for i (in (cs [cat (<< E "a\n")])) [:])"#),
    ("case $(cat <<E) in x) :;; esac\na\nE\n", r#"(case (cs [cat (<< E "a\n")]) ((x) [:] ;;))"#),
    ("case x in $(cat <<E)) :;; esac\na\nE\n", r#"(case x (((cs [cat (<< E "a\n")])) [:] ;;))"#),
    ("x=$(cat <<E) cat\na\nE\n", r#"[(= x (cs [cat (<< E "a\n")])) cat]"#),
    ("cat > $(cat <<E)\na\nE\n", r#"[cat (> (cs [cat (<< E "a\n")]))]"#),
    ("echo \"$(cat <<E)\"\na\nE\n", r#"[echo (dq (cs [cat (<< E "a\n")]))]"#),
    ("echo ${x:-$(cat <<E)}\na\nE\n", r#"[echo ($ x :- (cs [cat (<< E "a\n")]))]"#),
    ("{ :; } > $(cat <<E)\na\nE\n", r#"(brace [:] (> (cs [cat (<< E "a\n")])))"#),
    ("cat <<A $(cat <<B)\na\nA\nb\nB\n", r#"[cat (<< A "a\n") (cs [cat (<< B "b\n")])]"#),
    ("cat <<EOF\nab $x\nEOF\n", r#"[cat (<< EOF "ab " $x "\n")]"#),
    ("cat <<-EOF\n\ta\n\tb\nEOF\n", r#"[cat (<<- EOF "a\nb\n")]"#),
    ("cat <<E\n`echo \\\"a\\\"`\nE\n", r#"[cat (<< E (bq "echo \"a\"" [echo (dq a)]) "\n")]"#),
    ("cat <<A $(cat <<B\nb\nB\n)\na\nA\n", r#"[cat (<< A "a\n") (cs [cat (<< B "b\n")])]"#),
    (
        "cat <<A; echo $(cat <<B)\na\nA\nb\nB\n",
        r#"(; [cat (<< A "a\n")] [echo (cs [cat (<< B "b\n")])])"#,
    ),
];

#[test]
fn trees() {
    check(show, TREES);
}

const ERRORS: &[(&str, &str)] = &[
    ("cat <<EOF\na\n", "! 2:1 Incomplete here-document has no end line"),
    ("cat <<EOF\n", "! 2:1 Incomplete here-document has no end line"),
    ("cat <<'EOF'\na\nEO\n", "! 2:1 Incomplete here-document has no end line"),
    ("cat <<-EOF\n\ta\nxEOF", "! 2:1 Incomplete here-document has no end line"),
    ("cat <<EOF", "! 1:10 Incomplete here-document has no body"),
    ("cat <<EOF; echo a", "! 1:18 Incomplete here-document has no body"),
    ("{ cat <<EOF; }", "! 1:15 Incomplete here-document has no body"),
    ("cat <<A <<B\n1\nA\n2\n", "! 4:1 Incomplete here-document has no end line"),
    (
        "cat <<EOF\n$(echo\nEOF\necho next\n",
        "[echo next] ! 3:1 Unexpected expected `)`, found end of input",
    ),
    (
        "cat <<A <<B\n$(\nA\nb\nB\necho next\n",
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
        "cat <<EOF\na $x\nEOF\nls\n",
        r#"Word:cat _ Operator:<< Word:EOF Newline:"\n" HereDocBody:"a " Parameter:$x HereDocBody:"\n" HereDocEnd:"EOF\n" Word:ls Newline:"\n""#,
    ),
    (
        "cat <<'E'\na $x\nE\n",
        r#"Word:cat _ Operator:<< SingleQuoted:'E' Newline:"\n" HereDocBody:"a $x\n" HereDocEnd:"E\n""#,
    ),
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
    ("cat <<'EOF'\n$x\nEOF\n", "delim", &["'EOF'"]),
    ("cat <<\"EOF\"\n$x\nEOF\n", "delim", &[r#""EOF""#]),
    ("cat <<\\EOF\n$x\nEOF\n", "delim", &[r"\EOF"]),
    ("cat <<E\"O\"F\n$x\nEOF\n", "delim", &[r#"E"O"F"#]),
    ("cat <<E'O'F\n$x\nEOF\n", "delim", &["E'O'F"]),
    ("cat <<$'EOF'\n$x\nEOF\n", "delim", &["$'EOF'"]),
    ("cat <<'EOF'\n$x `y` $(z) \\a\nEOF\n", "lit", &["cat", "$x `y` $(z) \\a\n"]),
    ("cat <<'EOF'\nEOF\n", "body", &["EOF\n"]),
    ("cat <<EOF\na\nb\nEOF\necho x\n", "body", &["a\nb\nEOF\n"]),
    ("cat <<EOF\na\nEOF", "body", &["a\nEOF"]),
    ("for i in $(cat <<E); do :; done\na\nE\n", "body", &["a\nE\n"]),
    ("case $(cat <<E) in x) :;; esac\na\nE\n", "body", &["a\nE\n"]),
    ("case x in $(cat <<E)) :;; esac\na\nE\n", "body", &["a\nE\n"]),
    ("x=$(cat <<E) cat\na\nE\n", "body", &["a\nE\n"]),
    ("cat > $(cat <<E)\na\nE\n", "body", &["a\nE\n"]),
    ("echo \"$(cat <<E)\"\na\nE\n", "body", &["a\nE\n"]),
    ("echo ${x:-$(cat <<E)}\na\nE\n", "body", &["a\nE\n"]),
    ("{ :; } > $(cat <<E)\na\nE\n", "body", &["a\nE\n"]),
    ("cat <<EOF\nab $x\nEOF\n", "lit", &["cat", "ab ", "\n"]),
    ("cat <<EOF\nab $x\nEOF\n", "param", &["$x"]),
    ("cat <<-EOF\n\ta\n\tb\nEOF\n", "lit", &["cat", "a\n\tb\n"]),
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
