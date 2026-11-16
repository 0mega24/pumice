use psh_syntax::{
    Command, CompoundCommand, CompoundKind, ErrorKind, HereDoc, List, Program, Redirect,
    RedirectKind, SimpleItem, TokenKind, WordPart, parse,
};

use crate::common::{first_error, parse_ok, text, tokens};

/// The here-documents of the redirections in `redirects`.
fn of_redirects(redirects: &[Redirect]) -> Vec<&HereDoc> {
    redirects
        .iter()
        .filter_map(|r| match &r.kind {
            RedirectKind::HereDoc(h) => Some(h),
            RedirectKind::File(..) => None,
        })
        .collect()
}

/// The here-documents of the first command of the first pipeline of each item of `list`.
fn of_list(list: &List) -> Vec<&HereDoc> {
    list.items
        .iter()
        .flat_map(|i| {
            let mut found = of_pipeline(&i.and_or.first.commands);
            for (_, pipeline) in &i.and_or.rest {
                found.extend(of_pipeline(&pipeline.commands));
            }
            found
        })
        .collect()
}

fn of_pipeline(commands: &[Command]) -> Vec<&HereDoc> {
    commands
        .iter()
        .flat_map(|c| match c {
            Command::Simple(s) => s
                .items
                .iter()
                .filter_map(|i| match i {
                    SimpleItem::Redirect(Redirect {
                        kind: RedirectKind::HereDoc(h),
                        ..
                    }) => Some(h),
                    SimpleItem::Assignment(_) | SimpleItem::Word(_) | SimpleItem::Redirect(_) => {
                        None
                    }
                })
                .collect(),
            Command::Compound(c) => of_compound(c),
            Command::Function(f) => of_compound(&f.body),
        })
        .collect()
}

fn of_compound(compound: &CompoundCommand) -> Vec<&HereDoc> {
    let mut found = match &compound.kind {
        CompoundKind::BraceGroup(l) | CompoundKind::Subshell(l) => of_list(l),
        CompoundKind::For(f) => of_list(&f.body),
        CompoundKind::Case(c) => c
            .items
            .iter()
            .filter_map(|i| i.body.as_ref())
            .flat_map(of_list)
            .collect(),
        CompoundKind::If(i) => {
            let mut found = of_list(&i.condition);
            found.extend(of_list(&i.then_body));
            for (condition, body) in &i.elifs {
                found.extend(of_list(condition));
                found.extend(of_list(body));
            }
            found.extend(i.else_body.iter().flat_map(of_list));
            found
        }
        CompoundKind::While(l) | CompoundKind::Until(l) => {
            let mut found = of_list(&l.condition);
            found.extend(of_list(&l.body));
            found
        }
    };
    found.extend(of_redirects(&compound.redirects));
    found
}

/// The here-documents of all commands of `src`, in tree order.
fn here_docs(program: &Program) -> Vec<&HereDoc> {
    program.commands.iter().flat_map(of_list).collect()
}

/// The text of the parts of a body: `Literal` as `text`, others by kind.
fn describe(parts: &[WordPart]) -> Vec<String> {
    parts
        .iter()
        .map(|part| match part {
            WordPart::Literal(_, t) => format!("lit:{t}"),
            WordPart::Escaped(_, c) => format!("esc:{c}"),
            WordPart::Parameter(p) => format!("param:{}", p.name),
            WordPart::CommandSubstitution(..) => "cmd".to_owned(),
            WordPart::Backquoted(_) => "bq".to_owned(),
            WordPart::Arithmetic(_, t) => format!("arith:{t}"),
            other @ (WordPart::SingleQuoted(..)
            | WordPart::DollarSingleQuoted(..)
            | WordPart::DoubleQuoted(..)) => panic!("unexpected body part {other:?}"),
        })
        .collect()
}

/// Parses `src` and gives the only here-document of its first command.
fn only_here_doc(src: &str) -> HereDoc {
    let program = parse_ok(src);
    let found = here_docs(&program);
    assert_eq!(found.len(), 1, "{src:?} must have one here-document");
    found[0].clone()
}

