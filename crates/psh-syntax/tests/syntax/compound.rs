use psh_syntax::{
    CaseClause, CaseTerminator, Command, CompoundCommand, CompoundKind, ErrorKind, ForClause,
    IfClause, List, LoopClause, TokenKind,
};

use crate::common::{first_error, parse_ok, text, tokens};

/// The only command of `src`, which must be a compound command.
fn compound(src: &str) -> CompoundCommand {
    let program = parse_ok(src);
    assert_eq!(
        program.commands.len(),
        1,
        "{src:?} has one complete command"
    );
    let Command::Compound(command) = &program.commands[0].items[0].and_or.first.commands[0] else {
        panic!("{src:?} must be a compound command");
    };
    command.clone()
}

fn for_clause(src: &str) -> ForClause {
    let CompoundKind::For(clause) = compound(src).kind else {
        panic!("{src:?} must be for")
    };
    clause
}

fn case_clause(src: &str) -> CaseClause {
    let CompoundKind::Case(clause) = compound(src).kind else {
        panic!("{src:?} must be case")
    };
    clause
}

fn if_clause(src: &str) -> IfClause {
    let CompoundKind::If(clause) = compound(src).kind else {
        panic!("{src:?} must be if")
    };
    clause
}

fn items(list: &List) -> usize {
    list.items.len()
}

#[test]
fn subshell_holds_a_compound_list() {
    let src = "(a; b\nc)";
    let command = compound(src);
    let CompoundKind::Subshell(list) = &command.kind else {
        panic!("subshell")
    };
    assert_eq!(items(list), 3, "three and-or lists");
    assert_eq!(text(src, command.span), src, "span covers both parentheses");
}

#[test]
fn subshell_needs_a_command_and_a_closing_parenthesis() {
    assert_eq!(
        first_error("( )").kind,
        ErrorKind::Unexpected,
        "empty subshell"
    );
    assert_eq!(
        first_error("(a").kind,
        ErrorKind::Incomplete,
        "open subshell"
    );
    assert_eq!(
        first_error("(a;").kind,
        ErrorKind::Incomplete,
        "open after ;"
    );
    assert_eq!(first_error("(").kind, ErrorKind::Incomplete, "lone (");
    assert_eq!(
        first_error("(a;;)").kind,
        ErrorKind::Unexpected,
        ";; in a subshell"
    );
}

#[test]
fn nested_subshells_close_one_at_a_time() {
    let command = compound("((a); (b))");
    let CompoundKind::Subshell(list) = &command.kind else {
        panic!("subshell")
    };
    assert_eq!(items(list), 2, "two inner subshells");
}

#[test]
fn brace_group_holds_a_compound_list() {
    let src = "{ a; b\n}";
    let command = compound(src);
    let CompoundKind::BraceGroup(list) = &command.kind else {
        panic!("brace group")
    };
    assert_eq!(items(list), 2, "two and-or lists");
    assert_eq!(text(src, command.span), src, "span covers both braces");
}

#[test]
fn brace_group_needs_a_separator_before_close() {
    assert_eq!(
        first_error("{ a }").kind,
        ErrorKind::Incomplete,
        "the closing brace is an argument"
    );
    assert_eq!(
        first_error("{ a; b }").kind,
        ErrorKind::Incomplete,
        "the closing brace after b is an argument"
    );
    assert_eq!(
        first_error("{a; }").kind,
        ErrorKind::Unexpected,
        "the first word is a brace and a, so the closing brace is stray"
    );
    assert_eq!(
        first_error("{ }").kind,
        ErrorKind::Unexpected,
        "no empty brace group in POSIX"
    );
    assert_eq!(
        first_error("{ a;").kind,
        ErrorKind::Incomplete,
        "open brace group"
    );
    assert_eq!(
        first_error("{").kind,
        ErrorKind::Incomplete,
        "lone opening brace"
    );
    assert_eq!(
        first_error("{ a; ) }").kind,
        ErrorKind::Unexpected,
        "stray )"
    );
}

