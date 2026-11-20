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

#[test]
fn cpu_times_grow_with_work() {
    let start = std::time::Instant::now();
    while start.elapsed() < std::time::Duration::from_millis(100) {
        std::hint::black_box(0);
    }
    let [own, _] = cpu_times();
    assert!(own[0] + own[1] > 10_000, "cpu time {own:?}");
}