/// The body of the only here-document, as a description of its parts.
fn body_of(src: &str) -> Vec<String> {
    describe(&only_here_doc(src).body)
}

#[test]
fn quoted_delimiter_forms_are_quote_removed_and_flagged() {
    for delimiter in ["'EOF'", "\"EOF\"", "\\EOF", "E\"O\"F", "E'O'F", "$'EOF'"] {
        let src = format!("cat <<{delimiter}\n$x\nEOF\n");
        let h = only_here_doc(&src);
        assert_eq!(h.delimiter, "EOF", "delimiter of {src:?}");
        assert!(h.quoted, "{src:?} has a quoted delimiter");
        assert_eq!(
            text(&src, h.delimiter_span),
            delimiter,
            "delimiter span of {src:?}"
        );
    }
}

#[test]
fn unquoted_delimiter_is_the_word_as_written() {
    let h = only_here_doc("cat <<EOF\nEOF\n");
    assert_eq!(h.delimiter, "EOF", "plain delimiter");
    assert!(!h.quoted, "a plain delimiter is not quoted");
    let expansion = only_here_doc("cat <<$x\n$x\n");
    assert_eq!(expansion.delimiter, "$x", "an expansion stays as written");
    assert!(!expansion.quoted, "an expansion is not a quote");
    assert!(!expansion.strip_tabs, "<< does not remove tabs");
}

#[test]
fn quote_in_double_quoted_delimiter_keeps_its_expansion_text() {
    let h = only_here_doc("cat <<\"a$x\"\n$y\na$x\n");
    assert_eq!(h.delimiter, "a$x", "delimiter text");
    assert!(h.quoted, "double quotes quote the delimiter");
    assert_eq!(describe(&h.body), ["lit:$y\n"], "the body is literal");
}

#[test]
fn dash_removes_leading_tabs_of_body_and_end_line() {
    let src = "cat <<-EOF\n\t\ta\n\tb\nc\n\t\tEOF\n";
    let h = only_here_doc(src);
    assert!(h.strip_tabs, "<<- sets strip_tabs");
    assert_eq!(
        describe(&h.body),
        ["lit:a\nb\nc\n"],
        "body after tab removal"
    );
}

#[test]
fn plain_here_document_keeps_tabs_and_needs_the_bare_delimiter() {
    let src = "cat <<EOF\n\ta\n\tEOF\nEOF\n";
    assert_eq!(
        body_of(src),
        ["lit:\ta\n\tEOF\n"],
        "a tab before the delimiter is body text"
    );
}

#[test]
fn dash_removes_only_tabs_not_spaces() {
    let src = "cat <<-EOF\n \ta\n \tEOF\nEOF\n";
    assert_eq!(
        body_of(src),
        ["lit: \ta\n \tEOF\n"],
        "spaces stop the tab removal"
    );
}

#[test]
fn text_after_the_delimiter_does_not_end_the_body() {
    let src = "cat <<EOF\nEOF \nEOFx\nxEOF\nEOF\n";
    assert_eq!(
        body_of(src),
        ["lit:EOF \nEOFx\nxEOF\n"],
        "only a line of the delimiter ends it"
    );
}

#[test]
fn line_continuation_joins_lines_in_an_unquoted_body() {
    // yash: `foo\<newline>EOF` is not an end line; the joined line is body text.
    let src = "cat <<EOF\nfoo\\\nEOF\nbar\nEOF\n";
    assert_eq!(
        body_of(src),
        ["lit:fooEOF\nbar\n"],
        "continuation hides the delimiter"
    );
}

#[test]
fn delimiter_split_by_a_continuation_is_not_an_end_line() {
    let src = "cat <<EOF\nEO\\\nF\nbar\nEOF\n";
    assert_eq!(
        body_of(src),
        ["lit:EOF\nbar\n"],
        "a joined delimiter is body text"
    );
}