#[test]
fn brace_group_ends_on_close_brace_after_a_background_item() {
    let command = compound("{ a & }");
    let CompoundKind::BraceGroup(list) = &command.kind else {
        panic!("brace group")
    };
    assert!(list.items[0].asynchronous, "a & is asynchronous");
}

#[test]
fn if_clause_has_condition_then_and_fi() {
    let src = "if a; then b; fi";
    let clause = if_clause(src);
    assert_eq!(items(&clause.condition), 1, "condition");
    assert_eq!(items(&clause.then_body), 1, "then body");
    assert!(clause.elifs.is_empty(), "no elif");
    assert!(clause.else_body.is_none(), "no else");
    assert_eq!(text(src, compound(src).span), src, "span");
}

#[test]
fn if_clause_takes_elif_and_else_parts() {
    let clause = if_clause("if a; then b; elif c; then d; elif e; then f; else g; h; fi");
    assert_eq!(clause.elifs.len(), 2, "two elif parts");
    assert_eq!(items(&clause.elifs[1].0), 1, "elif condition");
    assert_eq!(items(&clause.elifs[1].1), 1, "elif body");
    assert_eq!(items(&clause.else_body.expect("else part")), 2, "else body");
}

#[test]
fn if_clause_accepts_newlines_between_parts() {
    let clause = if_clause("if a\n\nthen\n b\nelse\n c\nfi");
    assert_eq!(items(&clause.then_body), 1, "then body");
    assert!(clause.else_body.is_some(), "else body");
}

#[test]
fn if_condition_is_a_compound_list() {
    let clause = if_clause("if a; b && c\n d; then :; fi");
    assert_eq!(items(&clause.condition), 3, "three and-or lists");
}

#[test]
fn if_clause_errors() {
    assert_eq!(
        first_error("if a; fi").kind,
        ErrorKind::Unexpected,
        "no then"
    );
    assert_eq!(
        first_error("if a; then fi").kind,
        ErrorKind::Unexpected,
        "empty then"
    );
    assert_eq!(
        first_error("if; then b; fi").kind,
        ErrorKind::Unexpected,
        "empty condition"
    );
    assert_eq!(
        first_error("if a; then b; else fi").kind,
        ErrorKind::Unexpected,
        "empty else"
    );
    assert_eq!(
        first_error("if a; then b; elif c; fi").kind,
        ErrorKind::Unexpected,
        "elif with no then"
    );
    assert_eq!(
        first_error("if a then b; fi").kind,
        ErrorKind::Unexpected,
        "then is an argument"
    );
}

#[test]
fn open_if_clause_is_incomplete() {
    for src in [
        "if",
        "if a",
        "if a;",
        "if a; then",
        "if a; then b",
        "if a; then b;",
        "if a; then b; elif",
        "if a; then b; elif c; then d;",
        "if a; then b; else",
        "if a; then b; else c;",
    ] {
        assert_eq!(first_error(src).kind, ErrorKind::Incomplete, "{src:?}");
    }
}

#[test]
fn while_and_until_hold_a_condition_and_a_do_group() {
    let src = "while a; b; do c; done";
    let CompoundKind::While(LoopClause { condition, body }) = compound(src).kind else {
        panic!("while");
    };
    assert_eq!(items(&condition), 2, "condition");
    assert_eq!(items(&body), 1, "body");
    let CompoundKind::Until(until) = compound("until a\ndo\n b\n c\ndone").kind else {
        panic!("until");
    };
    assert_eq!(items(&until.condition), 1, "until condition");
    assert_eq!(items(&until.body), 2, "until body");
}

#[test]
fn loop_errors() {
    assert_eq!(
        first_error("while a; do done").kind,
        ErrorKind::Unexpected,
        "empty do group"
    );
    assert_eq!(
        first_error("while; do a; done").kind,
        ErrorKind::Unexpected,
        "empty condition"
    );
    assert_eq!(
        first_error("until a; done").kind,
        ErrorKind::Unexpected,
        "no do"
    );
    assert_eq!(
        first_error("while a; do b; fi").kind,
        ErrorKind::Unexpected,
        "wrong end word"
    );
    for src in [
        "while",
        "while a",
        "while a;",
        "until a; do",
        "until a; do b",
        "while a; do b;",
    ] {
        assert_eq!(first_error(src).kind, ErrorKind::Incomplete, "{src:?}");
    }
}

