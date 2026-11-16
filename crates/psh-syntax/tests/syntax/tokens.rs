use psh_syntax::{ErrorKind, TokenKind};

use crate::common::{first_error, parse_ok, tokens};

#[test]
fn tokens_cover_blanks_comments_and_continuations() {
    let src = "a\\\nb  # note\n\tc";
    assert_eq!(
        tokens(src),
        [
            (TokenKind::Word, "a"),
            (TokenKind::LineContinuation, "\\\n"),
            (TokenKind::Word, "b"),
            (TokenKind::Blank, "  "),
            (TokenKind::Comment, "# note"),
            (TokenKind::Newline, "\n"),
            (TokenKind::Blank, "\t"),
            (TokenKind::Word, "c"),
        ],
        "tokens of {src:?}",
    );
}

#[test]
fn empty_input_has_no_command() {
    assert!(
        parse_ok("").commands.is_empty(),
        "empty input has no command"
    );
}

#[test]
fn open_quote_is_incomplete() {
    assert_eq!(
        first_error("echo 'a").kind,
        ErrorKind::Incomplete,
        "open quote"
    );
}

#[test]
fn each_operator_is_one_operator_token() {
    let src = "a<b>c>>d>|e<>f<&1>&2 && g || h ; i & j | k";
    let operators: Vec<&str> = tokens(src)
        .into_iter()
        .filter(|(kind, _)| *kind == TokenKind::Operator)
        .map(|(_, t)| t)
        .collect();
    assert_eq!(
        operators,
        [
            "<", ">", ">>", ">|", "<>", "<&", ">&", "&&", "||", ";", "&", "|"
        ],
        "XCU 2.10.2 operators with the longest match",
    );
}

#[test]
fn case_and_subshell_operators_are_operator_tokens() {
    let operators: Vec<&str> = tokens("(a); case x in (a|b) c;; d) e;& esac")
        .into_iter()
        .filter(|(kind, _)| *kind == TokenKind::Operator)
        .map(|(_, t)| t)
        .collect();
    assert_eq!(
        operators,
        ["(", ")", ";", "(", "|", ")", ";;", ")", ";&"],
        "operators"
    );
}

#[test]
fn here_document_operators_are_operator_tokens() {
    assert_eq!(tokens("a<<b\nb\n")[1], (TokenKind::Operator, "<<"), "<<");
    assert_eq!(tokens("a<<-b\nb\n")[1], (TokenKind::Operator, "<<-"), "<<-");
}

#[test]
fn operator_with_continuations_splits_into_one_token_per_piece() {
    assert_eq!(
        tokens("a<\\\n<\\\n-b\nb\n")[1..6],
        [
            (TokenKind::Operator, "<"),
            (TokenKind::LineContinuation, "\\\n"),
            (TokenKind::Operator, "<"),
            (TokenKind::LineContinuation, "\\\n"),
            (TokenKind::Operator, "-"),
        ],
        "<<- written over three lines",
    );
}

#[test]
fn word_kinds_depend_on_the_position() {
    assert_eq!(
        tokens("if x; then y=1 if; fi"),
        [
            (TokenKind::Reserved, "if"),
            (TokenKind::Blank, " "),
            (TokenKind::Word, "x"),
            (TokenKind::Operator, ";"),
            (TokenKind::Blank, " "),
            (TokenKind::Reserved, "then"),
            (TokenKind::Blank, " "),
            (TokenKind::AssignmentName, "y="),
            (TokenKind::Word, "1"),
            (TokenKind::Blank, " "),
            (TokenKind::Word, "if"),
            (TokenKind::Operator, ";"),
            (TokenKind::Blank, " "),
            (TokenKind::Reserved, "fi"),
        ],
        "if after an assignment is not at a command start, so it is a word",
    );
}
