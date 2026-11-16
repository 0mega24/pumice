use psh_syntax::{
    AndOrOp, Command, CompoundKind, ErrorKind, Pipeline, SimpleItem, TokenKind, WordPart, parse,
    parse_next,
};

use crate::common::{assert_lossless, first_error, parse_ok, text, tokens};

/// The pipeline of the only and-or list of the only command of `src`.
fn only_pipeline(src: &str) -> Pipeline {
    let program = parse_ok(src);
    assert_eq!(
        program.commands.len(),
        1,
        "{src:?} has one complete command"
    );
    let list = &program.commands[0];
    assert_eq!(list.items.len(), 1, "{src:?} has one and-or list");
    assert!(
        list.items[0].and_or.rest.is_empty(),
        "{src:?} has no && or ||"
    );
    list.items[0].and_or.first.clone()
}

#[test]
fn program_has_one_command_per_line() {
    let src = "a\n\nb\n";
    let program = parse_ok(src);
    assert_eq!(
        program.commands.len(),
        2,
        "two lines make two complete commands"
    );
    assert_eq!(
        text(src, program.commands[0].span),
        "a",
        "first command span"
    );
    assert_eq!(
        text(src, program.commands[1].span),
        "b",
        "second command span"
    );
    assert_eq!(
        text(src, program.span),
        "a\n\nb",
        "program span covers its commands"
    );
}

#[test]
fn program_of_only_blanks_and_comments_has_no_command() {
    let src = "\n  # note\n\n";
    let program = parse_ok(src);
    assert!(program.commands.is_empty(), "no command in {src:?}");
    assert_eq!(
        program.span.start, 0,
        "an empty program span starts at the input start"
    );
    assert_eq!(program.span.end, 0, "an empty program span is empty");
}

#[test]
fn complete_command_ends_at_end_of_input_without_newline() {
    let program = parse_ok("a; b");
    assert_eq!(program.commands.len(), 1, "one complete command");
    assert_eq!(program.commands[0].items.len(), 2, "two and-or lists");
}

#[test]
fn list_items_have_separators_in_their_span() {
    let src = "a; b & c";
    let list = &parse_ok(src).commands[0];
    assert_eq!(list.items.len(), 3, "three and-or lists");
    assert_eq!(text(src, list.items[0].span), "a;", "item with ;");
    assert_eq!(text(src, list.items[1].span), "b &", "item with &");
    assert_eq!(
        text(src, list.items[2].span),
        "c",
        "last item has no separator"
    );
    assert_eq!(text(src, list.span), "a; b & c", "list span");
}

#[test]
fn ampersand_makes_an_item_asynchronous() {
    let list = &parse_ok("a & b; c").commands[0];
    let flags: Vec<bool> = list.items.iter().map(|i| i.asynchronous).collect();
    assert_eq!(
        flags,
        [true, false, false],
        "only the item before & is asynchronous"
    );
}

#[test]
fn trailing_separator_ends_the_list() {
    let list = &parse_ok("a;\n").commands[0];
    assert_eq!(list.items.len(), 1, "a trailing ; adds no item");
    let background = &parse_ok("a &\n").commands[0];
    assert!(
        background.items[0].asynchronous,
        "trailing & marks the item"
    );
}

#[test]
fn and_or_keeps_operators_in_order() {
    let src = "a && b || c";
    let and_or = &parse_ok(src).commands[0].items[0].and_or;
    let ops: Vec<AndOrOp> = and_or.rest.iter().map(|(op, _)| *op).collect();
    assert_eq!(
        ops,
        [AndOrOp::And, AndOrOp::Or],
        "operators in source order"
    );
    assert_eq!(text(src, and_or.first.span), "a", "first pipeline");
    assert_eq!(text(src, and_or.rest[1].1.span), "c", "last pipeline");
    assert_eq!(text(src, and_or.span), src, "and-or span");
}

#[test]
fn and_or_operator_can_be_followed_by_newlines() {
    let and_or = &parse_ok("a &&\n\n# note\nb ||\nc").commands[0].items[0].and_or;
    assert_eq!(
        and_or.rest.len(),
        2,
        "newlines after && and || join the lines"
    );
}

#[test]
fn and_or_operator_can_not_follow_a_newline() {
    let parse = parse("a\n&& b");
    assert_eq!(
        parse.errors[0].kind,
        ErrorKind::Unexpected,
        "&& at a line start"
    );
    assert_eq!(parse.errors[0].line, 2, "error is on line 2");
}