#[test]
fn for_with_in_and_words() {
    let src = "for x in a 'b c' $d; do :; done";
    let clause = for_clause(src);
    assert_eq!(clause.name, "x", "name");
    assert_eq!(text(src, clause.name_span), "x", "name span");
    assert_eq!(clause.words.expect("words").len(), 3, "three words");
    assert_eq!(items(&clause.body), 1, "body");
}

#[test]
fn for_with_in_and_no_words_has_an_empty_list() {
    let clause = for_clause("for x in; do :; done");
    assert_eq!(
        clause.words,
        Some(Vec::new()),
        "in with no words is an empty list"
    );
}

#[test]
fn for_without_in_has_no_word_list() {
    assert_eq!(
        for_clause("for x do :; done").words,
        None,
        "form with no separator"
    );
    assert_eq!(for_clause("for x; do :; done").words, None, "form with ;");
    assert_eq!(
        for_clause("for x\ndo :; done").words,
        None,
        "form with newline"
    );
    assert_eq!(
        for_clause("for x\n\n do :; done").words,
        None,
        "form with newlines"
    );
}

#[test]
fn for_accepts_newlines_around_in_and_before_do() {
    let newline_first = for_clause("for x\nin a b\ndo :; done");
    assert_eq!(
        newline_first.words.expect("words").len(),
        2,
        "newline before in"
    );
    let newlines_last = for_clause("for x in a b;\n\ndo :; done");
    assert_eq!(
        newlines_last.words.expect("words").len(),
        2,
        "; then newlines before do"
    );
}

#[test]
fn reserved_words_are_plain_words_in_a_for_word_list() {
    let clause = for_clause("for x in if then fi in do2 { } !; do :; done");
    assert_eq!(
        clause.words.expect("words").len(),
        8,
        "XCU 2.10.2 rule 6: only do ends it"
    );
}

#[test]
fn for_name_must_be_a_name() {
    for src in [
        "for 1x in a; do :; done",
        "for a=b in a; do :; done",
        "for 'x' in a; do :; done",
        "for x-y in a; do :; done",
        "for $x in a; do :; done",
        "for a b in c; do :; done",
    ] {
        assert_eq!(first_error(src).kind, ErrorKind::Unexpected, "{src:?}");
    }
    assert_eq!(
        first_error("for 1x in a; do :; done").message,
        "invalid loop variable name",
        "message"
    );
}

#[test]
fn for_word_named_in_is_a_valid_name() {
    assert_eq!(
        for_clause("for in in a; do :; done").name,
        "in",
        "yash accepts it"
    );
}

#[test]
fn for_errors() {
    assert_eq!(
        first_error("for ; do :; done").kind,
        ErrorKind::Unexpected,
        "no name"
    );
    assert_eq!(
        first_error("for x in a b do :; done").kind,
        ErrorKind::Unexpected,
        "do is a word, so the do group is missing"
    );
    assert_eq!(
        first_error("for x in a; done").kind,
        ErrorKind::Unexpected,
        "no do"
    );
    assert_eq!(
        first_error("for x in a; do done").kind,
        ErrorKind::Unexpected,
        "empty body"
    );
    assert_eq!(
        first_error("for x in a; then").kind,
        ErrorKind::Unexpected,
        "wrong word"
    );
    assert_eq!(
        first_error("for x in a & do").kind,
        ErrorKind::Unexpected,
        "& ends no word list"
    );
}

#[test]
fn open_for_clause_is_incomplete() {
    for src in [
        "for",
        "for x",
        "for x in",
        "for x in a b",
        "for x in a;",
        "for x; do",
        "for x do :;",
        "for x\n",
    ] {
        assert_eq!(first_error(src).kind, ErrorKind::Incomplete, "{src:?}");
    }
}

