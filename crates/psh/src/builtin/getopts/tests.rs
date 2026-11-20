use super::*;

#[test]
fn a_place_after_the_end_of_the_word_starts_the_word_again() {
    // The positional parameters can change between two calls.
    let words = vec![b"-a".to_vec()];
    let next = step(b"a", &words, 1, 2);
    assert_eq!((next.value, next.word, next.at, next.end), (b'a', 2, 0, false));
}

#[test]
fn a_group_keeps_its_place() {
    let words = vec![b"-ab".to_vec()];
    let first = step(b"ab", &words, 1, 0);
    assert_eq!((first.value, first.word, first.at), (b'a', 1, 2));
    let second = step(b"ab", &words, first.word, first.at);
    assert_eq!((second.value, second.word, second.at), (b'b', 2, 0));
}
