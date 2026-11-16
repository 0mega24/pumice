use psh_syntax::{ErrorKind, TokenKind};

use crate::common::{first_error, parse_ok, tokens};

#[test]
fn tokens_cover_blanks_comments_and_continuations() {
    let src = "a\\\nb  # note\n\tc";
    assert_eq!(
        tokens(src),
        [
            (TokenKind::Word, "a"),
            (TokenKind::LineContinuation, "\\\n"),
            (TokenKind::Word, "b"),
            (TokenKind::Blank, "  "),
            (TokenKind::Comment, "# note"),
            (TokenKind::Newline, "\n"),
            (TokenKind::Blank, "\t"),
            (TokenKind::Word, "c"),
        ],
        "tokens of {src:?}",
    );
}

#[test]
fn empty_input_has_no_command() {
    assert!(parse_ok("").commands.is_empty(), "empty input has no command");
}

#[test]
fn open_quote_is_incomplete() {
    assert_eq!(first_error("echo 'a").kind, ErrorKind::Incomplete, "open quote");
}
