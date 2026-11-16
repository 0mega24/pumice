use psh_syntax::{
    Command, ErrorKind, Modifier, ParamOp, Parameter, SimpleItem, TokenKind, Word, WordPart,
};

use crate::common::{first_error, parse_ok, tokens};

/// The parts of the first argument of the command `echo <arg>`.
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
    simple
        .items
        .into_iter()
        .filter_map(|i| match i {
            SimpleItem::Word(w) => Some(w),
            SimpleItem::Assignment(_) | SimpleItem::Redirect(_) => None,
        })
        .nth(1)
        .expect("an argument")
        .parts
}

/// The only part of `echo <arg>` as a parameter expansion.
fn param(arg: &str) -> Parameter {
    let src = format!("echo {arg}");
    let mut parts = arg_parts(&src);
    assert_eq!(parts.len(), 1, "{arg:?} must be one part: {parts:?}");
    let WordPart::Parameter(p) = parts.remove(0) else {
        panic!("{arg:?} must be a parameter");
    };
    p
}

/// The operator and the word of `${..}` in `arg`.
fn op_of(arg: &str) -> (String, ParamOp, bool, Word) {
    let p = param(arg);
    match p.modifier {
        Modifier::Op { op, colon, word } => (p.name, op, colon, word),
        Modifier::Plain | Modifier::Length => panic!("{arg:?} must have an operator"),
    }
}

/// The text of a word that has only literal parts.
fn literal(word: &Word) -> String {
    word.parts
        .iter()
        .map(|part| {
            let WordPart::Literal(_, t) = part else {
                panic!("expected a literal, got {part:?}");
            };
            t.clone()
        })
        .collect()
}

#[test]
fn unbraced_name_takes_the_longest_name() {
    let src = "echo $ab_1-x";
    let parts = arg_parts(src);
    assert_eq!(parts.len(), 2, "a parameter and a literal: {parts:?}");
    assert!(
        matches!(&parts[0], WordPart::Parameter(p)
            if p.name == "ab_1" && p.modifier == Modifier::Plain),
        "{parts:?}"
    );
    assert!(
        matches!(&parts[1], WordPart::Literal(_, t) if t == "-x"),
        "{parts:?}"
    );
}

#[test]
fn unbraced_name_stops_at_a_non_name_character() {
    let parts = arg_parts("echo $a.b");
    assert!(
        matches!(&parts[0], WordPart::Parameter(p) if p.name == "a"),
        "{parts:?}"
    );
    assert!(
        matches!(&parts[1], WordPart::Literal(_, t) if t == ".b"),
        "{parts:?}"
    );
}

#[test]
fn unbraced_digit_is_one_positional_parameter() {
    let parts = arg_parts("echo $10");
    assert_eq!(parts.len(), 2, "`$1` and `0`: {parts:?}");
    assert!(
        matches!(&parts[0], WordPart::Parameter(p) if p.name == "1"),
        "{parts:?}"
    );
    assert!(
        matches!(&parts[1], WordPart::Literal(_, t) if t == "0"),
        "{parts:?}"
    );
}

#[test]
fn unbraced_special_parameters_are_one_character() {
    for name in ["@", "*", "#", "?", "-", "$", "!", "0"] {
        let p = param(&format!("${name}"));
        assert_eq!(p.name, name, "name of `${name}`");
        assert_eq!(p.modifier, Modifier::Plain, "modifier of `${name}`");
    }
}

#[test]
fn braced_name_is_plain() {
    let p = param("${name}");
    assert_eq!(p.name, "name", "name");
    assert_eq!(p.modifier, Modifier::Plain, "modifier");
    assert_eq!(p.span.end - p.span.start, 7, "span covers `${{name}}`");
}

#[test]
fn braced_positional_can_have_many_digits() {
    for (arg, name) in [("${10}", "10"), ("${123}", "123"), ("${1}", "1")] {
        let p = param(arg);
        assert_eq!(p.name, name, "name of {arg}");
        assert_eq!(p.modifier, Modifier::Plain, "modifier of {arg}");
    }
}

#[test]
fn braced_special_parameters_are_plain() {
    for name in ["@", "*", "#", "?", "-", "$", "!", "0"] {
        let p = param(&format!("${{{name}}}"));
        assert_eq!(p.name, name, "name of `${{{name}}}`");
        assert_eq!(p.modifier, Modifier::Plain, "modifier of `${{{name}}}`");
    }
}

