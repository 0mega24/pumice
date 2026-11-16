use psh_syntax::{
    Command, CompoundKind, ErrorKind, Redirect, RedirectKind, RedirectOp, SimpleCommand,
    SimpleItem, TokenKind,
};

use crate::common::{first_error, parse_ok, text, tokens};

/// The redirections of the only command of `src`, which must be a simple command.
fn redirects(src: &str) -> Vec<Redirect> {
    let program = parse_ok(src);
    let Command::Simple(SimpleCommand { items, .. }) =
        &program.commands[0].items[0].and_or.first.commands[0]
    else {
        panic!("{src:?} must be a simple command");
    };
    items
        .iter()
        .filter_map(|item| match item {
            SimpleItem::Redirect(r) => Some(r.clone()),
            SimpleItem::Assignment(_) | SimpleItem::Word(_) => None,
        })
        .collect()
}

/// The operator and the target text of a file redirection.
fn file(src: &str, redirect: &Redirect) -> (RedirectOp, String) {
    let RedirectKind::File(op, target) = &redirect.kind else {
        panic!("file redirection")
    };
    (*op, text(src, target.span).to_owned())
}

#[test]
fn each_file_operator_has_its_kind() {
    let cases = [
        ("<", RedirectOp::Input),
        (">", RedirectOp::Output),
        (">>", RedirectOp::Append),
        (">|", RedirectOp::Clobber),
        ("<>", RedirectOp::ReadWrite),
        ("<&", RedirectOp::DupInput),
        (">&", RedirectOp::DupOutput),
    ];
    for (operator, kind) in cases {
        let src = format!("cmd {operator} target");
        let found = redirects(&src);
        assert_eq!(found.len(), 1, "{src:?}");
        assert_eq!(
            file(&src, &found[0]),
            (kind, "target".to_owned()),
            "{src:?}"
        );
        assert_eq!(found[0].fd, None, "{src:?} has no fd");
        assert_eq!(
            text(&src, found[0].span),
            format!("{operator} target"),
            "span of {src:?}"
        );
    }
}

#[test]
fn target_can_follow_the_operator_without_a_blank() {
    let src = "cmd >f";
    assert_eq!(
        file(src, &redirects(src)[0]),
        (RedirectOp::Output, "f".to_owned()),
        "{src:?}"
    );
}

#[test]
fn io_number_before_an_operator_is_the_fd() {
    let src = "cmd 2>x";
    let found = redirects(src);
    assert_eq!(found[0].fd, Some(2), "fd");
    assert_eq!(text(src, found[0].span), "2>x", "span starts at the number");
    assert_eq!(
        tokens(src)[2..],
        [
            (TokenKind::IoNumber, "2"),
            (TokenKind::Operator, ">"),
            (TokenKind::Word, "x"),
        ],
        "IO_NUMBER, operator, target",
    );
}

#[test]
fn io_number_has_many_digits_and_works_for_each_direction() {
    assert_eq!(redirects("cmd 12>x")[0].fd, Some(12), "two digits");
    assert_eq!(redirects("cmd 0<x")[0].fd, Some(0), "zero with <");
    assert_eq!(redirects("cmd 3>&1")[0].fd, Some(3), "with >&");
    assert_eq!(
        redirects("2>x cmd")[0].fd,
        Some(2),
        "at the start of the command"
    );
}

#[test]
fn digit_before_a_blank_is_a_word() {
    let src = "cmd 2 >x";
    let found = redirects(src);
    assert_eq!(
        found[0].fd, None,
        "XCU 2.10.1 rule 2: the number must touch the operator"
    );
    assert_eq!(tokens(src)[2], (TokenKind::Word, "2"), "2 is a word");
}

#[test]
fn digit_inside_a_word_is_not_an_io_number() {
    let src = "a2>x";
    assert_eq!(redirects(src)[0].fd, None, "a2 is a word");
    assert_eq!(tokens(src)[0], (TokenKind::Word, "a2"), "token");
    assert_eq!(redirects("cmd 2a>x")[0].fd, None, "2a is a word");
}

#[test]
fn io_number_with_a_line_continuation_is_still_one_number() {
    let src = "cmd 1\\\n2>x";
    assert_eq!(
        redirects(src)[0].fd,
        Some(12),
        "digits split by a continuation"
    );
}

#[test]
fn io_number_too_large_for_a_descriptor_is_an_error() {
    assert_eq!(
        first_error("cmd 99999999999>x").kind,
        ErrorKind::Unexpected,
        "overflow"
    );
    assert_eq!(
        redirects("cmd 4294967295>x")[0].fd,
        Some(u32::MAX),
        "largest fd"
    );
}

