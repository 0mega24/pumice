use crate::common::{check, show, tokens};

#[test]
fn trees() {
    check(show, &[("", ""), ("echo 'a", "! 1:6 Incomplete unterminated single quote")]);
}

const TOKENS_OF_OPERATORS_BLANKS_AND_COMMENTS: &[(&str, &str)] = &[
];

#[test]
fn tokens_of_operators_blanks_and_comments() {
    check(tokens, TOKENS_OF_OPERATORS_BLANKS_AND_COMMENTS);
}