#[test]
fn pipeline_joins_commands_with_pipes() {
    let src = "a | b |\n c";
    let pipeline = only_pipeline(src);
    assert_eq!(pipeline.commands.len(), 3, "three commands");
    assert!(!pipeline.negated, "no !");
    assert_eq!(text(src, pipeline.span), src, "pipeline span");
}

#[test]
fn bang_negates_the_pipeline() {
    let src = "! a | b";
    let pipeline = only_pipeline(src);
    assert!(pipeline.negated, "! negates");
    assert_eq!(pipeline.commands.len(), 2, "the commands follow the !");
    assert_eq!(text(src, pipeline.span), src, "pipeline span starts at !");
}

#[test]
fn bang_applies_to_each_pipeline_of_an_and_or() {
    let and_or = &parse_ok("! a && b || ! c").commands[0].items[0].and_or;
    assert!(and_or.first.negated, "first pipeline is negated");
    assert!(!and_or.rest[0].1.negated, "second is not");
    assert!(and_or.rest[1].1.negated, "third is negated");
}

#[test]
fn bang_inside_a_word_is_not_reserved() {
    let pipeline = only_pipeline("!a");
    assert!(!pipeline.negated, "!a is a word");
    assert_eq!(
        tokens("!a ! b"),
        [
            (TokenKind::Word, "!a"),
            (TokenKind::Blank, " "),
            (TokenKind::Word, "!"),
            (TokenKind::Blank, " "),
            (TokenKind::Word, "b"),
        ],
        "! after a command name is a word",
    );
}

#[test]
fn two_bangs_are_an_error() {
    assert_eq!(
        first_error("! ! a").kind,
        ErrorKind::Unexpected,
        "second ! is not a command"
    );
}

#[test]
fn pipe_needs_a_command_on_each_side() {
    assert_eq!(first_error("| a").kind, ErrorKind::Unexpected, "leading |");
    assert_eq!(
        first_error("a | | b").kind,
        ErrorKind::Unexpected,
        "double |"
    );
    assert_eq!(
        first_error("a | ; b").kind,
        ErrorKind::Unexpected,
        "| then ;"
    );
}

#[test]
fn separators_need_a_command_before_them() {
    assert_eq!(first_error(";").kind, ErrorKind::Unexpected, "lone ;");
    assert_eq!(
        first_error("a ;; b").kind,
        ErrorKind::Unexpected,
        ";; outside case"
    );
    assert_eq!(
        first_error("a;& b").kind,
        ErrorKind::Unexpected,
        ";& outside case"
    );
    assert_eq!(
        first_error("a & & b").kind,
        ErrorKind::Unexpected,
        "double &"
    );
    assert_eq!(
        first_error("&& a").kind,
        ErrorKind::Unexpected,
        "leading &&"
    );
}

#[test]
fn a_command_after_a_separator_on_the_same_line_belongs_to_the_same_list() {
    let program = parse_ok("a; b; c\nd");
    assert_eq!(program.commands[0].items.len(), 3, "three items on line 1");
    assert_eq!(program.commands[1].items.len(), 1, "one item on line 2");
}

#[test]
fn comment_starts_only_at_a_token_start() {
    assert_eq!(
        tokens("a#b #c\n"),
        [
            (TokenKind::Word, "a#b"),
            (TokenKind::Blank, " "),
            (TokenKind::Comment, "#c"),
            (TokenKind::Newline, "\n"),
        ],
        "# inside a word is literal",
    );
    assert_eq!(
        tokens("a;#c")[2],
        (TokenKind::Comment, "#c"),
        "# right after an operator starts a comment",
    );
}

#[test]
fn comment_hides_operators_and_quotes() {
    let program = parse_ok("a # ; ' && (\nb");
    assert_eq!(program.commands.len(), 2, "the comment ends at the newline");
}

#[test]
fn comment_ends_before_the_newline() {
    let src = "# c\n";
    assert_eq!(
        tokens(src),
        [(TokenKind::Comment, "# c"), (TokenKind::Newline, "\n")],
        "newline is its own token",
    );
}

