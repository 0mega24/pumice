use super::*;

#[test]
fn error_kinds_are_told_apart() {
    let invalid = io::Error::from(Errno::EINVAL);
    let bad_fd = io::Error::from(Errno::EBADF);
    assert!(is_invalid(&invalid), "EINVAL is invalid");
    assert!(!is_invalid(&bad_fd), "EBADF is not invalid");
    assert!(is_bad_fd(&bad_fd), "EBADF is a bad fd");
    assert!(!is_bad_fd(&invalid), "EINVAL is not a bad fd");
}

#[test]
fn seconds_and_microseconds_make_microseconds() {
    assert_eq!(micros(3, 5), 3_000_005);
    assert_eq!(micros(0, 7), 7);
}
