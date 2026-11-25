use super::*;

// The suite compares only whether standard error has text, not the text.
#[test]
fn an_error_names_the_word_before_the_unexpected_one() {
    let words = |list: &[&str]| list.iter().map(|w| w.as_bytes().to_vec()).collect::<Vec<_>>();
    assert_eq!(
        evaluate(&mut Shell::default(), &words(&["a", "b"])),
        Err("a: unexpected operator".to_owned())
    );
}
