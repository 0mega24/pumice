use super::*;

// A client of another user can not be made without root.
#[test]
fn only_the_user_of_the_shell_is_allowed() {
    for (peer, want) in [(1000, true), (1001, false), (0, false)] {
        assert_eq!(allowed(peer, 1000), want, "user {peer}");
    }
}