#[test]
fn double_backslash_at_line_end_is_no_continuation() {
    let src = "cat <<EOF\nfoo\\\\\nEOF\n";
    assert_eq!(
        body_of(src),
        ["lit:foo", "esc:\\", "lit:\n"],
        "the escaped backslash ends the line"
    );
}

#[test]
fn quoted_body_has_no_continuation() {
    // yash: in a quoted body the backslash and the newline are kept.
    let src = "cat <<'EOF'\nfoo\\\nEOF\necho after\n";
    let program = parse_ok(src);
    let found = here_docs(&program);
    assert_eq!(
        describe(&found[0].body),
        ["lit:foo\\\n"],
        "backslash and newline stay"
    );
    assert_eq!(
        program.commands.len(),
        2,
        "the command after the end line is parsed"
    );
}

#[test]
fn tab_removal_does_not_apply_after_a_continuation() {
    // yash: `<<-` removes tabs at the start of an input line, not after a continuation.
    let src = "cat <<-EOF\n\tfoo\\\n\tbar\nEOF\n";
    assert_eq!(
        body_of(src),
        ["lit:foo\tbar\n"],
        "the tab after the continuation stays"
    );
}

#[test]
fn unquoted_body_parses_expansions() {
    let src = "cat <<EOF\na $x ${y:-z} $(echo) `echo` $((1+2)) b\nEOF\n";
    assert_eq!(
        body_of(src),
        [
            "lit:a ",
            "param:x",
            "lit: ",
            "param:y",
            "lit: ",
            "cmd",
            "lit: ",
            "bq",
            "lit: ",
            "arith:1+2",
            "lit: b\n"
        ],
        "parts of the body"
    );
}

#[test]
fn unquoted_body_backslash_quotes_only_dollar_backtick_backslash() {
    let src = "cat <<EOF\n\\$x \\`a\\` \\\\ \\a \\\"\nEOF\n";
    assert_eq!(
        body_of(src),
        [
            "esc:$",
            "lit:x ",
            "esc:`",
            "lit:a",
            "esc:`",
            "lit: ",
            "esc:\\",
            "lit: \\a \\\"\n"
        ],
        "escapes in the body"
    );
}

#[test]
fn unquoted_body_double_quote_and_single_quote_are_literal() {
    let src = "cat <<EOF\n\"a\" 'b' $'c'\nEOF\n";
    assert_eq!(body_of(src), ["lit:\"a\" 'b' $'c'\n"], "quotes are text");
}

#[test]
fn dollar_before_nothing_special_is_literal_in_a_body() {
    let src = "cat <<EOF\ncost $ 5 $\nEOF\n";
    assert_eq!(body_of(src), ["lit:cost $ 5 $\n"], "a lone dollar is text");
}

#[test]
fn quoted_body_is_one_literal_with_no_expansion() {
    let src = "cat <<'EOF'\n$x `y` $(z) \\a\nEOF\n";
    let h = only_here_doc(src);
    assert_eq!(
        describe(&h.body),
        ["lit:$x `y` $(z) \\a\n"],
        "quoted body text"
    );
    assert!(
        matches!(h.body.as_slice(), [WordPart::Literal(span, _)] if text(src, *span) == "$x `y` $(z) \\a\n"),
        "the literal span is the body lines"
    );
}

#[test]
fn quoted_body_with_dash_has_tabs_removed() {
    let src = "cat <<-'EOF'\n\ta $x\n\t\tb\n\tEOF\n";
    assert_eq!(
        body_of(src),
        ["lit:a $x\nb\n"],
        "quoted body after tab removal"
    );
}

#[test]
fn empty_body_has_no_parts() {
    for src in ["cat <<EOF\nEOF\n", "cat <<'EOF'\nEOF\n"] {
        let h = only_here_doc(src);
        assert!(h.body.is_empty(), "{src:?} has an empty body");
        assert_eq!(
            h.body_span.start,
            "cat <<EOF\n".len() + usize::from(src.contains('\'')) * 2,
            "start"
        );
        assert_eq!(
            h.body_span.end,
            src.len(),
            "an empty body span is the end line"
        );
    }
}

