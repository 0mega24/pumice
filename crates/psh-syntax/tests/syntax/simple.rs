use psh_syntax::{Command, ErrorKind, SimpleCommand, SimpleItem, TokenKind};

use crate::common::{first_error, parse_ok, text, tokens};

/// The only command of `src`, which must be a simple command.
fn simple(src: &str) -> SimpleCommand {
    let program = parse_ok(src);
    assert_eq!(
        program.commands.len(),
        1,
        "{src:?} has one complete command"
    );
    let Command::Simple(command) = &program.commands[0].items[0].and_or.first.commands[0] else {
        panic!("{src:?} must be a simple command");
    };
    command.clone()
}

/// A letter for each item: `A` assignment, `W` word, `R` redirection.
fn shape(command: &SimpleCommand) -> String {
    command
        .items
        .iter()
        .map(|item| match item {
            SimpleItem::Assignment(_) => 'A',
            SimpleItem::Word(_) => 'W',
            SimpleItem::Redirect(_) => 'R',
        })
        .collect()
}

#[test]
fn words_are_the_command_name_and_arguments() {
    let src = "echo  a   b";
    let command = simple(src);
    assert_eq!(shape(&command), "WWW", "three words");
    assert_eq!(text(src, command.span), src, "span covers the items");
    let SimpleItem::Word(word) = &command.items[1] else {
        panic!("word")
    };
    assert_eq!(text(src, word.span), "a", "word span");
}

#[test]
fn assignments_before_the_command_name_are_prefix() {
    let command = simple("a=1 b=2 cmd x");
    assert_eq!(
        shape(&command),
        "AAWW",
        "two assignments, then the name and an argument"
    );
    let SimpleItem::Assignment(first) = &command.items[0] else {
        panic!("assignment")
    };
    assert_eq!(first.name, "a", "assignment name");
    let SimpleItem::Assignment(second) = &command.items[1] else {
        panic!("assignment")
    };
    assert_eq!(second.name, "b", "second assignment name");
}

#[test]
fn assignment_word_after_the_command_name_is_a_word() {
    let command = simple("cmd a=1");
    assert_eq!(
        shape(&command),
        "WW",
        "XCU 2.10.2 rule 7b: no assignment after the name"
    );
}

#[test]
fn command_of_only_assignments_is_valid() {
    let src = "a=1 b=";
    let command = simple(src);
    assert_eq!(shape(&command), "AA", "assignments only");
    let SimpleItem::Assignment(empty) = &command.items[1] else {
        panic!("assignment")
    };
    assert!(empty.value.parts.is_empty(), "b= has an empty value");
    assert_eq!(text(src, empty.span), "b=", "assignment span");
}

#[test]
fn redirections_mix_with_prefix_and_suffix_items() {
    assert_eq!(
        shape(&simple(">f cmd")),
        "RW",
        "redirection before the name"
    );
    assert_eq!(
        shape(&simple("cmd >f arg")),
        "WRW",
        "redirection between arguments"
    );
    assert_eq!(
        shape(&simple("a=1 >f b=2 cmd")),
        "ARAW",
        "cmd_prefix mixes both kinds"
    );
    assert_eq!(
        shape(&simple(">f")),
        "R",
        "a redirection alone is a command"
    );
    assert_eq!(
        shape(&simple("cmd >f b=2")),
        "WRW",
        "b=2 after the name is a word"
    );
}

#[test]
fn assignment_value_has_word_parts() {
    let src = "a=x$y'z'";
    let command = simple(src);
    let SimpleItem::Assignment(assignment) = &command.items[0] else {
        panic!("assignment")
    };
    assert_eq!(
        assignment.value.parts.len(),
        3,
        "literal, parameter and quote"
    );
    assert_eq!(text(src, assignment.value.span), "x$y'z'", "value span");
}

#[test]
fn assignment_value_can_be_quoted_with_blanks() {
    let command = simple("a=\"x y\" b");
    assert_eq!(shape(&command), "AW", "the quoted blank stays in the value");
}

#[test]
fn assignment_name_token_includes_the_equals_sign() {
    assert_eq!(
        tokens("a_1=x"),
        [(TokenKind::AssignmentName, "a_1="), (TokenKind::Word, "x")],
        "name= then value",
    );
}

#[test]
fn text_that_is_not_a_name_before_equals_is_a_word() {
    for src in [
        "1a=x", "a-b=x", "=x", "a.b=x", "'a'=x", "a\\=x", "\"a\"=x", "a$b=x",
    ] {
        assert_eq!(
            shape(&simple(src)),
            "W",
            "XCU 3.216: {src:?} is not an assignment"
        );
    }
}

