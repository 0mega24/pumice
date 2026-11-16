use psh_syntax::{ErrorKind, SyntaxError, parse};

use crate::common::{assert_lossless, first_error, parse_ok, text};

/// The depth that the parser permits, in nested commands (`MAX_DEPTH` in the lexer).
const MAX_DEPTH: usize = 200;

/// A name and a function that nests a construct to a given depth.
type Form = (&'static str, fn(usize) -> String);

/// A name, the depth where the construct first fails, and the function that nests it.
type Limit = (&'static str, usize, fn(usize) -> String);

/// The errors of `src`, parsed on a thread with 2 MiB of stack like a default test thread.
fn errors_on_small_stack(src: String) -> Vec<SyntaxError> {
    std::thread::Builder::new()
        .stack_size(2 << 20)
        .spawn(move || parse(&src).errors)
        .expect("thread must start")
        .join()
        .expect("parsing must not overflow the stack")
}

#[test]
fn error_position_is_one_based_line_and_column() {
    let error = first_error("fi");
    assert_eq!(
        (error.offset, error.line, error.column),
        (0, 1, 1),
        "first byte"
    );
    let third = first_error("a\nb\n  fi");
    assert_eq!(
        (third.offset, third.line, third.column),
        (6, 3, 3),
        "third line"
    );
}

#[test]
fn error_column_counts_characters_not_bytes() {
    let error = first_error("a\n\n\u{e9};fi");
    assert_eq!(error.offset, 6, "byte offset: the e-acute has two bytes");
    assert_eq!(
        (error.line, error.column),
        (3, 3),
        "column counts the e-acute once"
    );
    let emoji = first_error("\u{1f600}\u{1f600} )");
    assert_eq!(emoji.column, 4, "four-byte characters count once");
}

#[test]
fn error_position_at_end_of_input_is_after_the_last_character() {
    let error = first_error("if \u{e9}");
    assert_eq!(error.kind, ErrorKind::Incomplete, "open if");
    assert_eq!(
        (error.offset, error.line, error.column),
        (5, 1, 5),
        "end of the line"
    );
    let after_newlines = first_error("if a\n\n");
    assert_eq!(
        (after_newlines.line, after_newlines.column),
        (3, 1),
        "end after the newlines"
    );
}

#[test]
fn unclosed_construct_error_points_at_its_start() {
    let error = first_error("echo \u{e9} 'abc");
    assert_eq!(error.kind, ErrorKind::Incomplete, "open quote");
    assert_eq!((error.line, error.column), (1, 8), "position of the quote");
}

#[test]
fn error_message_describes_what_was_found() {
    assert_eq!(
        first_error("cat >").message,
        "expected a file name, found end of input",
        "end"
    );
    assert_eq!(
        first_error("cat >\n").message,
        "expected a file name, found newline",
        "newline"
    );
    assert_eq!(
        first_error("( a ) b").message,
        "expected a newline or `;`, found `b`",
        "word after a compound command",
    );
}

#[test]
fn error_message_names_every_operator() {
    for operator in [
        "&&", "||", ";;", ";&", "<<-", "<<", ">>", "<&", ">&", "<>", ">|", "|", "&", ";", "<", ">",
        "(", ")",
    ] {
        let src = format!("cat > {operator}");
        assert_eq!(
            first_error(&src).message,
            format!("expected a file name, found `{operator}`"),
            "{src:?}",
        );
    }
}

#[test]
fn error_message_cuts_a_long_word_to_twenty_characters() {
    assert_eq!(
        first_error("f() abcdefghijklmnopqrstuvwxyz").message,
        "expected a compound command, found `abcdefghijklmnopqrst`",
        "twenty characters",
    );
    assert_eq!(
        first_error("f() abcdefghijklmnopqrs").message,
        "expected a compound command, found `abcdefghijklmnopqrs`",
        "nineteen characters stay whole",
    );
}

#[test]
fn error_message_for_a_word_ends_at_a_delimiter() {
    assert_eq!(
        first_error("f() ab;cd").message,
        "expected a compound command, found `ab`",
        "the word stops at ;",
    );
}

#[test]
fn input_that_can_continue_is_incomplete() {
    for src in [
        "if a", "while a", "until a", "for x", "case x", "{ a", "( a", "a &&", "a ||", "a |",
        "cat >", "cat <<", "f()", "echo 'a", "echo \"a", "echo $(a", "echo `a", "echo ${a", "!",
    ] {
        assert_eq!(first_error(src).kind, ErrorKind::Incomplete, "{src:?}");
    }
}

#[test]
fn input_that_can_not_be_completed_is_unexpected() {
    for src in [
        "fi", "done", "esac", "}", ")", ";;", "&&", "|", ";", "if a; fi", "( a ) b", "a ) b",
        "{ a; ) }",
    ] {
        assert_eq!(first_error(src).kind, ErrorKind::Unexpected, "{src:?}");
    }
}

#[test]
fn incomplete_error_ends_the_input() {
    let src = "if a; then\n  b\n";
    let parse = parse(src);
    assert_eq!(parse.errors.len(), 1, "one error");
    assert_eq!(parse.errors[0].kind, ErrorKind::Incomplete, "open if");
    assert!(parse.program.commands.is_empty(), "no complete command");
    assert_lossless(src, &parse.tokens);
}

#[test]
fn nesting_past_the_limit_is_too_deep_for_each_recursive_form() {
    let forms: [Form; 11] = [
        ("subshell", |n| "(".repeat(n) + "a" + &")".repeat(n)),
        ("brace group", |n| "{ ".repeat(n) + "a;" + &" }".repeat(n)),
        ("if", |n| "if ".repeat(n) + "a" + &"; then a; fi".repeat(n)),
        ("while", |n| {
            "while ".repeat(n) + "a" + &"; do a; done".repeat(n)
        }),
        ("for", |n| {
            "for x in a; do ".repeat(n) + "a;" + &" done".repeat(n)
        }),
        ("case", |n| {
            "case x in a) ".repeat(n) + "a" + &";; esac".repeat(n)
        }),
        ("command substitution", |n| {
            format!("echo {}a{}", "$(".repeat(n), ")".repeat(n))
        }),
        ("quoted command substitution", |n| {
            format!("echo {}a{}", "\"$(".repeat(n), ")\"".repeat(n))
        }),
        ("parameter word", |n| {
            format!("echo {}a{}", "${a:-".repeat(n), "}".repeat(n))
        }),
        ("quoted parameter word", |n| {
            format!("echo {}a{}", "\"${a:-".repeat(n), "}\"".repeat(n))
        }),
        ("function body", |n| {
            "f() ( ".repeat(n) + "a" + &" )".repeat(n)
        }),
    ];
    for (name, make) in forms {
        let errors = errors_on_small_stack(make(MAX_DEPTH + 100));
        assert!(
            errors.iter().any(|e| e.kind == ErrorKind::TooDeep),
            "{name} nested {} deep must give TooDeep, got {errors:?}",
            MAX_DEPTH + 100,
        );
    }
}

#[test]
fn nesting_at_the_limit_is_accepted_and_one_more_level_is_not() {
    let forms: [Limit; 6] = [
        ("subshell", MAX_DEPTH, |n| {
            "(".repeat(n) + "a" + &")".repeat(n)
        }),
        ("brace group", MAX_DEPTH, |n| {
            "{ ".repeat(n) + "a;" + &" }".repeat(n)
        }),
        ("if", MAX_DEPTH, |n| {
            "if ".repeat(n) + "a" + &"; then a; fi".repeat(n)
        }),
        ("command substitution", MAX_DEPTH / 2, |n| {
            format!("echo {}a{}", "$(".repeat(n), ")".repeat(n))
        }),
        ("parameter word", MAX_DEPTH, |n| {
            format!("echo {}a{}", "${a:-".repeat(n), "}".repeat(n))
        }),
        ("function body", MAX_DEPTH / 2, |n| {
            "f() ( ".repeat(n) + "a" + &" )".repeat(n)
        }),
    ];
    for (name, first_too_deep, make) in forms {
        let fits = errors_on_small_stack(make(first_too_deep - 1));
        assert!(
            fits.is_empty(),
            "{name} at {} levels must parse, got {fits:?}",
            first_too_deep - 1
        );
        let over = errors_on_small_stack(make(first_too_deep));
        assert_eq!(
            over.first().map(|e| e.kind),
            Some(ErrorKind::TooDeep),
            "{name} at {first_too_deep} levels",
        );
    }
}

#[test]
fn too_deep_error_points_at_the_construct_that_is_too_deep() {
    let src = "(".repeat(MAX_DEPTH) + "a" + &")".repeat(MAX_DEPTH);
    let errors = errors_on_small_stack(src);
    assert_eq!(errors.len(), 1, "one error");
    assert_eq!(errors[0].message, "nesting too deep", "message");
    assert_eq!(
        errors[0].offset, MAX_DEPTH,
        "offset of the innermost command"
    );
}

#[test]
fn too_deep_input_is_skipped_and_the_next_line_parses() {
    let src = "(".repeat(300) + "a" + &")".repeat(300) + "\necho ok\n";
    let parse = parse(&src);
    assert_lossless(&src, &parse.tokens);
    assert_eq!(
        parse.errors.len(),
        1,
        "one TooDeep error, got {:?}",
        parse.errors
    );
    assert_eq!(parse.errors[0].kind, ErrorKind::TooDeep, "kind");
    assert_eq!(
        parse.program.commands.len(),
        1,
        "the next line is a command"
    );
}

#[test]
fn backquote_inside_backquote_counts_toward_the_limit() {
    let src = format!(
        "echo `{}a{}`",
        "$(".repeat(MAX_DEPTH),
        ")".repeat(MAX_DEPTH)
    );
    let errors = errors_on_small_stack(src);
    assert!(
        errors.iter().any(|e| e.kind == ErrorKind::TooDeep),
        "got {errors:?}"
    );
}

#[test]
fn error_does_not_remove_the_commands_before_or_after_it() {
    let src = "echo a\nfi\necho b\n";
    let parse = parse(src);
    assert_lossless(src, &parse.tokens);
    assert_eq!(parse.errors.len(), 1, "one error");
    assert_eq!(parse.errors[0].line, 2, "error on line 2");
    let commands: Vec<&str> = parse
        .program
        .commands
        .iter()
        .map(|c| text(src, c.span))
        .collect();
    assert_eq!(commands, ["echo a", "echo b"], "commands of lines 1 and 3");
}

#[test]
fn recovery_drops_the_whole_bad_command_line() {
    let src = "a; fi; b\nc\n";
    let parse = parse(src);
    assert_eq!(parse.errors.len(), 1, "one error");
    let commands: Vec<&str> = parse
        .program
        .commands
        .iter()
        .map(|c| text(src, c.span))
        .collect();
    assert_eq!(
        commands,
        ["c"],
        "a and b are skipped with the rest of the line"
    );
    assert_lossless(src, &parse.tokens);
}

#[test]
fn recovery_reports_one_error_per_bad_line() {
    let src = "fi\ndone\n)\necho ok\n";
    let parse = parse(src);
    let lines: Vec<usize> = parse.errors.iter().map(|e| e.line).collect();
    assert_eq!(
        lines,
        [1, 2, 3],
        "an error for each bad line, in source order"
    );
    assert_eq!(parse.program.commands.len(), 1, "the good line parses");
}

#[test]
fn recovery_skips_quotes_and_operators_without_new_errors() {
    let src = "fi 'a\nb' && ( ; | > x\necho ok\n";
    let parse = parse(src);
    assert_eq!(
        parse.errors.len(),
        1,
        "no error from the skipped text: {:?}",
        parse.errors
    );
    assert_eq!(parse.errors[0].kind, ErrorKind::Unexpected, "kind");
    let commands: Vec<&str> = parse
        .program
        .commands
        .iter()
        .map(|c| text(src, c.span))
        .collect();
    assert_eq!(commands, ["echo ok"], "the quote ends on the second line");
    assert_lossless(src, &parse.tokens);
}

#[test]
fn recovery_skips_an_unclosed_quote_to_the_end_of_input() {
    let src = "fi 'unterminated";
    let parse = parse(src);
    assert_eq!(parse.errors.len(), 1, "only the first error is kept");
    assert_eq!(
        parse.errors[0].kind,
        ErrorKind::Unexpected,
        "the first error is not Incomplete"
    );
    assert_lossless(src, &parse.tokens);
}

#[test]
fn recovery_skips_unclosed_substitutions_and_continues_on_the_next_line() {
    let src = "fi $(a\necho ok\n";
    let parse = parse(src);
    assert_lossless(src, &parse.tokens);
    assert_eq!(parse.errors.len(), 1, "one error");
    assert_eq!(parse.errors[0].kind, ErrorKind::Unexpected, "kind");
}

#[test]
fn recovery_at_end_of_input_without_a_newline_ends() {
    let src = "a\nfi";
    let parse = parse(src);
    assert_eq!(parse.errors.len(), 1, "one error");
    assert_eq!(parse.program.commands.len(), 1, "line 1 only");
    assert_lossless(src, &parse.tokens);
}

#[test]
fn recovery_after_errors_in_nested_constructs_resets_the_depth() {
    let src = "( ( )\n".repeat(MAX_DEPTH) + "echo ok\n";
    let parse = parse(&src);
    assert_eq!(
        parse.errors.len(),
        MAX_DEPTH,
        "one error per bad line, none TooDeep"
    );
    assert!(
        parse.errors.iter().all(|e| e.kind == ErrorKind::Unexpected),
        "all Unexpected"
    );
    assert_eq!(parse.program.commands.len(), 1, "the last line parses");
    assert_lossless(&src, &parse.tokens);
}

#[test]
fn recovery_keeps_comments_and_blank_lines_as_tokens() {
    let src = "fi # c\n\n# d\necho ok\n";
    let parse = parse(src);
    assert_lossless(src, &parse.tokens);
    assert_eq!(parse.program.commands.len(), 1, "echo ok parses");
}

#[test]
fn valid_input_has_no_error() {
    assert!(
        parse_ok("if a; then b; fi\nwhile c; do d; done\n")
            .commands
            .len()
            == 2,
        "two commands"
    );
}