#[test]
fn body_span_covers_body_lines_and_the_end_line() {
    let src = "cat <<EOF\na\nb\nEOF\necho x\n";
    let h = only_here_doc(src);
    assert_eq!(
        text(src, h.body_span),
        "a\nb\nEOF\n",
        "span includes the end line"
    );
    assert_eq!(
        describe(&h.body),
        ["lit:a\nb\n"],
        "the body has no end line"
    );
}

#[test]
fn end_line_may_end_the_input_without_a_newline() {
    let src = "cat <<EOF\na\nEOF";
    let h = only_here_doc(src);
    assert_eq!(describe(&h.body), ["lit:a\n"], "body");
    assert_eq!(text(src, h.body_span), "a\nEOF", "span");
}

#[test]
fn tokens_of_a_here_document() {
    assert_eq!(
        tokens("cat <<EOF\na $x\nEOF\nls\n"),
        [
            (TokenKind::Word, "cat"),
            (TokenKind::Blank, " "),
            (TokenKind::Operator, "<<"),
            (TokenKind::Word, "EOF"),
            (TokenKind::Newline, "\n"),
            (TokenKind::HereDocBody, "a "),
            (TokenKind::Parameter, "$x"),
            (TokenKind::HereDocBody, "\n"),
            (TokenKind::HereDocEnd, "EOF\n"),
            (TokenKind::Word, "ls"),
            (TokenKind::Newline, "\n"),
        ],
        "tokens"
    );
}

#[test]
fn tokens_of_quoted_body_escapes_and_continuations() {
    assert_eq!(
        tokens("cat <<'E'\na $x\nE\n"),
        [
            (TokenKind::Word, "cat"),
            (TokenKind::Blank, " "),
            (TokenKind::Operator, "<<"),
            (TokenKind::SingleQuoted, "'E'"),
            (TokenKind::Newline, "\n"),
            (TokenKind::HereDocBody, "a $x\n"),
            (TokenKind::HereDocEnd, "E\n"),
        ],
        "quoted body tokens"
    );
    assert_eq!(
        tokens("cat <<E\na\\\nb\\$\nE\n")[5..],
        [
            (TokenKind::HereDocBody, "a"),
            (TokenKind::LineContinuation, "\\\n"),
            (TokenKind::HereDocBody, "b"),
            (TokenKind::Escape, "\\$"),
            (TokenKind::HereDocBody, "\n"),
            (TokenKind::HereDocEnd, "E\n"),
        ],
        "continuation and escape tokens"
    );
}

#[test]
fn tokens_cover_removed_tabs() {
    assert_eq!(
        tokens("cat <<-E\n\ta\n\tE\n")[4..],
        [
            (TokenKind::Newline, "\n"),
            (TokenKind::HereDocBody, "\t"),
            (TokenKind::HereDocBody, "a\n"),
            (TokenKind::HereDocEnd, "\tE\n"),
        ],
        "tab tokens"
    );
}

#[test]
fn bodies_of_two_here_documents_follow_in_order() {
    let src = "cat <<A <<'B'; cat <<C\n1\nA\n$2\nB\n3\nC\n";
    let program = parse_ok(src);
    let found = here_docs(&program);
    let bodies: Vec<_> = found.iter().map(|h| describe(&h.body)).collect();
    assert_eq!(
        bodies,
        [
            vec!["lit:1\n".to_owned()],
            vec!["lit:$2\n".to_owned()],
            vec!["lit:3\n".to_owned()]
        ],
        "bodies in source order"
    );
    assert_eq!(found.len(), 3, "three here-documents");
}

