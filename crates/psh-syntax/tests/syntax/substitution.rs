use psh_syntax::{Command, ErrorKind, Program, SimpleItem, TokenKind, Word, WordPart};

use crate::common::{first_error, parse_ok, text, tokens};

/// The text of `src` after its `echo ` prefix.
fn argument(src: &str) -> &str {
    src.get(5..).expect("source starts with `echo `")
}

/// The parts of the second word of the first command of `src`.
fn arg_parts(src: &str) -> Vec<WordPart> {
    let program = parse_ok(src);
    let list = program.commands.into_iter().next().expect("one command");
    let item = list.items.into_iter().next().expect("one item");
    let Command::Simple(simple) = item
        .and_or
        .first
        .commands
        .into_iter()
        .next()
        .expect("one command")
    else {
        panic!("{src:?} must be a simple command");
    };
    let word: Word = simple
        .items
        .into_iter()
        .filter_map(|i| match i {
            SimpleItem::Word(w) => Some(w),
            SimpleItem::Assignment(_) | SimpleItem::Redirect(_) => None,
        })
        .nth(1)
        .expect("an argument");
    word.parts
}

/// The program of the one command substitution that is the argument in `src`.
fn substitution(src: &str) -> Program {
    match arg_parts(src).into_iter().next() {
        Some(WordPart::CommandSubstitution(_, program)) => program,
        other => panic!("{src:?} must start with a command substitution, got {other:?}"),
    }
}

/// The program of the one backquoted substitution that is the argument in `src`.
fn backquoted(src: &str) -> (String, Program) {
    match arg_parts(src).into_iter().next() {
        Some(WordPart::Backquoted(b)) => (b.text, b.program),
        other => panic!("{src:?} must start with a backquoted substitution, got {other:?}"),
    }
}

#[test]
fn command_substitution_holds_a_nested_program() {
    let src = "echo $(a; b)";
    let parts = arg_parts(src);
    let [WordPart::CommandSubstitution(span, program)] = &parts[..] else {
        panic!("one command substitution: {parts:?}");
    };
    assert_eq!(text(src, *span), "$(a; b)", "span of the substitution");
    assert_eq!(program.commands.len(), 1, "one list `a; b`: {program:?}");
    assert_eq!(
        program.commands[0].items.len(),
        2,
        "two items in the list: {program:?}"
    );
}

#[test]
fn command_substitution_tokens_mark_both_delimiters() {
    assert_eq!(
        tokens("echo $(a)")[2..],
        [
            (TokenKind::CommandSubstitution, "$("),
            (TokenKind::Word, "a"),
            (TokenKind::CommandSubstitution, ")"),
        ],
        "tokens of a command substitution",
    );
}

#[test]
fn command_substitution_spans_newlines_and_comments() {
    let program = substitution("echo $(a # ) not the end\n\nb\n)");
    assert_eq!(
        program.commands.len(),
        2,
        "two commands, comment skipped: {program:?}"
    );
}

#[test]
fn command_substitution_can_be_empty() {
    assert!(
        substitution("echo $()").commands.is_empty(),
        "no command in `$()`"
    );
}

#[test]
fn command_substitution_keeps_case_item_parentheses() {
    let program = substitution("echo $(case x in x) a;; (y) b;; esac)");
    assert_eq!(program.commands.len(), 1, "one case command: {program:?}");
}

#[test]
fn command_substitution_ignores_parentheses_in_quotes() {
    let src = "echo $(a ')' \")\" \\) '\"')";
    assert_eq!(
        substitution(src).commands.len(),
        1,
        "quoted `)` does not close"
    );
}

#[test]
fn command_substitutions_nest() {
    let src = "echo $(a $(b $(c)) \"$(d)\")";
    let parts = arg_parts(src);
    let [WordPart::CommandSubstitution(span, _)] = &parts[..] else {
        panic!("one command substitution: {parts:?}");
    };
    assert_eq!(
        text(src, *span),
        argument(src),
        "the outer one reaches the last parenthesis"
    );
}

#[test]
fn command_substitution_inside_double_quotes_is_a_part() {
    let parts = arg_parts("echo \"a$(b)\"");
    let [WordPart::DoubleQuoted(_, inner)] = &parts[..] else {
        panic!("one double-quoted part: {parts:?}");
    };
    assert!(
        matches!(
            &inner[..],
            [WordPart::Literal(..), WordPart::CommandSubstitution(..)]
        ),
        "{inner:?}",
    );
}

