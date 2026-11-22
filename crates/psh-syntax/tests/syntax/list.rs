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
    let next = parse_next(src, offset, &|_, _, _| false);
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
        let next = parse_next(src, offset, &|_, _, _| false);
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

/// The calls of the lookup for `src`: word, offset, command name. The lookup takes `take`.
fn alias_calls(src: &str, take: &str) -> (Vec<(String, usize, bool)>, Option<Span>) {
    let calls = std::cell::RefCell::new(Vec::new());
    let next = parse_next(src, 0, &|word, at, command| {
        calls.borrow_mut().push((word.to_owned(), at, command));
        word == take
    });
    if next.alias.is_some() {
        assert!(next.command.is_none() && next.errors.is_empty(), "a stop has no command or error");
        assert_eq!(next.end, next.alias.map_or(0, |a| a.start), "the parser stops at the word");
    }
    (calls.into_inner(), next.alias)
}

type Call = (&'static str, usize, bool);

/// Source, aliased word, expected calls (None: not checked), expected stop span.
type AliasCase = (&'static str, &'static str, Option<&'static [Call]>, Option<Span>);

#[test]
fn alias_lookups() {
    let cases: [AliasCase; 5] = [
        // the name after an assignment and a redirect; the operand of a redirect is a lookup too
        (
            "  x=1 >f ll -a\n",
            "ll",
            Some(&[("f", 7, false), ("ll", 9, true)]),
            Some(Span { start: 9, end: 11 }),
        ),
        // later words are not command names
        (
            "echo a b\n",
            "b",
            Some(&[("echo", 0, true), ("a", 5, false), ("b", 7, false)]),
            Some(Span { start: 7, end: 8 }),
        ),
        // command names inside compound commands
        ("if true; then x; fi\n", "x", None, Some(Span { start: 14, end: 15 })),
        // no lookup for quoted words or reserved words
        ("'ll' \"ll\" l\\l $ll `ll` if\n", "ll", Some(&[]), None),
        // a line continuation gives the raw span
        ("l\\\nl x\n", "ll", Some(&[("ll", 0, true)]), Some(Span { start: 0, end: 4 })),
    ];
    for (src, take, want_calls, want_hit) in cases {
        let (calls, hit) = alias_calls(src, take);
        if let Some(want) = want_calls {
            let want: Vec<_> = want.iter().map(|&(w, at, c)| (w.to_owned(), at, c)).collect();
            assert_eq!(calls, want, "calls for {src:?}");
        }
        assert_eq!(hit, want_hit, "stop for {src:?}");
    }
}

#[test]
fn parse_has_no_lookup() {
    assert!(parse("ll -a\n").errors.is_empty(), "no stop and no error without a lookup");
    assert_eq!(parse("ll -a\n").program.commands.len(), 1);
}
