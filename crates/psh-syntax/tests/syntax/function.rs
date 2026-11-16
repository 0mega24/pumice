use psh_syntax::{Command, CompoundKind, ErrorKind, FunctionDefinition};

use crate::common::{first_error, parse_ok, text};

/// The only command of `src`, which must be a function definition.
fn function(src: &str) -> FunctionDefinition {
    let program = parse_ok(src);
    assert_eq!(
        program.commands.len(),
        1,
        "{src:?} has one complete command"
    );
    let Command::Function(function) = &program.commands[0].items[0].and_or.first.commands[0] else {
        panic!("{src:?} must be a function definition");
    };
    function.clone()
}

#[test]
fn function_has_a_name_and_a_body() {
    let src = "f() { :; }";
    let function = function(src);
    assert_eq!(function.name, "f", "name");
    assert_eq!(text(src, function.name_span), "f", "name span");
    assert_eq!(text(src, function.span), src, "span covers name and body");
    assert!(
        matches!(function.body.kind, CompoundKind::BraceGroup(_)),
        "brace group body"
    );
}

#[test]
fn function_accepts_blanks_and_newlines_around_the_parentheses() {
    for src in [
        "f () { :; }",
        "f ( ) { :; }",
        "f()\n{ :; }",
        "f()\n\n\n{ :; }",
        "f(){ :; }",
        "f()#c\n{ :; }",
    ] {
        assert_eq!(function(src).name, "f", "{src:?}");
    }
}

#[test]
fn function_body_can_be_any_compound_command() {
    for (src, body) in [
        ("f() ( :; )", "subshell"),
        ("f() if a; then b; fi", "if"),
        ("f() while a; do b; done", "while"),
        ("f() until a; do b; done", "until"),
        ("f() for x in a; do b; done", "for"),
        ("f() case x in a) b;; esac", "case"),
    ] {
        let kind = function(src).body.kind;
        let found = match kind {
            CompoundKind::Subshell(_) => "subshell",
            CompoundKind::If(_) => "if",
            CompoundKind::While(_) => "while",
            CompoundKind::Until(_) => "until",
            CompoundKind::For(_) => "for",
            CompoundKind::Case(_) => "case",
            CompoundKind::BraceGroup(_) => "brace",
        };
        assert_eq!(found, body, "{src:?}");
    }
}

#[test]
fn function_body_takes_redirections() {
    let src = "f() { :; } >out 2>&1";
    let function = function(src);
    assert_eq!(function.body.redirects.len(), 2, "two redirections");
    assert_eq!(
        text(src, function.span),
        src,
        "span includes the redirections"
    );
}

#[test]
fn function_name_can_have_underscores_and_digits() {
    assert_eq!(function("_f1_() { :; }").name, "_f1_", "name");
}

#[test]
fn function_can_define_a_function() {
    let outer = function("f() { g() { :; }; }");
    let CompoundKind::BraceGroup(list) = &outer.body.kind else {
        panic!("brace group")
    };
    assert!(
        matches!(list.items[0].and_or.first.commands[0], Command::Function(_)),
        "inner definition",
    );
}

#[test]
fn function_can_be_followed_by_more_commands() {
    let program = parse_ok("f() { :; }; f\ng() ( : )\n");
    assert_eq!(program.commands.len(), 2, "two lines");
    assert_eq!(program.commands[0].items.len(), 2, "definition and a call");
}

#[test]
fn function_name_must_be_a_name() {
    for src in [
        "1f() { :; }",
        "'f'() { :; }",
        "a-b() { :; }",
        "\"f\"() { :; }",
        "$f() { :; }",
        "f\\g() { :; }",
    ] {
        assert_eq!(first_error(src).kind, ErrorKind::Unexpected, "{src:?}");
    }
    let error = first_error("1f() { :; }");
    assert_eq!(error.message, "invalid function name", "message");
    assert_eq!((error.line, error.column), (1, 1), "position is the name");
}

#[test]
fn function_body_must_be_a_compound_command() {
    for src in [
        "f() echo", "f() a=1", "f() >x", "f() 2>x", "f() !", "f() ;", "f() }",
    ] {
        assert_eq!(first_error(src).kind, ErrorKind::Unexpected, "{src:?}");
    }
    assert_eq!(
        first_error("f() echo").message,
        "expected a compound command, found `echo`",
        "message"
    );
}

#[test]
fn function_head_needs_both_parentheses() {
    assert_eq!(
        first_error("f( x) { :; }").kind,
        ErrorKind::Unexpected,
        "word in the parentheses"
    );
    assert_eq!(
        first_error("f(( ) { :; }").kind,
        ErrorKind::Unexpected,
        "double ("
    );
}

#[test]
fn open_function_definition_is_incomplete() {
    for src in [
        "f()",
        "f(",
        "f()\n",
        "f() {",
        "f() { :;",
        "f() (",
        "f() if a; then",
    ] {
        assert_eq!(first_error(src).kind, ErrorKind::Incomplete, "{src:?}");
    }
}

#[test]
fn parenthesis_after_other_words_does_not_define_a_function() {
    assert_eq!(
        first_error("echo f() { :; }").kind,
        ErrorKind::Unexpected,
        "name is not first"
    );
    assert_eq!(
        first_error("a=1 f() { :; }").kind,
        ErrorKind::Unexpected,
        "assignment first"
    );
    assert_eq!(
        first_error(">x f() { :; }").kind,
        ErrorKind::Unexpected,
        "redirection first"
    );
}

#[test]
fn reserved_word_as_a_function_name_is_a_compound_start_not_a_name() {
    assert_eq!(
        first_error("if() { :; }").kind,
        ErrorKind::Unexpected,
        "if starts an if clause"
    );
}
