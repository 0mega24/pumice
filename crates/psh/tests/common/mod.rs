//! Helpers of the black-box tests: the binary, run helpers and a scratch folder.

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
        if mode & 0o111 == 0 {
            fs::write(&path, text).expect("write file");
        } else {
            // A child writes a program: a fork in another test thread copies a descriptor that this
            // process writes with, and the program can not start (ETXTBSY) until that child execs.
            adopt_orphans();
            let mut tee = Command::new("tee");
            let mut tee = tee.arg(&path).stdin(Stdio::piped()).stdout(Stdio::null()).spawn();
            let tee = tee.as_mut().expect("start tee");
            tee.stdin.take().expect("stdin is piped").write_all(text).expect("write file");
            assert!(tee.wait().expect("wait for tee").success(), "write {name}");
        }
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

/// Makes the test process the reaper of its orphans and starts the guard, once; call it before a
/// process starts. A script that runs `kill $PPID` after its parent ended then signals the test,
/// never the user's session manager.
pub(crate) fn adopt_orphans() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        nix::sys::prctl::set_child_subreaper(true).expect("become a child subreaper");
        guard();
    });
}

/// Ends the processes that the test leaves, also when it fails or nextest kills it, which runs no
/// `Drop`. A shell in its own process group reads a pipe that closes when the test process ends, then
/// kills each process that has the attempt ID of the test in its environment, also in a new session.
// shortcut: no guard without nextest (`cargo test` in the nix sandbox, which ends all processes of
// a build) and none for a process that clears its environment; use a PID namespace if one gets out.
fn guard() {
    use std::os::unix::process::CommandExt;

    // The pipe must stay open until the process ends.
    static GUARD: std::sync::OnceLock<std::process::Child> = std::sync::OnceLock::new();
    const SCRIPT: &str = r#"cat >/dev/null
        while found=$(grep -lazxF "NEXTEST_ATTEMPT_ID=$1" /proc/[0-9]*/environ 2>/dev/null); [ "$found" ]; do
            for p in $found; do p=${p#/proc/}; kill -s KILL "${p%/environ}"; done
        done"#;
    let Ok(id) = std::env::var("NEXTEST_ATTEMPT_ID") else { return };
    let guard = Command::new("sh")
        .args(["-c", SCRIPT, "sh", &id])
        .env_remove("NEXTEST_ATTEMPT_ID")
        .process_group(0)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start the guard");
    let _first = GUARD.set(guard);
}

/// Reaps the ended orphans in the session that `leader` leads, so that `kill -0` in a script sees
/// that they are gone. The test reaps `leader` itself. Gives whether a process of the session is
/// left.
fn reap_session(leader: u32) -> bool {
    let (test, session) = (std::process::id().to_string(), leader.to_string());
    let mut left = false;
    for entry in fs::read_dir("/proc").expect("/proc").flatten() {
        let Ok(pid) = entry.file_name().to_string_lossy().parse::<i32>() else { continue };
        let stat = fs::read_to_string(entry.path().join("stat")).unwrap_or_default();
        // After the name: state, parent, process group, session.
        let Some((_, rest)) = stat.rsplit_once(") ") else { continue };
        let fields: Vec<&str> = rest.split(' ').take(4).collect();
        let [state, parent, _, sid] = fields[..] else { continue };
        if sid == session {
            left = true;
            if state == "Z" && parent == test && pid.cast_unsigned() != leader {
                // The only error: the process is gone.
                let _ = nix::sys::wait::waitpid(nix::unistd::Pid::from_raw(pid), None);
            }
        }
    }
    left
}

/// Runs `command` with no input. Without a `HOME` of the caller, psh reads no startup file of the user.
pub(crate) fn run_with(command: &mut Command) -> Output {
    adopt_orphans();
    if !command.get_envs().any(|(key, _)| key == "HOME") {
        command.env("HOME", "/nonexistent").env_remove("XDG_CONFIG_HOME").env_remove("ENV");
    }
    command.stdin(Stdio::null()).output().expect("command must start")
}

/// Runs `psh flags -c script` in `dir` with no input. A hung command fails the test after 15 s.
pub(crate) fn run_in(dir: &TempDir, flags: &[&str], script: &str) -> Output {
    run_with(
        Command::new("timeout")
            .args(["-s", "KILL", "15", PSH])
            .args(flags)
            .args(["-c", script])
            .env("HOME", &dir.0)
            .current_dir(&dir.0),
    )
}

/// Runs `psh args` with `input` on standard input.
pub(crate) fn psh_stdin(args: &[&str], input: &[u8]) -> Output {
    run_stdin(Command::new(PSH).args(args).env("HOME", "/nonexistent"), input)
}

/// Runs `command` with `input` on standard input and collects its output.
pub(crate) fn run_stdin(command: &mut Command, input: &[u8]) -> Output {
    adopt_orphans();
    let mut child = command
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
            .env("HOME", &dir.0)
            .current_dir(&dir.0),
    )
}