#[test]
fn length_of_a_name_or_positional_parameter() {
    for (arg, name) in [("${#name}", "name"), ("${#10}", "10"), ("${#_a1}", "_a1")] {
        let p = param(arg);
        assert_eq!(p.name, name, "name of {arg}");
        assert_eq!(p.modifier, Modifier::Length, "modifier of {arg}");
    }
}

#[test]
fn length_of_a_special_parameter_before_the_closing_brace() {
    // yash param-p.tst: "disambiguation of ${#...": `${##}` is the length of `$#`.
    for name in ["#", "-", "?", "@", "*", "$", "!"] {
        let arg = format!("${{#{name}}}");
        let p = param(&arg);
        assert_eq!(p.name, name, "name of {arg}");
        assert_eq!(p.modifier, Modifier::Length, "modifier of {arg}");
    }
}

#[test]
fn hash_alone_in_braces_is_the_parameter_hash() {
    let p = param("${#}");
    assert_eq!(p.name, "#", "name");
    assert_eq!(p.modifier, Modifier::Plain, "modifier");
}

#[test]
fn hash_with_an_operator_is_the_parameter_hash() {
    // yash param-p.tst: "disambiguation of ${#...".
    let cases = [
        ("${#-x}", ParamOp::Default, false),
        ("${#?x}", ParamOp::Error, false),
        ("${#+x}", ParamOp::Alternative, false),
        ("${#=x}", ParamOp::Assign, false),
        ("${#:-x}", ParamOp::Default, true),
        ("${#:+x}", ParamOp::Alternative, true),
        ("${#:=x}", ParamOp::Assign, true),
        ("${#:?x}", ParamOp::Error, true),
        ("${#%x}", ParamOp::SmallestSuffix, false),
        ("${#%%x}", ParamOp::LargestSuffix, false),
        ("${##x}", ParamOp::SmallestPrefix, false),
        ("${###x}", ParamOp::LargestPrefix, false),
    ];
    for (arg, expected_op, expected_colon) in cases {
        let (name, op, colon, word) = op_of(arg);
        assert_eq!(name, "#", "name of {arg}");
        assert_eq!(op, expected_op, "operator of {arg}");
        assert_eq!(colon, expected_colon, "colon of {arg}");
        assert_eq!(literal(&word), "x", "word of {arg}");
    }
}

#[test]
fn hash_with_an_operator_and_an_empty_word() {
    for arg in ["${#-}", "${#?}"] {
        // Before `}` these are lengths, so the empty word needs a quote or a colon.
        assert_eq!(param(arg).modifier, Modifier::Length, "modifier of {arg}");
    }
    for arg in ["${#:-}", "${#=}", "${#+}", "${#%}", "${#%%}", "${###}"] {
        let (name, _, _, word) = op_of(arg);
        assert_eq!(name, "#", "name of {arg}");
        assert!(word.parts.is_empty(), "word of {arg}: {word:?}");
    }
    let (name, op, _, word) = op_of("${#-\"\"}");
    assert_eq!(
        (name.as_str(), op),
        ("#", ParamOp::Default),
        "`${{#-\"\"}}`"
    );
    assert_eq!(word.parts.len(), 1, "one empty quoted part: {word:?}");
}

#[test]
fn all_operators_and_their_colon_forms() {
    let cases = [
        ("${x-w}", ParamOp::Default, false),
        ("${x:-w}", ParamOp::Default, true),
        ("${x=w}", ParamOp::Assign, false),
        ("${x:=w}", ParamOp::Assign, true),
        ("${x?w}", ParamOp::Error, false),
        ("${x:?w}", ParamOp::Error, true),
        ("${x+w}", ParamOp::Alternative, false),
        ("${x:+w}", ParamOp::Alternative, true),
        ("${x%w}", ParamOp::SmallestSuffix, false),
        ("${x%%w}", ParamOp::LargestSuffix, false),
        ("${x#w}", ParamOp::SmallestPrefix, false),
        ("${x##w}", ParamOp::LargestPrefix, false),
    ];
    for (arg, expected_op, expected_colon) in cases {
        let (name, op, colon, word) = op_of(arg);
        assert_eq!(name, "x", "name of {arg}");
        assert_eq!(op, expected_op, "operator of {arg}");
        assert_eq!(colon, expected_colon, "colon of {arg}");
        assert_eq!(literal(&word), "w", "word of {arg}");
    }
}

