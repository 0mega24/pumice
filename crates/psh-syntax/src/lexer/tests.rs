use super::Parser;

#[test]
fn progress_accepts_a_step_that_consumed_input() {
    let mut parser = Parser::new("ab", 1);
    assert!(parser.progress(0).is_ok(), "one byte was consumed");
    assert!(parser.errors.is_empty(), "no error is recorded");
}

#[test]
fn progress_stops_a_step_that_consumed_nothing() {
    let mut parser = Parser::new("ab", 1);
    assert!(parser.progress(1).is_err(), "no byte was consumed");
    assert_eq!(parser.errors.len(), 1, "the error is recorded");
}