/// A psh on the slave side of a pseudo-terminal: the test types keys on the master side and reads
/// what the terminal shows.
pub(crate) struct Pty {
    master: fs::File,
    child: std::process::Child,
    output: std::sync::mpsc::Receiver<Vec<u8>>,

    /// The output that the last `expect` did not consume.
    seen: Vec<u8>,
}

/// How long `Pty` waits for a text or for psh to end. Less than the nextest limit (20 s), so that
/// the panic message shows the output. A row takes 0.1 s alone, and a loaded host is far slower.
const PTY_WAIT: std::time::Duration = std::time::Duration::from_secs(10);

impl Pty {
    /// Starts `psh` with no operands in `dir`, with `HOME` set to it, `XDG_CONFIG_HOME` and
    /// `XDG_DATA_HOME` to its `config` and `data` folders, `ENV` to `$HOME/env` (not expanded) and
    /// `PSH` to its path. A login shell reads `etc-profile` in `dir` (with the feature
    /// `test-hooks`). The terminal is the controlling terminal of a new session, as for a login
    /// shell, so that job control works.
    pub(crate) fn start(dir: &TempDir) -> Self {
        Self::start_as(dir, PSH, &[])
    }

    /// Like `start`, with `arg0` as the name of the shell and `envs` added to its environment.
    pub(crate) fn start_as(dir: &TempDir, arg0: &str, envs: &[(&str, &str)]) -> Self {
        Self::start_with(dir, arg0, envs, &[])
    }

