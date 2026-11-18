use psh_syntax::{Program, Span, parse, parse_next};

use crate::common::{
    assert_lossless, check, check_spans, error, parse_ok, print, show, text, tokens,
};

const TREES: &[(&str, &str)] = &[
    ("a\n\nb\n", "[a] [b]"),
    ("\n  # note\n\n", ""),
    ("a; b", "(; [a] [b])"),
    ("a; b & c", "(; [a] (& [b]) [c])"),
    ("a & b; c", "(; (& [a]) [b] [c])"),
    ("a;\n", "[a]"),
    ("a &\n", "(& [a])"),
    ("a && b || c", "(|| (&& [a] [b]) [c])"),
    ("a &&\n\n# note\nb ||\nc", "(|| (&& [a] [b]) [c])"),
    ("a | b |\n c", "(| [a] [b] [c])"),
    ("! a | b", "(! (| [a] [b]))"),
    ("! a && b || ! c", "(|| (&& (! [a]) [b]) (! [c]))"),
    ("!a", "[!a]"),
    ("a; b; c\nd", "(; [a] [b] [c]) [d]"),
    ("a # ; ' && (\nb", "[a] [b]"),
    ("a &\\\n& b", "(&& [a] [b])"),
    ("a \\\n b\nc", "[a b] [c]"),
    ("a | b", "(| [a] [b])"),
    ("echo $(a; ) $(b &  )", "[echo (cs [a]) (cs (& [b]))]"),
];

#[test]
fn trees() {
    check(show, TREES);
}

const ERRORS: &[(&str, &str)] = &[
    ("a\n&& b", "[a] ! 2:1 Unexpected expected a command, found `&&`"),
    ("! ! a", "! 1:3 Unexpected expected a command, found `!`"),
    ("| a", "! 1:1 Unexpected expected a command, found `|`"),
    ("a | | b", "! 1:5 Unexpected expected a command, found `|`"),
    ("a | ; b", "! 1:5 Unexpected expected a command, found `;`"),
    (";", "! 1:1 Unexpected expected a command, found `;`"),
    ("a ;; b", "! 1:3 Unexpected expected a newline or `;`, found `;;`"),
    ("a;& b", "! 1:2 Unexpected expected a newline or `;`, found `;&`"),
    ("a & & b", "! 1:5 Unexpected expected a command, found `&`"),
    ("&& a", "! 1:1 Unexpected expected a command, found `&&`"),
    ("a &&", "! 1:5 Incomplete expected a command, found end of input"),
    ("a ||", "! 1:5 Incomplete expected a command, found end of input"),
    ("a |", "! 1:4 Incomplete expected a command, found end of input"),
    ("a &&\n", "! 2:1 Incomplete expected a command, found end of input"),
    ("a |\n\n", "! 3:1 Incomplete expected a command, found end of input"),
    ("!", "! 1:2 Incomplete expected a command, found end of input"),
    ("a && !", "! 1:7 Incomplete expected a command, found end of input"),
    ("a; )", "! 1:4 Unexpected expected a command, found `)`"),
    ("a )", "! 1:3 Unexpected expected a newline or `;`, found `)`"),
];

#[test]
fn errors() {
    check(show, ERRORS);
}