#[test]
fn operators_work_on_positional_and_special_parameters() {
    for (arg, expected_name, expected_op, expected_colon) in [
        ("${10:-w}", "10", ParamOp::Default, true),
        ("${@-w}", "@", ParamOp::Default, false),
        ("${?+w}", "?", ParamOp::Alternative, false),
    ] {
        let (name, op, colon, _) = op_of(arg);
        assert_eq!(name, expected_name, "name of {arg}");
        assert_eq!(op, expected_op, "operator of {arg}");
        assert_eq!(colon, expected_colon, "colon of {arg}");
    }
}

#[test]
fn colon_before_a_pattern_operator_is_an_error() {
    for src in [
        "echo ${x:%a}",
        "echo ${x:%%a}",
        "echo ${x:#a}",
        "echo ${x:##a}",
    ] {
        let e = first_error(src);
        assert_eq!(e.kind, ErrorKind::Unexpected, "kind for {src:?}");
    }
}

#[test]
fn operator_word_can_be_empty() {
    for arg in ["${x-}", "${x:-}", "${x%}", "${x##}"] {
        let (_, _, _, word) = op_of(arg);
        assert!(word.parts.is_empty(), "word of {arg}: {word:?}");
    }
}

#[test]
fn operator_word_keeps_blanks_and_operator_characters() {
    for (arg, text) in [
        ("${x:-a b;c|d&e<f>g(h)}", "a b;c|d&e<f>g(h)"),
        ("${x:-  a\n b}", "  a\n b"),
    ] {
        let (_, _, _, word) = op_of(arg);
        assert_eq!(literal(&word), text, "the word of {arg:?} is one literal");
    }
}

#[test]
fn operator_word_has_quotes() {
    let (_, _, _, word) = op_of("${x:-'a b'\"c d\"\\e}");
    assert!(
        matches!(&word.parts[0], WordPart::SingleQuoted(_, t) if t == "a b"),
        "{word:?}"
    );
    assert!(
        matches!(&word.parts[1], WordPart::DoubleQuoted(..)),
        "{word:?}"
    );
    assert!(
        matches!(&word.parts[2], WordPart::Escaped(_, 'e')),
        "{word:?}"
    );
}

#[test]
fn closing_brace_in_quotes_or_after_a_backslash_does_not_end_the_word() {
    for (arg, parts) in [("${x-'}'}", 1), ("${x-\"}\"}", 1), ("${x-\\}}", 1)] {
        let (_, _, _, word) = op_of(arg);
        assert_eq!(word.parts.len(), parts, "parts of {arg}: {word:?}");
    }
    let (_, _, _, word) = op_of("${x-a\\}b}");
    assert_eq!(word.parts.len(), 3, "literal, escape, literal: {word:?}");
}

#[test]
fn operator_word_has_nested_expansions() {
    let (_, _, _, word) = op_of("${x:-${y:-$z}}");
    let [WordPart::Parameter(inner)] = word.parts.as_slice() else {
        panic!("one nested parameter: {word:?}");
    };
    assert_eq!(inner.name, "y", "inner name");
    let Modifier::Op {
        word: innermost, ..
    } = &inner.modifier
    else {
        panic!("inner operator: {inner:?}");
    };
    assert!(
        matches!(innermost.parts.as_slice(), [WordPart::Parameter(p)] if p.name == "z"),
        "{innermost:?}"
    );
}

#[test]
fn operator_word_has_command_substitution_with_a_closing_brace() {
    let (_, _, _, word) = op_of("${x-$(echo })}");
    assert!(
        matches!(word.parts.as_slice(), [WordPart::CommandSubstitution(..)]),
        "{word:?}"
    );
}

#[test]
fn operator_word_has_backquotes_and_arithmetic() {
    let (_, _, _, word) = op_of("${x-`echo a`$((1+2))}");
    assert!(
        matches!(&word.parts[0], WordPart::Backquoted(_)),
        "{word:?}"
    );
    assert!(
        matches!(&word.parts[1], WordPart::Arithmetic(..)),
        "{word:?}"
    );
}

#[test]
fn text_after_the_closing_brace_is_a_separate_part() {
    let parts = arg_parts("echo ${x-a}b");
    assert_eq!(parts.len(), 2, "{parts:?}");
    assert!(
        matches!(&parts[1], WordPart::Literal(_, t) if t == "b"),
        "{parts:?}"
    );
}