    /// Like `start_as`, with the arguments `flags`.
    pub(crate) fn start_with(
        dir: &TempDir,
        arg0: &str,
        envs: &[(&str, &str)],
        flags: &[&str],
    ) -> Self {
        use std::os::unix::process::CommandExt;

        adopt_orphans();
        // Without a startup file the shell prints a hint that no row waits for.
        let config = dir.0.join("config/pumice/config.lua");
        if !config.exists() && !dir.0.join(".pshrc").exists() {
            fs::create_dir_all(config.parent().expect("parent")).expect("folder");
            fs::write(&config, "").expect("write");
        }
        let pty = nix::pty::openpty(None, None).expect("open a pseudo-terminal");
        // psh must not get the master: after a test that panics, it would keep its own terminal open
        // and never get the hangup, so it would run on after the test.
        let cloexec = nix::fcntl::FcntlArg::F_SETFD(nix::fcntl::FdFlag::FD_CLOEXEC);
        let _flags = nix::fcntl::fcntl(&pty.master, cloexec).expect("close the master on exec");
        let slave = fs::File::from(pty.slave);
        let mut command = Command::new(PSH);
        // A terminal that is not `dumb` gets the kitty query, so a test asks for it with `TERM`.
        // A test makes no socket in the runtime folder of the user.
        command.env_remove("XDG_RUNTIME_DIR");
        command.arg0(arg0).args(flags).env("TERM", "dumb").envs(envs.iter().copied());
        #[expect(unsafe_code, reason = "the child makes the terminal its controlling terminal")]
        // SAFETY: setsid, ioctl and close_range are async-signal-safe and touch no memory of the parent.
        unsafe {
            command.pre_exec(|| {
                // The terminals of the other tests in this process would else stay open in psh, at
                // descriptor numbers that a row names (100). CLOEXEC keeps the pipe of `spawn`.
                const CLOSE_RANGE_CLOEXEC: nix::libc::c_uint = 4;
                let range = nix::libc::syscall(
                    nix::libc::SYS_close_range,
                    3,
                    u32::MAX,
                    CLOSE_RANGE_CLOEXEC,
                );
                if range == -1 {
                    return Err(std::io::Error::last_os_error());
                }
                nix::unistd::setsid()?;
                if nix::libc::ioctl(0, nix::libc::TIOCSCTTY, 0) == -1 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let child = command
            .stdin(slave.try_clone().expect("copy the slave"))
            .stdout(slave.try_clone().expect("copy the slave"))
            .stderr(slave)
            .current_dir(&dir.0)
            .env("HOME", &dir.0)
            .env("XDG_CONFIG_HOME", dir.0.join("config"))
            .env("XDG_DATA_HOME", dir.0.join("data"))
            .env("ENV", "$HOME/env")
            .env("PSH_TEST_ETC_PROFILE", dir.0.join("etc-profile"))
            .env("PSH", PSH)
            .env_remove("PS1")
            .env_remove("PS2")
            .spawn()
            .expect("psh must start");
        // psh leads the session of all that it starts.
        let leader = child.id();
        drop(std::thread::spawn(move || {
            let leader_entry = PathBuf::from(format!("/proc/{leader}"));
            loop {
                // A scan lists `/proc` before it reads it, so it can miss a process that started
                // after the list when the leader ends before its read. Only a scan that starts after
                // the leader is gone can end the thread.
                let leads = leader_entry.exists();
                if !reap_session(leader) && !leads {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        }));
        let master = fs::File::from(pty.master);
        let mut reader = master.try_clone().expect("copy the master");
        let (send, output) = std::sync::mpsc::channel();
        drop(std::thread::spawn(move || {
            let mut buf = [0_u8; 4096];
            // EIO when the last slave descriptor closes.
            while let Ok(n @ 1..) = std::io::Read::read(&mut reader, &mut buf) {
                if send.send(buf[..n].to_vec()).is_err() {
                    break;
                }
            }
        }));
        Self { master, child, output, seen: Vec::new() }
    }

    /// Gives the terminal `cols` columns; the shell gets SIGWINCH.
    pub(crate) fn resize(&self, cols: u16) {
        use std::os::fd::AsRawFd;

        let size = nix::libc::winsize { ws_row: 24, ws_col: cols, ws_xpixel: 0, ws_ypixel: 0 };
        #[expect(unsafe_code, reason = "ioctl has no safe wrapper")]
        // SAFETY: TIOCSWINSZ reads one `winsize` from a valid pointer.
        let status =
            unsafe { nix::libc::ioctl(self.master.as_raw_fd(), nix::libc::TIOCSWINSZ, &size) };
        assert_eq!(status, 0, "set the terminal size");
    }

    /// The process id of psh.
    pub(crate) fn pid(&self) -> u32 {
        self.child.id()
    }

    pub(crate) fn send(&mut self, keys: impl AsRef<[u8]>) {
        self.master.write_all(keys.as_ref()).expect("type the keys");
    }

    /// Reads the output until it holds `text`, and consumes it with what is before it. Gives what
    /// was before it. The switches of bracketed paste (`CSI ? 2004 h` and `l`) are dropped from the
    /// output, unless `text` has one: a row that names them sees them.
    pub(crate) fn expect(&mut self, text: &str) -> String {
        let deadline = std::time::Instant::now() + PTY_WAIT;
        let drop_paste = !text.contains("\x1b[?2004");
        loop {
            if drop_paste {
                for switch in [b"\x1b[?2004h", b"\x1b[?2004l"] {
                    while let Some(at) = self.seen.windows(8).position(|w| w == switch) {
                        self.seen.drain(at..at + 8);
                    }
                }
            }
            if let Some(at) = self.seen.windows(text.len()).position(|w| w == text.as_bytes()) {
                let before = self.seen.drain(..at + text.len()).take(at).collect::<Vec<u8>>();
                return String::from_utf8_lossy(&before).into_owned();
            }
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            match self.output.recv_timeout(left) {
                Ok(bytes) => self.seen.extend(bytes),
                Err(err) => {
                    panic!("{err}: no {text:?} in {:?}", String::from_utf8_lossy(&self.seen))
                }
            }
        }
    }

    /// Types Ctrl-D until psh ends. Gives its exit status. Checks that psh put the terminal back
    /// in its old mode.
    pub(crate) fn finish(mut self) -> i32 {
        use nix::sys::termios::{LocalFlags, tcgetattr};

        let deadline = std::time::Instant::now() + PTY_WAIT;
        let mut again = std::time::Instant::now();
        let status = loop {
            // A Ctrl-D that comes while a command runs is taken by the old mode, not by psh; one
            // that comes after psh ends has no reader. The end of psh is seen sooner than that.
            if std::time::Instant::now() >= again {
                drop(self.master.write_all(b"\x04"));
                again += std::time::Duration::from_millis(20);
            }
            if let Some(status) = self.child.try_wait().expect("wait for psh") {
                break status;
            }
            if std::time::Instant::now() > deadline {
                drop(self.child.kill());
                panic!("psh did not end; output {:?}", String::from_utf8_lossy(&self.seen));
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        };
        let mode = tcgetattr(&self.master).expect("read the terminal mode");
        let cooked = LocalFlags::ICANON | LocalFlags::ECHO | LocalFlags::ISIG;
        assert!(mode.local_flags.contains(cooked), "terminal mode after exit {mode:?}");
        status.code().expect("psh ends with a status")
    }
}
