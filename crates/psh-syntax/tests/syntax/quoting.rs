use psh_syntax::{Command, ErrorKind, SimpleItem, TokenKind, Word, WordPart};

use crate::common::{first_error, parse_ok, text, tokens};

/// The words of the first command of `src`.
fn words(src: &str) -> Vec<Word> {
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
        .collect()
}

/// The text of `src` after its `echo ` prefix.
fn argument(src: &str) -> &str {
    src.get(5..).expect("source starts with `echo `")
}

/// The parts of the second word of `echo <word>`.
fn arg_parts(src: &str) -> Vec<WordPart> {
    words(src).into_iter().nth(1).expect("an argument").parts
}

#[test]
fn backslash_quotes_the_next_character() {
    let src = r"echo a\ b\;c";
    let parts = arg_parts(src);
    assert_eq!(
        parts.len(),
        5,
        "literal, escape, literal, escape, literal: {parts:?}"
    );
    assert!(
        matches!(&parts[1], WordPart::Escaped(s, ' ') if text(src, *s) == "\\ "),
        "{parts:?}"
    );
    assert!(matches!(&parts[3], WordPart::Escaped(_, ';')), "{parts:?}");
    assert_eq!(
        tokens(src)[2..],
        [
            (TokenKind::Word, "a"),
            (TokenKind::Escape, "\\ "),
            (TokenKind::Word, "b"),
            (TokenKind::Escape, r"\;"),
            (TokenKind::Word, "c"),
        ],
        "tokens of {src:?}",
    );
}

#[test]
fn backslash_at_end_of_input_is_a_literal_backslash() {
    let src = "echo a\\";
    let parts = arg_parts(src);
    assert!(
        matches!(&parts[1], WordPart::Literal(s, t) if t == "\\" && text(src, *s) == "\\"),
        "{parts:?}",
    );
    assert_eq!(
        tokens(src).last(),
        Some(&(TokenKind::Escape, "\\")),
        "tokens of {src:?}"
    );
}

#[test]
fn backslash_newline_is_a_continuation_not_an_escape() {
    let src = "echo a\\\nb";
    let parts = arg_parts(src);
    assert_eq!(
        parts.len(),
        1,
        "the continuation joins the literal: {parts:?}"
    );
    assert!(
        matches!(&parts[0], WordPart::Literal(_, t) if t == "ab"),
        "{parts:?}"
    );
}

#[test]
fn single_quotes_keep_everything_including_newlines() {
    let src = "echo 'a\\ \"$x\n`b'";
    let parts = arg_parts(src);
    assert!(
        matches!(&parts[..], [WordPart::SingleQuoted(s, t)]
            if t == "a\\ \"$x\n`b" && text(src, *s) == argument(src)),
        "{parts:?}",
    );
    assert_eq!(
        tokens(src).last(),
        Some(&(TokenKind::SingleQuoted, argument(src))),
        "token"
    );
}

#[test]
fn open_single_quote_is_incomplete() {
    let error = first_error("echo 'a\nb");
    assert_eq!(error.kind, ErrorKind::Incomplete, "open single quote");
    assert_eq!(error.offset, 5, "the error points at the opening quote");
}