#[test]
fn double_quoted_operator_word_keeps_blanks() {
    let parts = arg_parts("echo \"${x:-a b}\"");
    let [WordPart::DoubleQuoted(_, inner)] = parts.as_slice() else {
        panic!("one double-quoted part: {parts:?}");
    };
    let [WordPart::Parameter(p)] = inner.as_slice() else {
        panic!("one parameter: {inner:?}");
    };
    let Modifier::Op { word, .. } = &p.modifier else {
        panic!("operator: {p:?}");
    };
    assert_eq!(literal(word), "a b", "word");
}

#[test]
fn single_quotes_in_a_double_quoted_default_are_literal() {
    // XCU 2.6.2 and yash: `"${x:-'a'}"` expands to `'a'`.
    let parts = arg_parts("echo \"${x:-'a b'}\"");
    let [WordPart::DoubleQuoted(_, inner)] = parts.as_slice() else {
        panic!("one double-quoted part: {parts:?}");
    };
    let [WordPart::Parameter(p)] = inner.as_slice() else {
        panic!("one parameter: {inner:?}");
    };
    let Modifier::Op { word, .. } = &p.modifier else {
        panic!("operator: {p:?}");
    };
    assert_eq!(literal(word), "'a b'", "word");
}

#[test]
fn single_quotes_in_a_double_quoted_pattern_quote() {
    // yash param-p.tst: `"${s#'*'}"` removes a literal `*`.
    for op in ["#", "##", "%", "%%"] {
        let parts = arg_parts(&format!("echo \"${{x{op}'a b'}}\""));
        let [WordPart::DoubleQuoted(_, inner)] = parts.as_slice() else {
            panic!("one double-quoted part: {parts:?}");
        };
        let [WordPart::Parameter(p)] = inner.as_slice() else {
            panic!("one parameter: {inner:?}");
        };
        let Modifier::Op { word, .. } = &p.modifier else {
            panic!("operator: {p:?}");
        };
        assert!(
            matches!(word.parts.as_slice(), [WordPart::SingleQuoted(_, t)] if t == "a b"),
            "word of {op}: {word:?}"
        );
    }
}

#[test]
fn double_quotes_inside_a_double_quoted_operator_word_nest() {
    let parts = arg_parts("echo \"${x:-\"a b\"}\"");
    let [WordPart::DoubleQuoted(_, inner)] = parts.as_slice() else {
        panic!("one double-quoted part: {parts:?}");
    };
    let [WordPart::Parameter(p)] = inner.as_slice() else {
        panic!("one parameter: {inner:?}");
    };
    let Modifier::Op { word, .. } = &p.modifier else {
        panic!("operator: {p:?}");
    };
    assert!(
        matches!(word.parts.as_slice(), [WordPart::DoubleQuoted(..)]),
        "{word:?}"
    );
}

#[test]
fn backslash_in_a_double_quoted_operator_word_quotes_four_characters_and_the_brace() {
    for (arg, quoted) in [
        ("\"${x-\\$}\"", '$'),
        ("\"${x-\\`}\"", '`'),
        ("\"${x-\\\"}\"", '"'),
        ("\"${x-\\\\}\"", '\\'),
        ("\"${x-\\}}\"", '}'),
    ] {
        let parts = arg_parts(&format!("echo {arg}"));
        let [WordPart::DoubleQuoted(_, inner)] = parts.as_slice() else {
            panic!("one double-quoted part for {arg}: {parts:?}");
        };
        let [WordPart::Parameter(p)] = inner.as_slice() else {
            panic!("one parameter for {arg}: {inner:?}");
        };
        let Modifier::Op { word, .. } = &p.modifier else {
            panic!("operator for {arg}: {p:?}");
        };
        assert!(
            matches!(word.parts.as_slice(), [WordPart::Escaped(_, c)] if *c == quoted),
            "word of {arg}: {word:?}"
        );
    }
}

#[test]
fn backslash_before_another_character_in_a_double_quoted_word_is_literal() {
    let parts = arg_parts("echo \"${x-\\a}\"");
    let [WordPart::DoubleQuoted(_, inner)] = parts.as_slice() else {
        panic!("one double-quoted part: {parts:?}");
    };
    let [WordPart::Parameter(p)] = inner.as_slice() else {
        panic!("one parameter: {inner:?}");
    };
    let Modifier::Op { word, .. } = &p.modifier else {
        panic!("operator: {p:?}");
    };
    assert_eq!(literal(word), "\\a", "word");
}

