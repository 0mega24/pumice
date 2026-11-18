//! Helpers of the black-box tests: the binary, run helpers and a temporary folder.

use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

pub(crate) const PSH: &str = env!("CARGO_BIN_EXE_psh");

/// A new empty folder that is removed when the value is dropped.
pub(crate) struct TempDir(pub(crate) PathBuf);

impl TempDir {
    pub(crate) fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("psh-test-{}-{n}", std::process::id()));
        fs::create_dir_all(&path).expect("temp folder");
        Self(path)
    }

    pub(crate) fn file(&self, name: &str, text: &[u8], mode: u32) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, text).expect("write file");
        fs::set_permissions(&path, fs::Permissions::from_mode(mode)).expect("chmod");
        path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        drop(fs::remove_dir_all(&self.0));
    }
}

pub(crate) fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

pub(crate) fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// Runs `command` with no input.
pub(crate) fn run_with(command: &mut Command) -> Output {
    command.stdin(Stdio::null()).output().expect("command must start")
}

/// Runs `psh flags -c script` in `dir` with no input. A hung command fails the test after 5 s.
pub(crate) fn run_in(dir: &TempDir, flags: &[&str], script: &str) -> Output {
    run_with(
        Command::new("timeout")
            .args(["-s", "KILL", "5", PSH])
            .args(flags)
            .args(["-c", script])
            .current_dir(&dir.0),
    )
}

/// Runs `psh args` with `input` on standard input.
pub(crate) fn psh_stdin(args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new(PSH)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("psh must start");
    let written = child.stdin.take().expect("stdin is piped").write_all(input);
    // psh can exit before it reads all of the input, for example on a usage error.
    if let Err(err) = written {
        assert_eq!(err.kind(), std::io::ErrorKind::BrokenPipe, "write to psh: {err}");
    }
    child.wait_with_output().expect("psh must end")
}

/// One row of a table of script runs: the script, the exact standard output, the exit status and
/// a text that standard error must contain.
pub(crate) type Row = (&'static str, &'static str, i32, &'static str);

/// Runs each row's script with `psh -c` in a new folder with the given options.
pub(crate) fn check_rows(flags: &[&str], rows: &[Row]) {
    for &(script, want_out, want_status, want_err) in rows {
        let out = run_in(&TempDir::new(), flags, script);
        assert_eq!(stdout(&out), want_out, "stdout of {script:?}");
        assert_eq!(out.status.code(), Some(want_status), "status of {script:?}");
        assert!(stderr(&out).contains(want_err), "stderr of {script:?}: {}", stderr(&out));
    }
}

/// Runs `script` with `bash -c 'ulimit ... && exec psh -c script'`, in a new folder.
pub(crate) fn run_limited(ulimit: &str, script: &str) -> Output {
    let dir = TempDir::new();
    run_with(
        Command::new("bash")
            .args(["-c", &format!("ulimit {ulimit} && exec \"$0\" -c \"$1\""), PSH, script])
            .current_dir(&dir.0),
    )
}
