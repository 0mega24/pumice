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
fn cpu_times_count_microseconds() {
    let start = std::time::Instant::now();
    while start.elapsed() < std::time::Duration::from_millis(1300) {
        std::hint::black_box(0);
    }
    let [own, _] = cpu_times();
    let used = own[0] + own[1];
    assert!((1_000_000..60_000_000).contains(&used), "cpu time {used}");
}