#[test]
fn name_with_underscore_and_digits_is_an_assignment() {
    for src in ["_=x", "A9_z=x", "a=b=c"] {
        assert_eq!(shape(&simple(src)), "A", "{src:?}");
    }
}

#[test]
fn reserved_word_is_a_word_after_the_command_name() {
    let command = simple("echo if then fi { } ! done");
    assert_eq!(
        shape(&command),
        "WWWWWWWW",
        "rule 1: not in command-name position"
    );
    let kinds: Vec<TokenKind> = tokens("echo if { }")
        .into_iter()
        .filter(|(_, t)| *t != " ")
        .map(|(k, _)| k)
        .collect();
    assert_eq!(
        kinds,
        [TokenKind::Word; 4],
        "the tokens are words, not reserved words"
    );
}

#[test]
fn reserved_word_after_a_separator_is_reserved() {
    let kinds: Vec<(TokenKind, &str)> = tokens("echo; if true; then :; fi")
        .into_iter()
        .filter(|(k, _)| *k == TokenKind::Reserved)
        .collect();
    assert_eq!(
        kinds,
        [
            (TokenKind::Reserved, "if"),
            (TokenKind::Reserved, "then"),
            (TokenKind::Reserved, "fi"),
        ],
        "XCU 2.4: recognized at the start of a command",
    );
}

#[test]
fn quoted_or_escaped_reserved_word_is_a_word() {
    for src in [
        "'if' x", "\"if\" x", "i\\f x", "\\if x", "if$x y", "iff x", "fif x",
    ] {
        assert_eq!(
            shape(&simple(src)),
            "WW",
            "XCU 2.4: {src:?} is not reserved"
        );
    }
}

#[test]
fn brace_is_reserved_only_as_a_whole_word() {
    assert_eq!(shape(&simple("{x")), "W", "brace then x is a word");
    assert_eq!(shape(&simple("}x")), "W", "closing brace then x is a word");
    assert_eq!(shape(&simple("{}")), "W", "both braces together are a word");
    assert_eq!(
        shape(&simple("echo {")),
        "WW",
        "an opening brace after a command name is a word"
    );
}

#[test]
fn closing_words_without_an_opener_are_errors() {
    for src in [
        "}", "fi", "done", "esac", "then", "else", "elif", "do", "in",
    ] {
        assert_eq!(
            first_error(src).kind,
            ErrorKind::Unexpected,
            "{src:?} can not start a command"
        );
    }
}

#[test]
fn closing_word_error_names_the_word_and_its_position() {
    let error = first_error("a\nfi");
    assert_eq!(error.message, "expected a command, found `fi`", "message");
    assert_eq!(
        (error.line, error.column, error.offset),
        (2, 1, 2),
        "position"
    );
}

#[test]
fn reserved_word_with_a_line_continuation_is_one_word() {
    let src = "i\\\nf true; then :; fi";
    assert_eq!(
        tokens(src)[..3],
        [
            (TokenKind::Reserved, "i"),
            (TokenKind::LineContinuation, "\\\n"),
            (TokenKind::Reserved, "f"),
        ],
        "XCU 2.2.1: the continuation is removed before token recognition",
    );
    assert_eq!(parse_ok(src).commands.len(), 1, "one command");
}

#[test]
fn word_of_a_reserved_word_prefix_is_not_reserved() {
    assert_eq!(shape(&simple("ifx")), "W", "ifx");
    assert_eq!(
        shape(&simple("whiles")),
        "W",
        "whiles is longer than any reserved word"
    );
    assert_eq!(shape(&simple("untilx")), "W", "untilx is a word");
}

#[test]
fn comment_after_a_word_needs_a_blank() {
    assert_eq!(shape(&simple("echo a#b")), "WW", "a#b is one word");
    assert_eq!(shape(&simple("echo a #b")), "WW", "#b is a comment");
}

#[test]
fn word_can_contain_operator_characters_when_quoted() {
    assert_eq!(
        shape(&simple("echo ';' '&&' \"|\" \\> \\(")),
        "WWWWWW",
        "quoted operators"
    );
}

#[test]
fn blank_and_continuation_between_items_are_skipped() {
    assert_eq!(
        shape(&simple("a \\\n b")),
        "WW",
        "continuation between words"
    );
    assert_eq!(
        shape(&simple("a\\\nb c")),
        "WW",
        "continuation inside a word"
    );
}

#[test]
fn parenthesis_after_a_command_with_arguments_is_an_error() {
    assert_eq!(
        first_error("echo )").kind,
        ErrorKind::Unexpected,
        "a lone ) is an error"
    );
    assert_eq!(
        first_error("echo a ()").kind,
        ErrorKind::Unexpected,
        "( after an argument"
    );
    assert_eq!(
        first_error("a=1 f ()").kind,
        ErrorKind::Unexpected,
        "( after a prefix"
    );
}