#[test]
fn double_quotes_quote_only_four_characters_with_a_backslash() {
    let src = r#"echo "\$ \` \" \\ \a \'""#;
    let parts = arg_parts(src);
    let [WordPart::DoubleQuoted(_, inner)] = &parts[..] else {
        panic!("one double-quoted part: {parts:?}");
    };
    let escaped: Vec<char> = inner
        .iter()
        .filter_map(|p| {
            if let WordPart::Escaped(_, c) = p {
                Some(*c)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(escaped, ['$', '`', '"', '\\'], "escapes in {inner:?}");
    assert!(
        inner
            .iter()
            .any(|p| matches!(p, WordPart::Literal(_, t) if t == " \\a \\'")),
        "a backslash before another character stays literal: {inner:?}",
    );
}

#[test]
fn double_quotes_span_newlines_and_join_continuations() {
    let src = "echo \"a\nb\\\nc\"";
    let parts = arg_parts(src);
    let [WordPart::DoubleQuoted(span, inner)] = &parts[..] else {
        panic!("one double-quoted part: {parts:?}");
    };
    assert_eq!(text(src, *span), argument(src), "span of the quoted part");
    assert!(
        matches!(&inner[..], [WordPart::Literal(_, t)] if t == "a\nbc"),
        "{inner:?}"
    );
}

#[test]
fn double_quote_tokens_split_quotes_and_text() {
    assert_eq!(
        tokens("echo \"a$b\"")[2..],
        [
            (TokenKind::DoubleQuote, "\""),
            (TokenKind::QuotedText, "a"),
            (TokenKind::Parameter, "$b"),
            (TokenKind::DoubleQuote, "\""),
        ],
        "tokens of a double-quoted word",
    );
}

#[test]
fn open_double_quote_is_incomplete() {
    let error = first_error("echo \"a $(b)");
    assert_eq!(error.kind, ErrorKind::Incomplete, "open double quote");
    assert_eq!(error.offset, 5, "the error points at the opening quote");
}

#[test]
fn dollar_single_quote_ends_at_the_first_unescaped_quote() {
    let src = r"echo $'a\'b\\' c";
    let words = words(src);
    assert_eq!(
        words.len(),
        3,
        "the quote after the escaped one closes: {words:?}"
    );
    assert!(
        matches!(&words[1].parts[..], [WordPart::DollarSingleQuoted(s, t)]
            if t == r"a\'b\\" && text(src, *s) == r"$'a\'b\\'"),
        "{:?}",
        words[1].parts,
    );
    assert_eq!(
        tokens(src)[2],
        (TokenKind::DollarSingleQuoted, r"$'a\'b\\'"),
        "token"
    );
}

#[test]
fn dollar_single_quote_keeps_escapes_and_newlines_as_written() {
    let parts = arg_parts("echo $'\\n\\x41\n'");
    assert!(
        matches!(&parts[..], [WordPart::DollarSingleQuoted(_, t)] if t == "\\n\\x41\n"),
        "{parts:?}",
    );
}

#[test]
fn dollar_single_quote_inside_double_quotes_is_literal() {
    let parts = arg_parts("echo \"$'a'\"");
    let [WordPart::DoubleQuoted(_, inner)] = &parts[..] else {
        panic!("one double-quoted part: {parts:?}");
    };
    assert!(
        matches!(&inner[..], [WordPart::Literal(_, t)] if t == "$'a'"),
        "{inner:?}"
    );
}

#[test]
fn open_dollar_single_quote_is_incomplete() {
    let error = first_error("echo $'a\\'");
    assert_eq!(
        error.kind,
        ErrorKind::Incomplete,
        "the escaped quote does not close it"
    );
    assert_eq!(error.offset, 5, "the error points at the dollar sign");
}

#[test]
fn dollar_that_starts_no_expansion_is_literal() {
    for (src, literal) in [
        ("echo a$", "a$"),
        ("echo $ b", "$"),
        ("echo $\"x\"", "$"),
        ("echo $=", "$="),
        ("echo $.", "$."),
        ("echo $\\x", "$"),
    ] {
        let parts = arg_parts(src);
        assert!(
            matches!(&parts[0], WordPart::Literal(_, t) if t.starts_with(literal)),
            "{src:?} must start with the literal {literal:?}: {parts:?}",
        );
    }
}

#[test]
fn dollar_before_double_quote_keeps_the_quoted_part() {
    let parts = arg_parts("echo $\"x\"");
    assert!(
        matches!(&parts[..], [WordPart::Literal(_, d), WordPart::DoubleQuoted(..)] if d == "$"),
        "{parts:?}",
    );
}

#[test]
fn quoted_and_unquoted_parts_make_one_word() {
    let words = words("echo a'b'\"c\"\\d");
    assert_eq!(words.len(), 2, "one word after echo: {words:?}");
    assert_eq!(words[1].parts.len(), 4, "four parts: {:?}", words[1].parts);
}
