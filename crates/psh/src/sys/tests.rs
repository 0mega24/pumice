use nix::sys::memfd::{MFdFlags, memfd_create};

use super::*;

#[test]
fn error_kinds_are_told_apart() {
    let invalid = io::Error::from(Errno::EINVAL);
    let bad_fd = io::Error::from(Errno::EBADF);
    assert!(is_invalid(&invalid), "EINVAL is invalid");
    assert!(!is_invalid(&bad_fd), "EBADF is not invalid");
    assert!(is_bad_fd(&bad_fd), "EBADF is a bad fd");
    assert!(!is_bad_fd(&invalid), "EINVAL is not a bad fd");
    assert_eq!(error_text(&Errno::ENOMEM.into()), "Cannot allocate memory", "the text of libc");
}

/// Each group here has no process for the function. Number 0 only looks: no signal is sent.
#[test]
fn a_group_that_is_none_gets_no_signal() {
    // Another process, so that `kill(-1)` would find one also alone in a namespace. It is in the group of
    // the test, so its ID is no group.
    let mut other = std::process::Command::new("cat");
    let mut other = other.stdin(std::process::Stdio::piped()).spawn().expect("start cat");
    let id = i32::try_from(other.id()).expect("a process ID");
    for group in [0, 1, -1, id] {
        let found = kill_group(group, 0).map_err(|err| err.raw_os_error());
        assert_eq!(found, Err(Some(nix::libc::ESRCH)), "{group}");
    }
    assert!(kill(id, 0).is_ok(), "the other process runs");
    drop(other.stdin.take());
    assert!(other.wait().is_ok_and(|status| status.success()), "cat ends with its input");
}

// A socket and a block device can not be made in a suite case without a tool or root.
#[test]
fn file_test_tells_sockets_and_block_devices() {
    use std::os::unix::fs::FileTypeExt;

    let dir = std::env::temp_dir().join(format!("psh-file-test-{}", pid()));
    std::fs::create_dir_all(&dir).expect("make the scratch folder");
    let path = dir.join("socket");
    let listener = std::os::unix::net::UnixListener::bind(&path).expect("bind a socket");
    let name = path.as_os_str().as_bytes();
    assert!(file_test(b'S', name), "a socket is a socket");
    assert!(!file_test(b'b', name), "a socket is not a block device");
    drop(listener);
    std::fs::remove_dir_all(&dir).expect("remove the scratch folder");

    let block = std::fs::read_dir("/dev")
        .expect("read /dev")
        .flatten()
        .find(|entry| entry.metadata().is_ok_and(|meta| meta.file_type().is_block_device()));
    if let Some(device) = block {
        assert!(file_test(b'b', device.path().as_os_str().as_bytes()), "a block device");
    }
}

#[test]
fn is_tty_tells_a_terminal_from_a_pipe() {
    let pty = nix::pty::openpty(None, None).expect("open a pseudo terminal");
    assert!(is_tty(pty.slave.as_raw_fd()), "the slave side is a terminal");
    let (read_end, _write_end) = pipe2(OFlag::O_CLOEXEC).expect("make a pipe");
    assert!(!is_tty(read_end.as_raw_fd()), "a pipe is not a terminal");
}

#[test]
fn seconds_and_microseconds_make_microseconds() {
    assert_eq!(micros(3, 5), 3_000_005);
    assert_eq!(micros(0, 7), 7);
}

#[test]
fn cpu_times_grow_with_work() {
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(100) {
        std::hint::black_box(0);
    }
    let [own, _] = cpu_times();
    assert!(own[0] + own[1] > 10_000, "cpu time {own:?}");
}

#[test]
fn floats_are_read_and_written_as_c_does() {
    assert_eq!(parse_float(b" 2.5x"), (2.5, 4, false), "the count has the blank");
    assert_eq!(
        format_float(b"+'0", -8, 2, b'e', 2.5).unwrap_or_default(),
        b"+2.50e+00",
        "a bad flag is dropped"
    );
    assert_eq!(
        format_float(b"", -6, -1, b'g', 2.5).unwrap_or_default(),
        b"2.5   ",
        "a negative width fills right"
    );
    assert_eq!(format_float(b"", 0, 0, b's', 2.5).unwrap_or_default(), b"", "no float conversion");
}

#[test]
fn a_mark_is_seen_after_it_is_written() {
    let (read, write) = pipe().expect("pipe");
    assert!(!marked(read.as_fd()), "an empty pipe has no mark");
    mark(write.as_fd());
    assert!(marked(read.as_fd()), "a written byte is a mark");
}

/// Shell code on a thread: the limit is the end of the stack of that thread.
#[test]
fn endless_recursion_on_a_thread_is_an_error() {
    let run = || {
        let mut sh = crate::shell::Shell::default();
        crate::script::run_command_string(&mut sh, "f() { f; }; f; exit 3")
    };
    for size in [1 << 20, 4 << 20] {
        let thread = std::thread::Builder::new().stack_size(size).spawn(run);
        assert_eq!(thread.expect("start a thread").join().expect("no panic"), 1, "{size}");
    }
}

/// A shell that was killed while it looked for the limit does not hold the others for ever.
#[test]
fn a_look_for_the_limit_waits_with_a_bound() {
    for (before, looks, after) in
        [(FREE, true, LOOKING), (LOOKING, true, LOOKING), (OVER, false, OVER)]
    {
        let (state, clock) = (AtomicU8::new(before), Instant::now());
        assert_eq!((may_look(&state), state.into_inner()), (looks, after), "{before}");
        assert_eq!(clock.elapsed() >= Duration::from_secs(1), before == LOOKING, "{before}");
    }
}

/// The offset after each read is the end of what the read gave. A file of `/proc` and a pipe give one byte.
#[test]
fn a_read_to_a_delimiter_takes_no_byte_too_many() {
    let mut file = File::from(memfd_create(c"lines", MFdFlags::MFD_CLOEXEC).expect("make a file"));
    file.write_all(b"one\ntwo\n\nlong last").expect("write the file");
    let (read, input) = pipe().expect("pipe");
    write(&input, b"ab").expect("write to the pipe");
    let proc = File::open("/proc/self/status").expect("open a file of /proc");
    let sizes = [file.as_fd(), read.as_fd(), proc.as_fd()].map(line_block);
    assert_eq!(sizes, [LINE_BLOCK, 1, 1], "only a file on a disk is read in blocks");

    lseek(&file, 0, Whence::SeekSet).expect("seek to the start");
    let mut buf = [0; 5];
    for (want, end) in
        [("one\n", 4), ("two\n", 8), ("\n", 9), ("long ", 14), ("last", 18), ("", 18)]
    {
        let got = read_until(file.as_fd(), &mut buf, Some(b'\n')).expect("read the file");
        assert_eq!(buf.get(..got), Some(want.as_bytes()), "{want:?}");
        assert_eq!(lseek(&file, 0, Whence::SeekCur), Ok(end), "the offset after {want:?}");
    }
    lseek(&file, 0, Whence::SeekSet).expect("seek to the start");
    assert_eq!(
        read_until(file.as_fd(), &mut buf, None).ok(),
        Some(5),
        "no delimiter: all that fits"
    );
    for (size, want) in [(1, b"a"), (5, b"b")] {
        let got = read_until(read.as_fd(), buf.get_mut(..size).expect("a part"), Some(b'\n'));
        assert_eq!((got.ok(), buf.get(..1)), (Some(1), Some(&want[..])), "a pipe, {size}");
    }
}