#[test]
fn open_command_substitution_is_incomplete() {
    for src in [
        "echo $(a",
        "echo $(a;",
        "echo $(a\n",
        "echo $(case x in x) a;;",
    ] {
        assert_eq!(first_error(src).kind, ErrorKind::Incomplete, "{src:?}");
    }
}

#[test]
fn command_substitution_with_a_stray_token_is_unexpected() {
    let error = first_error("echo $(a ;; b)");
    assert_eq!(error.kind, ErrorKind::Unexpected, "`;;` outside `case`");
    assert_eq!(error.offset, 9, "the error points at `;;`");
}

#[test]
fn backquote_text_unescapes_only_dollar_backquote_and_backslash() {
    let (text, _) = backquoted(r"echo `a \$b \\ \a \'`");
    assert_eq!(text, r"a $b \ \a \'", "text after backslash removal");
}

#[test]
fn backquote_holds_the_program_of_its_text() {
    let src = "echo `a; b`";
    let parts = arg_parts(src);
    let [WordPart::Backquoted(b)] = &parts[..] else {
        panic!("one backquoted part: {parts:?}");
    };
    assert_eq!(text(src, b.span), "`a; b`", "span of the substitution");
    assert_eq!(b.text, "a; b", "text of the substitution");
    assert_eq!(
        b.program.commands[0].items.len(),
        2,
        "two items: {:?}",
        b.program
    );
    assert_eq!(
        tokens(src)[2],
        (TokenKind::Backquoted, "`a; b`"),
        "one token"
    );
}

#[test]
fn backquotes_nest_with_escapes() {
    let (text, program) = backquoted(r"echo `a \`b \\\`c\\\` \``");
    assert_eq!(text, r"a `b \`c\` `", "one level of escapes removed");
    let Command::Simple(simple) = &program.commands[0].items[0].and_or.first.commands[0] else {
        panic!("simple command");
    };
    assert!(
        simple.items.iter().any(|i| matches!(i,
            SimpleItem::Word(w) if matches!(&w.parts[..], [WordPart::Backquoted(_)]))),
        "the inner backquote is a part of its own: {simple:?}",
    );
}

#[test]
fn backquote_inside_double_quotes_unescapes_the_double_quote_too() {
    // yash: "`echo \"a b\"`" runs `echo "a b"`.
    let parts = arg_parts("echo \"`echo \\\"a b\\\"`\"");
    let [WordPart::DoubleQuoted(_, inner)] = &parts[..] else {
        panic!("one double-quoted part: {parts:?}");
    };
    assert!(
        matches!(&inner[..], [WordPart::Backquoted(b)] if b.text == "echo \"a b\""),
        "{inner:?}",
    );
}

#[test]
fn backquote_outside_double_quotes_keeps_backslash_before_double_quote() {
    let (text, _) = backquoted("echo `echo \\\"a\\\"`");
    assert_eq!(text, "echo \\\"a\\\"", "the backslashes stay");
}

#[test]
fn backquote_stops_at_the_first_unescaped_backquote() {
    let src = "echo `a '` b";
    let error = first_error(src);
    assert_eq!(
        error.kind,
        ErrorKind::Unexpected,
        "the quote opens inside the backquote text"
    );
}

#[test]
fn backquote_error_has_the_source_offset() {
    let src = "echo `a \\$b ;; c`";
    let error = first_error(src);
    assert_eq!(error.kind, ErrorKind::Unexpected, "`;;` outside `case`");
    assert_eq!(
        error.offset,
        src.find(";;").expect("has `;;`"),
        "offset in the source"
    );
}

#[test]
fn backquote_error_after_an_unescape_has_the_source_offset() {
    let src = r"echo `a \`b\` ;;`";
    let error = first_error(src);
    assert_eq!(
        error.offset,
        src.find(";;").expect("has `;;`"),
        "offset after an escaped backquote"
    );
}

#[test]
fn open_backquote_is_incomplete() {
    let error = first_error("echo `a");
    assert_eq!(error.kind, ErrorKind::Incomplete, "open backquote");
    assert_eq!(error.offset, 5, "the error points at the opening backquote");
}