#[test]
fn case_with_no_items() {
    let clause = case_clause("case x in esac");
    assert!(clause.items.is_empty(), "no items");
    assert_eq!(
        case_clause("case x\n\nin\n\nesac").items.len(),
        0,
        "newlines around in"
    );
}

#[test]
fn case_item_has_patterns_body_and_terminator() {
    let src = "case x in a|b) c; d;; (e) f;& esac";
    let clause = case_clause(src);
    assert_eq!(clause.items.len(), 2, "two items");
    let first = &clause.items[0];
    assert_eq!(first.patterns.len(), 2, "pattern list a|b");
    assert_eq!(
        first.terminator,
        Some(CaseTerminator::Break),
        ";; terminator"
    );
    assert_eq!(items(first.body.as_ref().expect("body")), 2, "body");
    assert_eq!(
        text(src, first.span),
        "a|b) c; d;;",
        "item span ends after ;;"
    );
    let second = &clause.items[1];
    assert_eq!(
        second.terminator,
        Some(CaseTerminator::FallThrough),
        ";& terminator"
    );
    assert_eq!(
        text(src, second.span),
        "(e) f;&",
        "item span starts at the open parenthesis"
    );
}

#[test]
fn case_subject_is_one_word() {
    let clause = case_clause("case \"$x y\" in esac");
    assert_eq!(clause.subject.parts.len(), 1, "quoted subject");
    assert_eq!(
        case_clause("case if in a) ;; esac").subject.span.start,
        5,
        "reserved word as subject"
    );
}

#[test]
fn last_case_item_needs_no_terminator() {
    let src = "case x in a) b\nesac";
    let clause = case_clause(src);
    assert_eq!(clause.items[0].terminator, None, "no terminator");
    assert_eq!(
        text(src, clause.items[0].span),
        "a) b",
        "span ends with the body"
    );
    assert_eq!(
        case_clause("case x in a) b; esac").items[0].terminator,
        None,
        "after ;"
    );
    assert_eq!(
        case_clause("case x in a) esac").items[0].terminator,
        None,
        "empty body"
    );
    assert_eq!(
        case_clause("case x in a) ;; b) esac").items.len(),
        2,
        "after a terminated item"
    );
}

#[test]
fn case_item_body_can_be_empty() {
    let clause = case_clause("case x in a) ;; (b) ;& c) esac");
    assert!(
        clause.items.iter().all(|i| i.body.is_none()),
        "no body in any item"
    );
    let item = &case_clause("case x in a) ;; esac").items[0];
    assert_eq!(
        item.terminator,
        Some(CaseTerminator::Break),
        "terminator with no body"
    );
}

#[test]
fn case_empty_item_span_ends_at_the_last_pattern() {
    let src = "case x in a|bc) esac";
    assert_eq!(
        text(src, case_clause(src).items[0].span),
        "a|bc",
        "span of an item with no body"
    );
}

#[test]
fn case_items_accept_newlines() {
    let src = "case x in\n a)\n b\n ;;\n\n c)\n d\n ;;\nesac";
    let clause = case_clause(src);
    assert_eq!(clause.items.len(), 2, "two items");
    assert_eq!(
        items(clause.items[0].body.as_ref().expect("body")),
        1,
        "body on its own line"
    );
}

#[test]
fn esac_is_a_pattern_after_an_open_parenthesis_or_a_bar() {
    let clause = case_clause("case x in (esac) ;; a|esac) ;; esac");
    assert_eq!(
        clause.items.len(),
        2,
        "XCU 2.10.2 rule 4: esac is a pattern here"
    );
    assert_eq!(clause.items[1].patterns.len(), 2, "second pattern list");
}

#[test]
fn reserved_words_are_plain_words_as_patterns() {
    let clause = case_clause("case x in if|then|{|!) ;; done) esac");
    assert_eq!(clause.items[0].patterns.len(), 4, "four patterns");
    assert_eq!(clause.items.len(), 2, "two items");
}