const TOKENS_OF_LISTS_AND_COMMENTS: &[(&str, &str)] = &[
    ("!a ! b", "Word:!a _ Word:! _ Word:b"),
    ("a#b #c\n", r#"Word:a#b _ Comment:#c Newline:"\n""#),
    ("a;#c", "Word:a Operator:; Comment:#c"),
    ("# c\n", r##"Comment:"# c" Newline:"\n""##),
    ("a&&b||c;;", "Word:a Operator:&& Word:b Operator:|| Word:c Operator:;;"),
    ("a&&&b", "Word:a Operator:&& Operator:& Word:b"),
    ("a |> b", "Word:a _ Operator:| Operator:> _ Word:b"),
    ("a &\\\n& b", r#"Word:a _ Operator:& LineContinuation:"\\\n" Operator:& _ Word:b"#),
    ("# x\\\ny", r##"Comment:"# x\\" Newline:"\n" Word:y"##),
];

#[test]
fn tokens_of_lists_and_comments() {
    check(tokens, TOKENS_OF_LISTS_AND_COMMENTS);
}

const SPANS: &[(&str, &str, &[&str])] = &[
    ("a\n\nb\n", "list", &["a", "b"]),
    ("a\n\nb\n", "program", &["a\n\nb"]),
    ("a; b & c", "item", &["a;", "b &", "c"]),
    ("a; b & c", "list", &["a; b & c"]),
    ("a && b || c", "pipe", &["a", "b", "c"]),
    ("a && b || c", "and-or", &["a && b || c"]),
    ("a | b |\n c", "pipe", &["a | b |\n c"]),
    ("! a | b", "pipe", &["! a | b"]),
    ("( a ; b   )", "item", &["( a ; b   )", "a ;", "b"]),
    ("( a ; b   )", "list", &["( a ; b   )", "a ; b"]),
    ("echo $( a; b  )", "item", &["echo $( a; b  )", "a;", "b"]),
];

#[test]
fn spans() {
    check_spans(SPANS);
    assert_eq!(parse("\n  # note\n\n").program.span, Span::default(), "empty program span");
}

#[test]
fn many_commands_in_a_row_do_not_reach_the_depth_limit() {
    let lines = "echo a\n".repeat(1000);
    assert_eq!(parse_ok(&lines).commands.len(), 1000, "1000 lines");
    let one_line = "echo a;".repeat(1000);
    assert_eq!(parse_ok(&one_line).commands[0].items.len(), 1000, "1000 items");
    let piped = "a | ".repeat(500) + "b";
    let pipeline = &parse_ok(&piped).commands[0].items[0].and_or.first;
    assert_eq!(pipeline.commands.len(), 501, "501 piped commands");
    let and_ors = "a && ".repeat(500) + "b";
    assert_eq!(parse_ok(&and_ors).commands[0].items[0].and_or.rest.len(), 500, "500 &&");
}

/// `parse_next(src, offset)` as the end offset, the command text and tree, and the errors.
/// Asserts that the tokens cover the input from `offset` to the end offset.
fn next(src: &str, offset: usize) -> String {
    let next = parse_next(src, offset);
    let mut pos = offset.min(src.len());
    for token in &next.tokens {
        assert_eq!(token.span.start, pos, "no gap before {token:?}");
        pos = token.span.end;
    }
    assert_eq!(pos, next.end, "the tokens of {src:?} at {offset} reach the end offset");
    let mut out = next.end.to_string();
    if let Some(list) = next.command {
        let text = text(src, list.span).to_owned();
        out =
            format!("{out} {text:?} {}", print(&Program { span: list.span, commands: vec![list] }));
    }
    for e in &next.errors {
        out = format!("{out} {}", error(e));
    }
    out
}

#[test]
fn parse_next_gives_one_command_at_a_time() {
    for (src, offset, want) in [
        ("a\nb c\n", 0, r#"2 "a" [a]"#),
        ("a\nb c\n", 2, r#"6 "b c" [b c]"#),
        ("a\nb c\n", 6, "6"),
        ("\n# c\n\nb\n", 0, r#"8 "b" [b]"#),
        ("a\nb  c # x\nd\n", 2, r#"11 "b  c" [b c]"#),
        ("fi x\necho ok\n", 0, "5 ! 1:1 Unexpected expected a command, found `fi`"),
        ("fi x\necho ok\n", 5, r#"13 "echo ok" [echo ok]"#),
        ("a", 99, "1"),
    ] {
        assert_eq!(next(src, offset), want, "{src:?} at {offset}");
    }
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