#[test]
fn unbraced_parameter_in_double_quotes_ends_at_the_quote() {
    let parts = arg_parts("echo \"$x\"");
    let [WordPart::DoubleQuoted(_, inner)] = parts.as_slice() else {
        panic!("one double-quoted part: {parts:?}");
    };
    assert!(
        matches!(inner.as_slice(), [WordPart::Parameter(p)] if p.name == "x"),
        "{inner:?}"
    );
}

#[test]
fn dollar_before_a_non_name_is_literal() {
    let parts = arg_parts("echo $.");
    assert!(
        matches!(parts.as_slice(), [WordPart::Literal(_, t)] if t == "$."),
        "{parts:?}"
    );
}

#[test]
fn bad_parameter_names_are_unexpected_errors() {
    for src in [
        "echo ${}",
        "echo ${ x}",
        "echo ${x!}",
        "echo ${x:}",
        "echo ${x }",
        "echo ${a.b}",
        "echo ${+x}",
        "echo ${%x}",
        "echo ${1x}",
        "echo ${x:x}",
        "echo ${#:}",
        "echo ${#:x}",
    ] {
        let e = first_error(src);
        assert_eq!(e.kind, ErrorKind::Unexpected, "kind for {src:?}");
    }
}

#[test]
fn unclosed_braces_at_the_end_of_input_are_incomplete() {
    for src in [
        "echo ${",
        "echo ${x",
        "echo ${x:",
        "echo ${x:-",
        "echo ${x:-a",
        "echo ${x:-a b",
        "echo ${x:-${y",
        "echo ${#",
        "echo ${#x",
        "echo \"${x:-a",
        "echo ${x-'a}",
        "echo ${x-\\}",
    ] {
        let e = first_error(src);
        assert_eq!(e.kind, ErrorKind::Incomplete, "kind for {src:?}");
    }
}

#[test]
fn error_offset_is_at_the_bad_character() {
    let e = first_error("echo ${x!}");
    assert_eq!(e.offset, 8, "offset");
    assert_eq!((e.line, e.column), (1, 9), "line and column");
}

#[test]
fn unbraced_parameter_tokens() {
    assert_eq!(
        tokens("echo $name $1 $@"),
        [
            (TokenKind::Word, "echo"),
            (TokenKind::Blank, " "),
            (TokenKind::Parameter, "$name"),
            (TokenKind::Blank, " "),
            (TokenKind::Parameter, "$1"),
            (TokenKind::Blank, " "),
            (TokenKind::Parameter, "$@"),
        ],
        "tokens"
    );
}

#[test]
fn braced_parameter_tokens_split_the_name_operator_and_word() {
    assert_eq!(
        tokens("echo ${x:-a$y}")[2..],
        [
            (TokenKind::Parameter, "${"),
            (TokenKind::Parameter, "x"),
            (TokenKind::Parameter, ":-"),
            (TokenKind::Word, "a"),
            (TokenKind::Parameter, "$y"),
            (TokenKind::Parameter, "}"),
        ],
        "tokens"
    );
}

#[test]
fn length_parameter_tokens() {
    assert_eq!(
        tokens("echo ${#x}")[2..],
        [
            (TokenKind::Parameter, "${"),
            (TokenKind::Parameter, "#"),
            (TokenKind::Parameter, "x"),
            (TokenKind::Parameter, "}"),
        ],
        "tokens"
    );
}

#[test]
fn double_quoted_operator_word_has_quoted_text_tokens() {
    assert_eq!(
        tokens("echo \"${x-a b}\"")[2..],
        [
            (TokenKind::DoubleQuote, "\""),
            (TokenKind::Parameter, "${"),
            (TokenKind::Parameter, "x"),
            (TokenKind::Parameter, "-"),
            (TokenKind::QuotedText, "a b"),
            (TokenKind::Parameter, "}"),
            (TokenKind::DoubleQuote, "\""),
        ],
        "tokens"
    );
}

#[test]
fn line_continuation_inside_a_parameter_keeps_the_tokens_lossless() {
    let arg = "${x\\\n:-a\\\nb}";
    let src = format!("echo {arg}");
    let (name, op, colon, word) = op_of(arg);
    assert_eq!((name.as_str(), op, colon), ("x", ParamOp::Default, true));
    assert_eq!(
        literal(&word),
        "ab",
        "continuations are removed from the word"
    );
    assert!(
        tokens(&src)
            .iter()
            .any(|t| t.0 == TokenKind::LineContinuation),
        "continuation tokens"
    );
}

#[test]
fn line_continuation_inside_an_unbraced_name() {
    let p = param("$ab\\\ncd");
    assert_eq!(p.name, "abcd", "name");
}