#[test]
fn command_substitution_in_a_body_gets_its_own_here_document() {
    let src = "cat <<EOF\n$(cat <<X\nin\nX\n)\nEOF\n";
    let h = only_here_doc(src);
    let [
        WordPart::CommandSubstitution(_, inner),
        WordPart::Literal(..),
    ] = h.body.as_slice()
    else {
        panic!(
            "body must be a substitution and a newline, got {:?}",
            h.body
        );
    };
    let inner_docs = of_list(&inner.commands[0]);
    assert_eq!(inner_docs.len(), 1, "the inner here-document");
    assert_eq!(
        describe(&inner_docs[0].body),
        ["lit:in\n"],
        "the inner body"
    );
}

#[test]
fn here_document_inside_command_substitution_reads_its_body_in_it() {
    let src = "echo $(cat <<EOF\nin\nEOF\n)\n";
    let program = parse_ok(src);
    let Command::Simple(simple) = &program.commands[0].items[0].and_or.first.commands[0] else {
        panic!("simple command expected");
    };
    let SimpleItem::Word(word) = &simple.items[1] else {
        panic!("word expected")
    };
    let WordPart::CommandSubstitution(_, inner) = &word.parts[0] else {
        panic!("substitution expected");
    };
    let docs = of_list(&inner.commands[0]);
    assert_eq!(
        describe(&docs[0].body),
        ["lit:in\n"],
        "body inside the substitution"
    );
}

#[test]
fn here_document_in_backquotes_gets_its_body() {
    let src = "echo `cat <<EOF\nin\nEOF\n`\n";
    let program = parse_ok(src);
    let Command::Simple(simple) = &program.commands[0].items[0].and_or.first.commands[0] else {
        panic!("simple command expected");
    };
    let SimpleItem::Word(word) = &simple.items[1] else {
        panic!("word expected")
    };
    let WordPart::Backquoted(bq) = &word.parts[0] else {
        panic!("backquote expected")
    };
    let docs = of_list(&bq.program.commands[0]);
    assert_eq!(
        describe(&docs[0].body),
        ["lit:in\n"],
        "body inside the backquotes"
    );
}

#[test]
fn here_document_outside_a_substitution_waits_for_the_newline() {
    let src = "cat <<EOF $(echo a)\nbody\nEOF\n";
    assert_eq!(body_of(src), ["lit:body\n"], "body after the line");
}

#[test]
fn here_documents_get_bodies_in_every_command_form() {
    let sources = [
        "cat <<E | cat <<F\na\nE\nb\nF\n",
        "true && cat <<E || cat <<F\na\nE\nb\nF\n",
        "{ cat <<E\na\nE\n}\ncat <<F\nb\nF\n",
        "(cat <<E\na\nE\n)\ncat <<F\nb\nF\n",
        "if cat <<E; then cat <<F\na\nE\nb\nF\nfi\n",
        "if false; then :; elif cat <<E; then :; else cat <<F\na\nE\nb\nF\nfi\n",
        "while cat <<E; do cat <<F; break; done\na\nE\nb\nF\n",
        "until cat <<E; do cat <<F; break; done\na\nE\nb\nF\n",
        "for i in 1; do cat <<E; cat <<F; done\na\nE\nb\nF\n",
        "case x in x) cat <<E;; y) cat <<F;; esac\na\nE\nb\nF\n",
        "f() { cat <<E; cat <<F; }\na\nE\nb\nF\n",
        "{ :; } <<E; cat <<F\na\nE\nb\nF\n",
        "f() { :; } <<E\na\nE\ncat <<F\nb\nF\n",
    ];
    for src in sources {
        let program = parse_ok(src);
        let found = here_docs(&program);
        let bodies: Vec<_> = found.iter().map(|h| describe(&h.body)).collect();
        assert_eq!(
            bodies,
            [vec!["lit:a\n".to_owned()], vec!["lit:b\n".to_owned()]],
            "bodies of {src:?}"
        );
    }
}

