use std::time::{Duration, Instant};
use std::{fs, thread};

use nix::fcntl::{Flock, FlockArg};

use super::{History, written};
use crate::shell::Shell;

/// Lines that the shell did not write in this form, or not at all, and the command that each one gives.
const ODD: &[(&[u8], Option<&str>)] = &[
    (br#"{"cmd":"one","cwd":"/","dur_ms":1,"exit":0,"sid":"s","t":1}"#, Some("one")),
    (
        br#"{"cmd":"a \"q\" \\\\ \n\t\u00e9 \ud83d\ude00 \u001b\\","cwd":"/\"\\","dur_ms":1,"exit":0,"sid":"s","t":1}"#,
        Some("a \"q\" \\\\ \n\t\u{e9} \u{1f600} \u{1b}\\"),
    ),
    ("{\"cmd\":\"é\",\"cwd\":\"/\u{fffd}\",\"dur_ms\":1,\"exit\":0,\"sid\":\"s\",\"t\":1}".as_bytes(), Some("é")),
    (b"{\"cmd\":\"x\",\"cwd\":\"/\xff\",\"dur_ms\":1,\"exit\":0,\"sid\":\"s\",\"t\":1}", None),
    (b"{\"cmd\":\"\xff\",\"cwd\":\"/\",\"dur_ms\":1,\"exit\":0,\"sid\":\"s\",\"t\":1}", None),
    (b"{\"cmd\":\"x\",\"cwd\":\"/\t\",\"dur_ms\":1,\"exit\":0,\"sid\":\"s\",\"t\":1}", None),
    (br#"{"cmd":"x","cwd":"\ud800","dur_ms":1,"exit":0,"sid":"s","t":1}"#, None),
    (br#"{"cmd":"x","cwd":"/","dur_ms":01,"exit":0,"sid":"s","t":1}"#, None),
    (br#"{"cmd":"float","cwd":"/","dur_ms":1.5,"exit":-1,"sid":"s","t":100000000000000000000}"#, Some("float")),
    (br#"{"cmd":"x","cwd":"/","dur_ms":1,"exit":0,"sid":"s","t":1}x"#, None),
    (br#"{"cmd":"x","cwd":"/","dur_ms":1,"exit":0,"sid":"s","t":1"#, None),
    (b"not json", None),
    (br#"{"cmd":1,"cwd":"/","dur_ms":1,"exit":0,"sid":"s","t":1}"#, None),
    (br#"{"cmd":"x"}"#, None),
    (br#"{"cmd":"short","sid":"s"}"#, Some("short")),
    (br#"{"cmd":"x","sid":"s","cmd":"twice"}"#, Some("twice")),
    (br#" { "t": 1, "sid": "s", "new": [{"cmd": 1}], "cmd": "order" } "#, Some("order")),
    (b"{\"cmd\":\"crlf\",\"cwd\":\"/\",\"dur_ms\":1,\"exit\":0,\"sid\":\"s\",\"t\":1}\r", Some("crlf")),
    (br#"{"cmd":"","cwd":"","dur_ms":0,"exit":255,"sid":"","t":0}"#, Some("")),
];

fn entry(cmd: &str, sid: &str) -> String {
    format!(r#"{{"cmd":"{cmd}","cwd":"/","dur_ms":1,"exit":0,"sid":"{sid}","t":1}}"#)
}

/// The list after a start, at each size of the history; then what other sessions append, once each.
#[test]
fn odd_lines_and_the_cap_give_the_same_list() {
    let data = std::env::temp_dir().join(format!("psh-history-{}", std::process::id()));
    let path = data.join("pumice/history");
    fs::create_dir_all(data.join("pumice")).expect("create folder");
    let mut sh = Shell::default();
    assert!(sh.set_var(b"XDG_DATA_HOME", data.to_str().expect("path").into()).is_ok());
    // The last line has no newline: a line that is still being written, until a compaction ends it.
    let tail = entry("tail", "s");
    let rows = [ODD, &[(tail.as_bytes(), Some("tail"))]].concat();
    let text = rows.iter().map(|row| row.0).collect::<Vec<_>>().join(&b'\n');
    let good: Vec<_> = rows.iter().filter_map(|row| Some((row.0, row.1?))).collect();
    let all = good.len();
    for size in [usize::MAX, all, all - 1, 2, 0] {
        fs::write(&path, &text).expect("write");
        assert!(sh.set_var(b"HISTSIZE", size.to_string().into()).is_ok());
        let kept = &good[all.saturating_sub(size)..];
        let mut want: Vec<_> = kept.iter().map(|row| row.1).collect();
        // A compaction keeps the lines as they were, and only those.
        let file: Vec<u8> = kept.iter().flat_map(|row| [row.0, b"\n"].concat()).collect();
        let mut history = History::open(&sh);
        let loaded = if size >= all { &want[..all - 1] } else { &want };
        assert_eq!(history.cmds, loaded, "size {size}");
        let now = fs::read(&path).expect("read");
        assert_eq!(now, if size >= all { text.clone() } else { file }, "size {size}");
        // The end of the open line, an entry of another session and one of this session.
        let more = format!("\n{}\n{}\n", entry("other", "o"), entry("mine", &history.sid));
        fs::write(&path, [now, more.into_bytes()].concat()).expect("write");
        history.sync();
        history.sync();
        want.push("other");
        assert_eq!(history.cmds, want, "size {size}");
    }
    fs::remove_dir_all(&data).expect("remove");
}

/// A session waits for the lock while another one replaces the file, or while the file is moved away: the
/// command goes into the file that has the name then.
#[test]
fn a_command_goes_into_the_file_that_replaced_the_old_one() {
    let path = std::env::temp_dir().join(format!("psh-replaced-{}", std::process::id()));
    let other = path.with_extension("other");
    for moved in [false, true] {
        let mut history = History { path: Some(path.clone()), ..History::default() };
        history.pending = "precious".into();
        let file = history.file().expect("open");
        let lock = Flock::lock(file, FlockArg::LockExclusive).expect("lock");
        let adds = thread::spawn(move || history.add(0, Duration::ZERO));
        // This test has the file open once; the second time is the session, which can not have the lock.
        let is_path = |fd: &fs::DirEntry| fs::read_link(fd.path()).is_ok_and(|to| to == path);
        let fds = || fs::read_dir("/proc/self/fd").expect("fds").flatten();
        let start = Instant::now();
        while fds().filter(is_path).count() < 2 {
            assert!(start.elapsed() < Duration::from_secs(10), "the session opens the file");
            thread::yield_now();
        }
        if moved {
            fs::rename(&path, &other).expect("move away");
        } else {
            fs::write(&other, "").expect("write");
            fs::rename(&other, &path).expect("replace");
        }
        drop(lock);
        adds.join().expect("add");
        let text = fs::read_to_string(&path).unwrap_or_default();
        assert!(text.contains("precious"), "moved: {moved}");
        fs::remove_file(&path).expect("remove");
    }
    fs::remove_file(&other).expect("remove");
}

/// What the shell writes takes the short way; other forms give the same or go to the JSON parser.
#[test]
fn the_short_way_reads_what_the_shell_writes() {
    let short = written(entry(r#"echo \"a\" \\ \n"#, "7-1").as_bytes());
    assert_eq!(short, Some(("echo \"a\" \\ \n".to_owned(), "7-1".to_owned())));
    for &(line, want) in ODD {
        let got = written(line).map(|(cmd, _)| cmd);
        assert!(got.is_none() || got.as_deref() == want, "{}", String::from_utf8_lossy(line));
    }
}
