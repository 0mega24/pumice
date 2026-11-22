use crate::common::{check, show};

#[test]
fn trees() {
    check(show, &[("", ""), ("echo 'a", "! 1:6 Incomplete unterminated single quote")]);
}