#[test]
fn here_documents_in_words_of_every_kind_get_bodies() {
    let sources = [
        "for i in $(cat <<E); do :; done\na\nE\n",
        "case $(cat <<E) in x) :;; esac\na\nE\n",
        "case x in $(cat <<E)) :;; esac\na\nE\n",
        "x=$(cat <<E) cat\na\nE\n",
        "cat > $(cat <<E)\na\nE\n",
        "echo \"$(cat <<E)\"\na\nE\n",
        "echo ${x:-$(cat <<E)}\na\nE\n",
        "{ :; } > $(cat <<E)\na\nE\n",
    ];
    for src in sources {
        let parse = parse(src);
        assert!(
            parse.errors.is_empty(),
            "{src:?} must parse, got {:?}",
            parse.errors
        );
        let tree = format!("{:?}", parse.program);
        assert!(
            !tree.contains("body_span: Span { start: 0, end: 0 }"),
            "the here-document of {src:?} must have a body span"
        );
        assert!(
            tree.contains("body: [Literal("),
            "the body of {src:?} must have a literal"
        );
    }
}

#[test]
fn nested_substitution_here_document_in_a_simple_command_after_a_redirect() {
    let src = "cat <<A $(cat <<B)\na\nA\nb\nB\n";
    let program = parse_ok(src);
    let docs = here_docs(&program);
    assert_eq!(describe(&docs[0].body), ["lit:a\n"], "outer body");
}

#[test]
fn missing_end_line_is_incomplete() {
    for src in [
        "cat <<EOF\na\n",
        "cat <<EOF\n",
        "cat <<'EOF'\na\nEO\n",
        "cat <<-EOF\n\ta\nxEOF",
    ] {
        assert_eq!(
            first_error(src).kind,
            ErrorKind::Incomplete,
            "{src:?} has no end line"
        );
    }
}

#[test]
fn no_newline_after_the_operator_line_is_incomplete() {
    for src in ["cat <<EOF", "cat <<EOF; echo a", "{ cat <<EOF; }"] {
        assert_eq!(
            first_error(src).kind,
            ErrorKind::Incomplete,
            "{src:?} has no body"
        );
    }
}

#[test]
fn second_here_document_without_end_line_is_incomplete() {
    let src = "cat <<A <<B\n1\nA\n2\n";
    assert_eq!(
        first_error(src).kind,
        ErrorKind::Incomplete,
        "second body is open"
    );
}

#[test]
fn unterminated_expansion_in_a_body_is_a_syntax_error_and_parsing_goes_on() {
    let src = "cat <<EOF\n$(echo\nEOF\necho next\n";
    let parse = parse(src);
    assert_eq!(parse.errors.len(), 1, "one error, got {:?}", parse.errors);
    assert_eq!(parse.errors[0].kind, ErrorKind::Unexpected, "kind");
    assert_eq!(
        parse.errors[0].line, 3,
        "the error is at the end of the body"
    );
    assert_eq!(
        parse.program.commands.len(),
        1,
        "the next command is parsed"
    );
    let covered: usize = parse.tokens.iter().map(|t| t.span.end - t.span.start).sum();
    assert_eq!(covered, src.len(), "tokens stay lossless");
}

#[test]
fn body_error_keeps_the_waiting_bodies_of_the_line_in_step() {
    let src = "cat <<A <<B\n$(\nA\nb\nB\necho next\n";
    let parse = parse(src);
    assert_eq!(parse.errors.len(), 1, "one error, got {:?}", parse.errors);
    assert_eq!(
        parse.program.commands.len(),
        1,
        "the next command is parsed"
    );
    let covered: usize = parse.tokens.iter().map(|t| t.span.end - t.span.start).sum();
    assert_eq!(covered, src.len(), "tokens stay lossless");
}

#[test]
fn spans_of_body_parts_are_offsets_into_the_source() {
    let src = "cat <<EOF\nab $x\nEOF\n";
    let h = only_here_doc(src);
    let [
        WordPart::Literal(lit, _),
        WordPart::Parameter(p),
        WordPart::Literal(tail, _),
    ] = h.body.as_slice()
    else {
        panic!("body must be text, parameter, text, got {:?}", h.body);
    };
    assert_eq!(text(src, *lit), "ab ", "first literal");
    assert_eq!(text(src, p.span), "$x", "parameter");
    assert_eq!(text(src, *tail), "\n", "second literal");
}

