use psh_syntax::{Program, Span, SyntaxError, Token, TokenKind, parse};

/// The text of `span` in `src`.
pub(crate) fn text(src: &str, span: Span) -> &str {
    src.get(span.start..span.end)
        .expect("span must be in the source")
}

/// Asserts that the tokens cover `src` with no gap and no overlap.
pub(crate) fn assert_lossless(src: &str, tokens: &[Token]) {
    let mut pos = 0;
    for token in tokens {
        assert_eq!(
            token.span.start, pos,
            "token {token:?} must start where the last one ended"
        );
        assert!(
            token.span.end > token.span.start,
            "token {token:?} must not be empty"
        );
        pos = token.span.end;
    }
    assert_eq!(
        pos,
        src.len(),
        "tokens of {src:?} must reach the end of input"
    );
}

/// Parses `src`, asserts that it has no error and is lossless, and gives the program.
pub(crate) fn parse_ok(src: &str) -> Program {
    let parse = parse(src);
    assert_lossless(src, &parse.tokens);
    assert!(
        parse.errors.is_empty(),
        "{src:?} must parse, got {:?}",
        parse.errors
    );
    parse.program
}

/// Parses `src`, asserts that it is lossless and has an error, and gives the first error.
pub(crate) fn first_error(src: &str) -> SyntaxError {
    let parse = parse(src);
    assert_lossless(src, &parse.tokens);
    parse
        .errors
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("{src:?} must have an error"))
}

/// The kind and text of each token of `src`.
pub(crate) fn tokens(src: &str) -> Vec<(TokenKind, &str)> {
    let parse = parse(src);
    assert_lossless(src, &parse.tokens);
    parse
        .tokens
        .iter()
        .map(|t| (t.kind, text(src, t.span)))
        .collect()
}