#[test]
fn several_redirections_keep_source_order() {
    let src = "cmd >a 2>&1 <b";
    let found = redirects(src);
    assert_eq!(found.len(), 3, "three redirections");
    assert_eq!(file(src, &found[0]).0, RedirectOp::Output, "first");
    assert_eq!(file(src, &found[1]).0, RedirectOp::DupOutput, "second");
    assert_eq!(found[1].fd, Some(2), "second fd");
    assert_eq!(file(src, &found[2]).0, RedirectOp::Input, "third");
}

#[test]
fn here_document_operator_makes_a_heredoc_redirection() {
    let src = "cat <<EOF\nbody\nEOF\n";
    let found = redirects(src);
    let RedirectKind::HereDoc(doc) = &found[0].kind else {
        panic!("here-document")
    };
    assert_eq!(doc.delimiter, "EOF", "delimiter");
    assert!(!doc.strip_tabs, "<< keeps tabs");
    assert_eq!(text(src, doc.delimiter_span), "EOF", "delimiter span");
    assert_eq!(
        text(src, found[0].span),
        "<<EOF",
        "redirection span ends at the delimiter"
    );
}

#[test]
fn dash_variant_strips_tabs_and_takes_an_fd() {
    let src = "cat 3<<-EOF\n\tbody\n\tEOF\n";
    let found = redirects(src);
    let RedirectKind::HereDoc(doc) = &found[0].kind else {
        panic!("here-document")
    };
    assert!(doc.strip_tabs, "<<- strips tabs");
    assert_eq!(found[0].fd, Some(3), "fd before <<-");
}

#[test]
fn here_document_delimiter_can_be_separated_by_blanks() {
    let src = "cat << EOF\nEOF\n";
    let found = redirects(src);
    let RedirectKind::HereDoc(doc) = &found[0].kind else {
        panic!("here-document")
    };
    assert_eq!(doc.delimiter, "EOF", "delimiter after a blank");
}

#[test]
fn redirection_without_a_target_at_end_of_input_is_incomplete() {
    for src in [
        "cat >", "cat <", "cat >>", "cat >|", "cat <>", "cat <&", "cat >&", "cat <<", "cat <<-",
        "cat 2>",
    ] {
        assert_eq!(first_error(src).kind, ErrorKind::Incomplete, "{src:?}");
    }
}

#[test]
fn redirection_without_a_target_before_another_token_is_unexpected() {
    for src in [
        "cat > ;",
        "cat >\n",
        "cat > | x",
        "cat > > x",
        "cat < )",
        "cat <<\n",
        "cat > &&",
    ] {
        assert_eq!(first_error(src).kind, ErrorKind::Unexpected, "{src:?}");
    }
}

#[test]
fn missing_target_error_says_what_was_expected() {
    assert_eq!(
        first_error("cat > ;").message,
        "expected a file name, found `;`",
        "file redirection",
    );
    assert_eq!(
        first_error("cat << ;").message,
        "expected a here-document delimiter, found `;`",
        "here-document",
    );
}

#[test]
fn redirections_after_a_compound_command_belong_to_it() {
    let src = "{ a; } >f 2>g";
    let program = parse_ok(src);
    let Command::Compound(command) = &program.commands[0].items[0].and_or.first.commands[0] else {
        panic!("compound command");
    };
    assert!(
        matches!(command.kind, CompoundKind::BraceGroup(_)),
        "brace group"
    );
    assert_eq!(command.redirects.len(), 2, "two redirections");
    assert_eq!(
        text(src, command.span),
        src,
        "span reaches the last redirection"
    );
}

#[test]
fn every_compound_command_takes_a_redirect_list() {
    for src in [
        "( a ) <f",
        "if a; then b; fi >f",
        "while a; do b; done >f",
        "until a; do b; done >f",
        "for x in a; do b; done >f",
        "case x in a) b;; esac >f",
    ] {
        let program = parse_ok(src);
        let Command::Compound(command) = &program.commands[0].items[0].and_or.first.commands[0]
        else {
            panic!("{src:?} must be compound");
        };
        assert_eq!(command.redirects.len(), 1, "{src:?}");
    }
}

#[test]
fn word_after_a_compound_command_is_an_error() {
    assert_eq!(
        first_error("( a ) b").kind,
        ErrorKind::Unexpected,
        "no word after a subshell"
    );
    assert_eq!(
        first_error("{ a; } >f b").kind,
        ErrorKind::Unexpected,
        "no word after redirections"
    );
}

#[test]
fn redirection_target_can_be_quoted_or_expanded() {
    let src = "cmd >\"a b\" <$f";
    let found = redirects(src);
    assert_eq!(file(src, &found[0]).1, "\"a b\"", "quoted target");
    assert_eq!(file(src, &found[1]).1, "$f", "expanded target");
}