#[test]
fn open_construct_inside_backquote_is_unexpected() {
    for src in [
        "echo `a 'b`",
        "echo `a $(b`",
        "echo `a \"b`",
        "echo `if a; then b`",
    ] {
        assert_eq!(first_error(src).kind, ErrorKind::Unexpected, "{src:?}");
    }
}

#[test]
fn arithmetic_keeps_its_text() {
    let src = "echo $((1 + (2 * 3)))";
    let parts = arg_parts(src);
    assert!(
        matches!(&parts[..], [WordPart::Arithmetic(s, t)]
            if t == "1 + (2 * 3)" && text(src, *s) == argument(src)),
        "{parts:?}",
    );
    assert_eq!(
        tokens(src)[2],
        (TokenKind::Arithmetic, argument(src)),
        "one token"
    );
}

#[test]
fn arithmetic_can_be_empty() {
    let parts = arg_parts("echo $(())");
    assert!(
        matches!(&parts[..], [WordPart::Arithmetic(_, t)] if t.is_empty()),
        "{parts:?}"
    );
}

#[test]
fn arithmetic_text_has_no_line_continuations() {
    let src = "echo $((1+\\\n2))";
    let parts = arg_parts(src);
    assert!(
        matches!(&parts[..], [WordPart::Arithmetic(_, t)] if t == "1+2"),
        "{parts:?}"
    );
    assert!(
        tokens(src)
            .iter()
            .any(|t| t.0 == TokenKind::LineContinuation),
        "the continuation is its own token",
    );
}

#[test]
fn arithmetic_text_has_no_continuation_inside_the_opening() {
    let parts = arg_parts("echo $(\\\n(1))");
    assert!(
        matches!(&parts[..], [WordPart::Arithmetic(_, t)] if t == "1"),
        "{parts:?}"
    );
}

#[test]
fn double_open_parenthesis_that_does_not_close_together_is_a_substitution() {
    // XCU 2.6.3: `$((a) | b)` starts with a subshell.
    let program = substitution("echo $((a) | b)");
    assert_eq!(
        program.commands[0].items[0].and_or.first.commands.len(),
        2,
        "a pipeline"
    );
    let subshells = substitution("echo $((a); (b))");
    assert_eq!(
        subshells.commands[0].items.len(),
        2,
        "a list of two subshells: {subshells:?}"
    );
}

#[test]
fn arithmetic_inside_double_quotes_is_a_part() {
    let parts = arg_parts("echo \"$((1))\"");
    let [WordPart::DoubleQuoted(_, inner)] = &parts[..] else {
        panic!("one double-quoted part: {parts:?}");
    };
    assert!(
        matches!(&inner[..], [WordPart::Arithmetic(_, t)] if t == "1"),
        "{inner:?}"
    );
}

#[test]
fn open_arithmetic_is_incomplete() {
    for src in ["echo $((1", "echo $((1)", "echo $((1) ", "echo $(("] {
        assert_eq!(first_error(src).kind, ErrorKind::Incomplete, "{src:?}");
    }
}

#[test]
fn command_substitution_program_spans_its_commands() {
    let src = "echo $( a; b)";
    let program = substitution(src);
    assert_eq!(
        text(src, program.span),
        "a; b",
        "span of the nested program"
    );
}

#[test]
fn backquote_error_at_the_end_of_its_text_points_at_the_closing_backquote() {
    let src = "echo `a &&`";
    let error = first_error(src);
    assert_eq!(
        error.kind,
        ErrorKind::Unexpected,
        "the text ends after `&&`"
    );
    assert_eq!(
        error.offset,
        src.len() - 1,
        "offset of the closing backquote"
    );
}

#[test]
fn backquote_nesting_counts_toward_the_depth_limit() {
    let src = format!(
        "echo {}`echo $(a)`{}",
        "$(echo ".repeat(98),
        ")".repeat(98)
    );
    assert_eq!(
        first_error(&src).kind,
        ErrorKind::TooDeep,
        "depth of the text inside the backquote"
    );
}

#[test]
fn double_open_parenthesis_with_a_nested_group_is_checked_at_its_own_level() {
    // `$(( (b)) )` is a subshell in a subshell, because the first `))` pair closes a nested group.
    let program = substitution("echo $(( (b)) )");
    assert_eq!(program.commands.len(), 1, "one command: {program:?}");
}
