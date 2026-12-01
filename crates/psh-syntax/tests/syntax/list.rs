use psh_syntax::{ErrorKind, Program, Span, parse, parse_next};

use crate::common::{
    assert_lossless, check, check_spans, error, parse_ok, print, show, text, tokens,
};

const TREES: &[(&str, &str)] =
    &[("a;\n", "[a]"), ("echo $(a; ) $(b &  )", "[echo (cs [a]) (cs (& [b]))]")];

#[test]
fn trees() {
    check(show, TREES);
}

const ERRORS: &[(&str, &str)] = &[
    (";", "! 1:1 Unexpected expected a command, found `;`"),
    ("!", "! 1:2 Incomplete expected a command, found end of input"),
    ("a )", "! 1:3 Unexpected expected a newline or `;`, found `)`"),
];

#[test]
fn errors() {
    check(show, ERRORS);
}

const TOKENS_OF_LISTS_AND_COMMENTS: &[(&str, &str)] = &[
    ("# c\n", r##"Comment:"# c" Newline:"\n""##),
    ("a |>b || c", "Word:a _ Operator:|> Word:b _ Operator:|| _ Word:c"),
    ("a |>where x>=1", "Word:a _ Operator:|> Word:where _ Word:x Word:>= Word:1"),
];

#[test]
fn tokens_of_lists_and_comments() {
    check(tokens, TOKENS_OF_LISTS_AND_COMMENTS);
}

const SPANS: &[(&str, &str, &[&str])] = &[("( a ; b   )", "list", &["( a ; b   )", "a ; b"])];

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
    let next = parse_next(src, offset, false, &|_, _, _| false);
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
        let next = parse_next(src, offset, false, &|_, _, _| false);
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
    let next = parse_next(src, 0, false, &|word, at, command| {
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
fn data_joins() {
    for (src, posix, want) in [
        ("a |> b | c |>\n d", false, "(| [a] |> [b] [c] |> [d])"),
        ("a |> b", true, "(| [a] [(> b)])"),
        ("a || b", false, "(|| [a] [b])"),
        ("a |>", false, "! 1:5 Incomplete expected a command, found end of input"),
        ("a |>", true, "! 1:5 Incomplete expected a file name, found end of input"),
        // The comparisons of `where` after `|>` are words.
        ("a |> where a > 1", false, "(| [a] |> [where a > 1])"),
        (
            "a |> where a>=1 < b <= $(c > d) | e > f",
            false,
            "(| [a] |> [where a >= 1 < b <= (cs [c (> d)])] [e (> f)])",
        ),
        (
            "a |> x=1 >f where 2>3; b > c",
            false,
            "(; (| [a] |> [(= x 1) (> f) where 2 > 3]) [b (> c)])",
        ),
        ("a |> where x >\\\n= 1 && b", false, "(&& (| [a] |> [where x >= 1]) [b])"),
        ("(a |> where x >(c) <(d))", false, "(sub (| [a] |> [where x (ps> [c]) (ps< [d])]))"),
        (
            "a |> where x >> 1",
            false,
            "! 1:14 Unexpected expected `<`, `>`, `<=` or `>=`, found `>>`",
        ),
        (
            "a |> where x << 1",
            false,
            "! 1:14 Unexpected expected `<`, `>`, `<=` or `>=`, found `<<`",
        ),
        (
            "a |> where x <<- 1",
            false,
            "! 1:14 Unexpected expected `<`, `>`, `<=` or `>=`, found `<<-`",
        ),
        (
            "a |> where x <<< 1",
            false,
            "! 1:14 Unexpected expected `<`, `>`, `<=` or `>=`, found `<<<`",
        ),
        (
            "a |> where x <& 1",
            false,
            "! 1:14 Unexpected expected `<`, `>`, `<=` or `>=`, found `<&`",
        ),
        (
            "a |> where x >& 1",
            false,
            "! 1:14 Unexpected expected `<`, `>`, `<=` or `>=`, found `>&`",
        ),
        (
            "a |> where x <> 1",
            false,
            "! 1:14 Unexpected expected `<`, `>`, `<=` or `>=`, found `<>`",
        ),
        (
            "a |> where x >| 1",
            false,
            "! 1:14 Unexpected expected `<`, `>`, `<=` or `>=`, found `>|`",
        ),
        (
            "a |> where x &> 1",
            false,
            "! 1:14 Unexpected expected `<`, `>`, `<=` or `>=`, found `&>`",
        ),
        (
            "a |> where x &>> 1",
            false,
            "! 1:14 Unexpected expected `<`, `>`, `<=` or `>=`, found `&>>`",
        ),
        ("a |> where x >", false, "! 1:15 Incomplete expected a value, found end of input"),
        ("a |> where x > ;", false, "! 1:16 Unexpected expected a value, found `;`"),
        // Only the literal word `where` right after `|>`.
        ("a |> cmd where > f", false, "(| [a] |> [cmd where (> f)])"),
        ("a |> \\where > f", false, "(| [a] |> [(w \\w here) (> f)])"),
        ("a |> b | where > f", false, "(| [a] |> [b] [where (> f)])"),
        ("where > f", false, "[where (> f)]"),
        ("a |> where a > 1", true, "(| [a] [(> where) a (> 1)])"),
    ] {
        let next = parse_next(src, 0, posix, &|_, _, _| false);
        let commands: Vec<_> = next.command.into_iter().collect();
        let tree = print(&Program { span: Span::default(), commands });
        let errors = next.errors.iter().map(error);
        let shown: Vec<_> =
            Some(tree).filter(|t| !t.is_empty()).into_iter().chain(errors).collect();
        assert_eq!(shown.join(" "), want, "{src:?} posix={posix}");
    }
}

#[test]
fn parse_has_no_lookup() {
    assert!(parse("ll -a\n").errors.is_empty(), "no stop and no error without a lookup");
    assert_eq!(parse("ll -a\n").program.commands.len(), 1);
}

#[test]
fn posix_reads_double_parentheses_as_two_subshells() {
    for (src, posix, want) in [
        ("((echo a))", true, None),
        ("((echo a))", false, None),
        ("((cat <<E))\nx\nE\n", true, None),
        ("for ((i=0;;)) do :; done", true, Some(ErrorKind::Unexpected)),
        ("for ((i=0;;)) do :; done", false, None),
        (&format!("{}a{}", "(".repeat(400), ")".repeat(400)), true, Some(ErrorKind::TooDeep)),
    ] {
        let next = parse_next(src, 0, posix, &|_, _, _| false);
        let got = next.errors.first().map(|e| e.kind);
        assert_eq!(got, want, "{src:?} posix={posix}");
    }
}