#[test]
fn operators_use_the_longest_match() {
    assert_eq!(
        tokens("a&&b||c;;"),
        [
            (TokenKind::Word, "a"),
            (TokenKind::Operator, "&&"),
            (TokenKind::Word, "b"),
            (TokenKind::Operator, "||"),
            (TokenKind::Word, "c"),
            (TokenKind::Operator, ";;"),
        ],
        "&& and || and ;; are one token each",
    );
    assert_eq!(
        tokens("a&&&b")[1..],
        [
            (TokenKind::Operator, "&&"),
            (TokenKind::Operator, "&"),
            (TokenKind::Word, "b"),
        ],
        "&&& is && then &",
    );
}

#[test]
fn pipe_greater_lexes_as_pipe_then_greater() {
    assert_eq!(
        tokens("a |> b")[2..4],
        [(TokenKind::Operator, "|"), (TokenKind::Operator, ">")],
        "|> is two operators (decision 0004)",
    );
}

#[test]
fn line_continuation_joins_the_characters_of_an_operator() {
    let src = "a &\\\n& b";
    assert_eq!(
        tokens(src)[2..5],
        [
            (TokenKind::Operator, "&"),
            (TokenKind::LineContinuation, "\\\n"),
            (TokenKind::Operator, "&"),
        ],
        "an operator split by a continuation",
    );
    let and_or = &parse_ok(src).commands[0].items[0].and_or;
    assert_eq!(
        and_or.rest[0].0,
        AndOrOp::And,
        "the pieces are one && operator"
    );
}

#[test]
fn line_continuation_does_not_end_the_line() {
    let program = parse_ok("a \\\n b\nc");
    assert_eq!(program.commands.len(), 2, "continuation joins a and b");
}

#[test]
fn backslash_at_the_end_of_a_comment_is_not_a_continuation() {
    let src = "# x\\\ny";
    assert_eq!(
        tokens(src),
        [
            (TokenKind::Comment, "# x\\"),
            (TokenKind::Newline, "\n"),
            (TokenKind::Word, "y"),
        ],
        "XCU 2.3: the comment runs to the newline",
    );
}

#[test]
fn many_commands_in_a_row_do_not_reach_the_depth_limit() {
    let lines = "echo a\n".repeat(1000);
    assert_eq!(parse_ok(&lines).commands.len(), 1000, "1000 lines");
    let one_line = "echo a;".repeat(1000);
    assert_eq!(
        parse_ok(&one_line).commands[0].items.len(),
        1000,
        "1000 items"
    );
    let piped = "a | ".repeat(500) + "b";
    assert_eq!(
        only_pipeline(&piped).commands.len(),
        501,
        "501 piped commands"
    );
    let and_ors = "a && ".repeat(500) + "b";
    assert_eq!(
        parse_ok(&and_ors).commands[0].items[0].and_or.rest.len(),
        500,
        "500 &&"
    );
}

#[test]
fn incomplete_list_forms_end_in_incomplete() {
    for src in ["a &&", "a ||", "a |", "a &&\n", "a |\n\n", "!", "a && !"] {
        assert_eq!(first_error(src).kind, ErrorKind::Incomplete, "{src:?}");
    }
}

#[test]
fn parse_next_gives_one_command_at_a_time() {
    let src = "a\nb c\n";
    let first = parse_next(src, 0);
    assert_eq!(first.end, 2, "end is after the newline");
    assert_eq!(
        text(src, first.command.as_ref().expect("command a").span),
        "a",
        "first span"
    );
    let second = parse_next(src, first.end);
    assert_eq!(second.end, 6, "end of second command");
    let command = second.command.expect("command b c");
    assert_eq!(
        command.span.start, 2,
        "spans are offsets into the whole source"
    );
    let last = parse_next(src, second.end);
    assert!(last.command.is_none(), "no command at the end");
    assert_eq!(last.end, src.len(), "end stays at the end of input");
    assert!(last.errors.is_empty(), "no error at the end of input");
}

#[test]
fn parse_next_skips_blank_lines_and_comments_before_the_command() {
    let src = "\n# c\n\nb\n";
    let next = parse_next(src, 0);
    assert_eq!(
        next.command.expect("command b").span.start,
        6,
        "command starts at b"
    );
    assert_eq!(next.end, src.len(), "end after the newline");
    assert_eq!(
        next.tokens.first().map(|t| t.span.start),
        Some(0),
        "tokens start at the offset"
    );
}