#[test]
fn case_item_body_ends_at_the_terminator_or_esac() {
    let clause = case_clause("case x in a) b && c; d & ;; e) f\nesac");
    assert_eq!(
        items(clause.items[0].body.as_ref().expect("body")),
        2,
        "first body"
    );
    assert_eq!(
        items(clause.items[1].body.as_ref().expect("body")),
        1,
        "second body"
    );
}

#[test]
fn case_errors() {
    assert_eq!(
        first_error("case x in a b) ;; esac").kind,
        ErrorKind::Unexpected,
        "two words"
    );
    assert_eq!(
        first_error("case x in a ;; esac").kind,
        ErrorKind::Unexpected,
        "no )"
    );
    assert_eq!(
        first_error("case x in ) ;; esac").kind,
        ErrorKind::Unexpected,
        "no pattern"
    );
    assert_eq!(
        first_error("case x in a|) ;; esac").kind,
        ErrorKind::Unexpected,
        "empty pattern"
    );
    assert_eq!(
        first_error("case x a) ;; esac").kind,
        ErrorKind::Unexpected,
        "no in"
    );
    assert_eq!(
        first_error("case in esac").kind,
        ErrorKind::Unexpected,
        "no subject"
    );
    assert_eq!(
        first_error("case x in a) b;; c esac").kind,
        ErrorKind::Unexpected,
        "no ) after c"
    );
    assert_eq!(
        first_error("case x in a) b done").kind,
        ErrorKind::Incomplete,
        "done is an argument"
    );
    assert_eq!(
        first_error("case x in a) b;; fi esac").kind,
        ErrorKind::Unexpected,
        "fi is a pattern, then no )"
    );
}

#[test]
fn open_case_clause_is_incomplete() {
    for src in [
        "case",
        "case x",
        "case x in",
        "case x in a",
        "case x in a|",
        "case x in a)",
        "case x in (",
        "case x in a) b",
        "case x in a) b;;",
        "case x in a) b;& ",
        "case x in\n",
        "case x in a) b\n",
    ] {
        assert_eq!(first_error(src).kind, ErrorKind::Incomplete, "{src:?}");
    }
}

#[test]
fn compound_commands_nest() {
    let src = "if a; then for x in 1 2; do while b; do case $x in 1) ( c; { d; } );; esac; done; done; fi";
    assert_eq!(
        text(src, compound(src).span),
        src,
        "the whole line is one command"
    );
}

#[test]
fn compound_commands_join_in_pipelines_and_lists() {
    let program = parse_ok("{ a; } | (b) && if c; then d; fi || ! while e; do f; done &");
    let and_or = &program.commands[0].items[0].and_or;
    assert_eq!(and_or.rest.len(), 2, "three pipelines");
    assert_eq!(
        and_or.first.commands.len(),
        2,
        "first pipeline has two commands"
    );
    assert!(and_or.rest[1].1.negated, "negated loop");
    assert!(program.commands[0].items[0].asynchronous, "background item");
}

#[test]
fn reserved_words_get_the_reserved_token_kind() {
    let kinds: Vec<&str> = tokens("if a; then b; fi")
        .into_iter()
        .filter(|(k, _)| *k == TokenKind::Reserved)
        .map(|(_, t)| t)
        .collect();
    assert_eq!(kinds, ["if", "then", "fi"], "reserved tokens");
    let case_kinds: Vec<&str> = tokens("case x in a) b;; esac")
        .into_iter()
        .filter(|(k, _)| *k == TokenKind::Reserved)
        .map(|(_, t)| t)
        .collect();
    assert_eq!(case_kinds, ["case", "in", "esac"], "case reserved tokens");
}

#[test]
fn do_group_words_after_a_newline_are_reserved() {
    let src = "while a\ndo\n b\ndone";
    let reserved = tokens(src)
        .into_iter()
        .filter(|(k, _)| *k == TokenKind::Reserved)
        .count();
    assert_eq!(reserved, 3, "while, do, done");
}