#[test]
fn removed_tabs_are_inside_the_span_of_the_joined_literal() {
    let src = "cat <<-EOF\n\ta\n\tb\nEOF\n";
    let h = only_here_doc(src);
    let [WordPart::Literal(span, body)] = h.body.as_slice() else {
        panic!("one literal expected, got {:?}", h.body);
    };
    assert_eq!(body, "a\nb\n", "text");
    assert_eq!(
        text(src, *span),
        "a\n\tb\n",
        "span from the first to the last kept byte"
    );
}

#[test]
fn bodies_of_a_command_with_an_error_are_not_given_to_the_next_command() {
    let src = "cat <<A; fi\na\nA\ncat <<B\nb\nB\n";
    let parse = parse(src);
    assert_eq!(parse.errors.len(), 1, "one error, got {:?}", parse.errors);
    let found = here_docs(&parse.program);
    assert_eq!(found.len(), 1, "only the second command is in the tree");
    assert_eq!(
        describe(&found[0].body),
        ["lit:b\n"],
        "the body of its own here-document"
    );
}

/// XCU 2.7.4 reads an unquoted body as if in double quotes, so a backquote in it removes the
/// backslash before `"`, as yash does.
#[test]
fn backquote_in_a_body_unescapes_the_double_quote() {
    let h = only_here_doc("cat <<E\n`echo \\\"a\\\"`\nE\n");
    let [WordPart::Backquoted(bq), WordPart::Literal(..)] = h.body.as_slice() else {
        panic!("backquote and newline expected, got {:?}", h.body);
    };
    assert_eq!(bq.text, "echo \"a\"", "backquote text");
}

/// The body of `<<B` in the substitution comes first in the source, but `<<A` came first. A
/// newline inside `$(..)` reads only the bodies of operators inside it, as yash and bash do.
#[test]
fn newline_in_a_substitution_reads_only_its_own_bodies() {
    let src = "cat <<A $(cat <<B\nb\nB\n)\na\nA\n";
    let program = parse_ok(src);
    let Command::Simple(simple) = &program.commands[0].items[0].and_or.first.commands[0] else {
        panic!("simple command expected");
    };
    let [_, SimpleItem::Redirect(outer), SimpleItem::Word(word)] = simple.items.as_slice() else {
        panic!(
            "name, redirection and word expected, got {:?}",
            simple.items
        );
    };
    let RedirectKind::HereDoc(outer) = &outer.kind else {
        panic!("here-document expected")
    };
    assert_eq!(describe(&outer.body), ["lit:a\n"], "outer body");
    let WordPart::CommandSubstitution(_, inner) = &word.parts[0] else {
        panic!("substitution expected, got {:?}", word.parts);
    };
    assert_eq!(
        describe(&here_docs(inner)[0].body),
        ["lit:b\n"],
        "inner body"
    );
}

#[test]
fn operator_in_a_substitution_waits_behind_the_earlier_operator() {
    let src = "cat <<A; echo $(cat <<B)\na\nA\nb\nB\n";
    let docs: Vec<Vec<String>> = {
        let program = parse_ok(src);
        let mut found: Vec<Vec<String>> = here_docs(&program)
            .iter()
            .map(|h| describe(&h.body))
            .collect();
        let Command::Simple(echo) = &program.commands[0].items[1].and_or.first.commands[0] else {
            panic!("simple command expected");
        };
        let SimpleItem::Word(word) = &echo.items[1] else {
            panic!("word expected")
        };
        let WordPart::CommandSubstitution(_, inner) = &word.parts[0] else {
            panic!("substitution expected");
        };
        found.extend(here_docs(inner).iter().map(|h| describe(&h.body)));
        found
    };
    assert_eq!(
        docs,
        [vec!["lit:a\n".to_owned()], vec!["lit:b\n".to_owned()]],
        "bodies in order"
    );
}