#[test]
fn parse_next_tokens_cover_the_range_from_the_offset_to_end() {
    let src = "a\nb  c # x\nd\n";
    let next = parse_next(src, 2);
    assert_eq!(next.end, 11, "end after the second line");
    assert_eq!(
        next.tokens.first().map(|t| t.span.start),
        Some(2),
        "first token at the offset"
    );
    assert_eq!(
        next.tokens.last().map(|t| t.span.end),
        Some(11),
        "last token at end"
    );
    let mut pos = 2;
    for token in &next.tokens {
        assert_eq!(token.span.start, pos, "no gap before {token:?}");
        pos = token.span.end;
    }
}

#[test]
fn parse_next_reports_an_error_and_goes_past_the_line() {
    let src = "fi x\necho ok\n";
    let next = parse_next(src, 0);
    assert!(next.command.is_none(), "no command after an error");
    assert_eq!(next.errors.len(), 1, "one error");
    assert_eq!(next.end, 5, "end after the bad line");
    let after = parse_next(src, next.end);
    assert!(
        after.command.is_some(),
        "the next call continues after the error"
    );
}

#[test]
fn parse_next_clamps_an_offset_past_the_end() {
    let next = parse_next("a", 99);
    assert!(next.command.is_none(), "no command past the end");
    assert_eq!(next.end, 1, "end is the source length");
}

#[test]
fn parse_next_loop_gives_the_same_result_as_parse() {
    let src = "a\n\n# c\nfi x\nb && c &\nif x; then y; fi\n\nd; e\nfor\n";
    let whole = parse(src);
    let mut commands = Vec::new();
    let mut tokens = Vec::new();
    let mut errors = Vec::new();
    let mut offset = 0;
    while offset < src.len() {
        let next = parse_next(src, offset);
        assert!(next.end > offset, "each call makes progress at {offset}");
        commands.extend(next.command);
        tokens.extend(next.tokens);
        errors.extend(next.errors);
        offset = next.end;
    }
    assert_eq!(commands, whole.program.commands, "same commands");
    assert_eq!(tokens, whole.tokens, "same tokens");
    assert_eq!(errors, whole.errors, "same errors");
    assert_lossless(src, &tokens);
}

#[test]
fn simple_commands_stay_simple_in_a_pipeline() {
    let pipeline = only_pipeline("a | b");
    assert!(
        pipeline
            .commands
            .iter()
            .all(|c| matches!(c, Command::Simple(_))),
        "both commands are simple",
    );
}

#[test]
fn item_span_stops_before_the_blanks_that_follow_it() {
    let src = "( a ; b   )";
    let program = parse_ok(src);
    let Command::Compound(command) = &program.commands[0].items[0].and_or.first.commands[0] else {
        panic!("subshell");
    };
    let CompoundKind::Subshell(list) = &command.kind else {
        panic!("subshell")
    };
    assert_eq!(
        text(src, list.items[0].span),
        "a ;",
        "item with a separator"
    );
    assert_eq!(
        text(src, list.items[1].span),
        "b",
        "last item before the parenthesis"
    );
    assert_eq!(text(src, list.span), "a ; b", "list span");
}

#[test]
fn nested_program_item_spans_exclude_blanks_before_the_parenthesis() {
    let src = "echo $( a; b  )";
    let program = parse_ok(src);
    let Command::Simple(command) = &program.commands[0].items[0].and_or.first.commands[0] else {
        panic!("simple command");
    };
    let SimpleItem::Word(word) = &command.items[1] else {
        panic!("word")
    };
    let WordPart::CommandSubstitution(_, inner) = &word.parts[0] else {
        panic!("command substitution");
    };
    assert_eq!(
        text(src, inner.commands[0].items[1].span),
        "b",
        "last item span"
    );
    assert_eq!(
        text(src, inner.commands[0].items[0].span),
        "a;",
        "first item span"
    );
}

#[test]
fn nested_program_accepts_a_separator_before_the_parenthesis() {
    let src = "echo $(a; ) $(b &  )";
    assert_eq!(
        parse_ok(src).commands.len(),
        1,
        "separator then ) ends the nested command"
    );
}

#[test]
fn stray_parenthesis_after_a_separator_or_command_is_reported_there() {
    assert_eq!(
        first_error("a; )").message,
        "expected a command, found `)`",
        "after a separator",
    );
    assert_eq!(
        first_error("a )").message,
        "expected a newline or `;`, found `)`",
        "after a command",
    );
}
