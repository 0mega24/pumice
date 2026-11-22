use super::*;

#[test]
fn a_place_after_the_end_of_the_word_starts_the_word_again() {
    // The positional parameters can change between two calls.
    let words = vec![b"-a".to_vec()];
    let next = step(b"a", &words, 1, 2);
    assert_eq!((next.value, next.word, next.at, next.end), (b'a', 2, 0, false));
}
