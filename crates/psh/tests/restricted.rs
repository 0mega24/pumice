//! Restricted mode: the triggers, the checks of the policy files, the selection and the refusals.

#![cfg(test)]

#[expect(dead_code, reason = "each test file uses a part of the helpers")]
mod common;

use common::{PSH, TempDir, stderr, stdout};
use std::os::unix::process::CommandExt as _;
use std::process::Command;

/// `a` is selected by name only; `any` always matches. Both can be interactive.
const BOTH: &str = "profile.a.interactive=true\nprofile.any={match={},interactive=true}";

/// Makes the folder of a row, which is `HOME` and the policy root. `files` is the text of
/// `restricted.toml`, empty for `BOTH`, or after `$ ` the `sh` commands that change the folder.
fn folder(files: &str) -> TempDir {
    let dir = TempDir::new();
    let (policy, setup) = files.strip_prefix("$ ").map_or((files, ""), |setup| ("", setup));
    let id = |flag| stdout(&common::run_with(Command::new("id").arg(flag))).trim().to_owned();
    let policy = if policy.is_empty() { BOTH } else { policy };
    let policy = policy.replace("$USER", &id("-un")).replace("$GROUP", &id("-gn"));
    dir.file("restricted.toml", policy.as_bytes(), 0o644);
    dir.file(".pshrc", b"echo rc-was-read\n", 0o644);
    let setup = format!("umask 022; chmod 755 .; {setup}");
    let made = common::run_with(Command::new("sh").args(["-ec", &setup]).current_dir(&dir.0));
    assert!(made.status.success(), "{setup}: {}", stderr(&made));
    dir
}

/// The files, the command (`VAR=value` words, `argv[0]`, arguments, and after ` -c ` the script;
/// `TTY=1` gives a terminal as input), the exit status and a part of the output.
type Row = (&'static str, &'static str, i32, &'static str);

fn check((files, line, status, want): Row) {
    let dir = folder(files);
    let (head, script) = line.split_once(" -c ").map_or((line, None), |(h, s)| (h, Some(s)));
    let (envs, argv): (Vec<_>, Vec<_>) = head.split(' ').partition(|word| word.contains('='));
    let mut command = Command::new(PSH);
    command.arg0(argv[0]).args(&argv[1..]).args(script.iter().flat_map(|s| ["-c", s]));
    command.env_remove("SSH_CONNECTION").env_remove("SSH_ORIGINAL_COMMAND").current_dir(&dir.0);
    command.env("HOME", &dir.0).env("PSH_TEST_POLICY_ROOT", &dir.0);
    command.envs(envs.iter().filter_map(|env| env.split_once('=')));
    let pty = nix::pty::openpty(None, None).expect("open a pseudo-terminal");
    if envs.contains(&"TTY=1") {
        command.stdin(pty.slave);
    }
    common::adopt_orphans();
    let out = command.output().expect("psh must run");
    let (what, text) = (format!("{files:?} {line:?}"), stdout(&out) + &stderr(&out));
    assert_eq!(out.status.code(), Some(status), "status of {what}: {text}");
    assert!(text.contains(want), "no {want:?} for {what}: {text}");
    assert!(!text.contains("rc-was-read") && !text.contains("hunter2"), "{what}: {text}");
}

#[cfg(debug_assertions)]
#[test]
fn policy() {
    const ON: &str = "restricted      on";
    const JSON: &str = r#""kind":"restricted","line":0,"message":"no profile `z`","status":1"#;
    const FULL: &str = r#"
        [profile.b]
        match = { user = ["$USER"], group = ["$GROUP"], ssh = false, tty = false, ssh_command = false }
        commands = [{ path = "/usr/bin/rsync", args = ["--server", "*"] }, { path = "/bin/true" }]
        paths = { read = ["/srv/data"], write = ["/tmp"] }
        env = { keep = ["LANG"], set = { PATH = "/usr/bin" } }
        pipes = false
        layers = { landlock = "required", seccomp = "default", net = false, tmp = "private" }
        [profile.c]
        layers = { landlock = "off", seccomp = "off", net = true, tmp = "shared" }
        [profile.d]
        layers = { landlock = "best-effort", seccomp = "strict" }
    "#;
    // No profile of these is interactive, so the refusal names the one that is selected.
    const ORDER: &str = "$ echo profile.z.match.ssh=true >restricted.toml; mkdir restricted.d; \
        for n in 9 10; do echo \"profile.p$n.match={}\" >restricted.d/$n.toml; done";
    const NAMED: &str = "profile.m.match={}\nprofile.a={}\nprofile.b={}";
    const SSH: &str = "profile.t.match.ssh=true\nprofile.f.match.ssh=false";
    let rows: &[Row] = &[
        ("", "psh --pure -c set -r", 2, "Illegal option -r"),
        ("", "psh --restricted -c set -o | grep restricted", 0, ON),
        ("", "psh --profile a -c set -o | grep restricted", 0, ON),
        ("", "rpsh -c echo $-", 0, "r"),
        ("", "/bin/rpsh-a -c echo $-", 0, "r"),
        ("", "-rpsh -c echo $-", 0, "r"),
        ("", "psh --profile", 2, "--profile: needs a name"),
        ("", "psh --profile a --profile a -c :", 2, "--profile: given twice"),
        ("", "rpsh -c set +r; echo no", 1, "set: restricted mode can not be turned off"),
        ("", "rpsh -c set -r; command set +o restricted; echo $? $-", 0, "1 r"),
        ("", "rpsh -c plugin list", 2, "plugin: off in restricted mode"),
        // The open of a pipe with no writer does not end.
        ("$ mkfifo p", "rpsh -c history import bash p", 2, "history: off in restricted mode"),
        ("", "rpsh -i -c lua 'x=1'", 2, "lua: off in restricted mode"),
        // A file that is not a program runs in a new shell.
        ("", "rpsh -c echo 'echo $-' >s; chmod +x s; ./s", 0, "r\n"),
        ("", "psh --json-errors --profile z -c :", 1, JSON),
        ("$ mkdir restricted.d; mv *.toml restricted.d; >restricted.d/x~", "rpsh -c :", 0, ""),
        ("$ rm restricted.toml", "rpsh -c :", 1, ": no policy file"),
        ("", "PSH_TEST_POLICY_ROOT=none rpsh -c :", 1, "none: no policy file"),
        (
            "",
            "PSH_TEST_POLICY_ROOT=restricted.toml/x rpsh -c :",
            1,
            "restricted.toml/x: Not a directory",
        ),
        ("$ chmod g+w *.toml", "rpsh -c :", 1, "restricted.toml: writable by group or others"),
        ("$ chmod o+w *.toml", "rpsh -c :", 1, "restricted.toml: writable by group or others"),
        ("$ chmod g+w .", "rpsh -c :", 1, ": writable by group or others"),
        ("$ mkdir -m 757 restricted.d", "rpsh -c :", 1, "restricted.d: writable"),
        ("$ mv *.toml x; ln -s x restricted.toml", "rpsh -c :", 1, "toml: a symbolic link"),
        ("$ mkdir x; ln -s x restricted.d", "rpsh -c :", 1, "restricted.d: a symbolic link"),
        ("$ ln -s . x", "PSH_TEST_POLICY_ROOT=x rpsh -c :", 1, "x: a symbolic link"),
        ("$ rm *.toml; mkfifo restricted.toml", "rpsh -c :", 1, "toml: not a regular file"),
        ("$ >restricted.d", "rpsh -c :", 1, "restricted.d: not a folder"),
        ("$ mkdir restricted.d; cp *.toml restricted.d", "rpsh -c :", 1, "toml: line 1: profile"),
        (FULL, "rpsh -c echo ran", 0, "ran"),
        ("profile.a.env.set.A=hunter2", "rpsh -c :", 1, "toml: line 1: not valid TOML"),
        ("x=1", "rpsh -c :", 1, "line 1: unknown key"),
        ("profile.a.pipes=true\nprofile.a.layers.x=1", "rpsh -c :", 1, "line 2: unknown key"),
        ("profile.a.commands=[{args=[]}]", "rpsh -c :", 1, "no `path`"),
        ("profile.a=1", "rpsh -c :", 1, "not a table"),
        ("profile.a.interactive='no'", "rpsh -c :", 1, "not a boolean"),
        ("profile.a.match.user='x'", "rpsh -c :", 1, "not a list"),
        ("profile.a.env.set.A=1", "rpsh -c :", 1, "not a string"),
        ("profile.a.paths.read=['x']", "rpsh -c :", 1, "not an absolute path"),
        ("profile.a.layers.landlock='on'", "rpsh -c :", 1, "not off, best-effort or required"),
        ("profile.a.layers.tmp='on'", "rpsh -c :", 1, "not private or shared"),
        (ORDER, "SSH_CONNECTION=x rpsh", 1, "`z`"),
        (ORDER, "rpsh", 1, "`p10`"),
        ("profile.b.match={}\nprofile.a.match={}", "rpsh", 1, "`b`"),
        (NAMED, "rpsh-a", 1, "`a`"),
        (NAMED, "rpsh-a --profile b", 1, "`b`"),
        ("profile.a={}", "rpsh", 1, "no profile matches"),
        ("profile.x.match.user=['x']\nprofile.u.match.user=['x','$USER']", "rpsh", 1, "`u`"),
        ("profile.x.match.group=[]\nprofile.g.match.group=['$GROUP']", "rpsh", 1, "`g`"),
        (SSH, "SSH_CONNECTION=x rpsh --clean-env", 1, "`t`"),
        (SSH, "rpsh", 1, "`f`"),
        ("profile.t.match.tty=true", "TTY=1 rpsh", 1, "`t`"),
        ("profile.c.match.ssh_command=true", "SSH_ORIGINAL_COMMAND=x rpsh", 1, "`c`"),
        ("profile.x.match={ssh=true,tty=true}", "SSH_CONNECTION=x rpsh", 1, "no profile matches"),
        // A profile that is not interactive needs a command or a script.
        (NAMED, "rpsh -s", 1, "profile `m` is not interactive"),
        (NAMED, "rpsh -i -c :", 1, "profile `m` is not interactive"),
        ("$ echo profile.m.match={} >*.toml; echo 'echo ran' >s", "rpsh s", 0, "ran"),
        ("", "rpsh", 0, ""),
    ];
    rows.iter().copied().for_each(check);
}

#[cfg(debug_assertions)]
#[test]
fn interactive_shell_reads_and_writes_no_user_file() {
    let dir = folder(
        "$ >commzz; mkdir -p config/pumice; for f in .profile env config/pumice/config.lua; \
                      do echo 'echo rc-was-read' >$f; done",
    );
    let root = dir.0.to_str().expect("UTF-8 path");
    let mut pty = common::Pty::start_as(&dir, "-rpsh", &[("PSH_TEST_POLICY_ROOT", root)]);
    pty.send("echo $((40 + 2))\r");
    assert!(!pty.expect("42").contains("rc-was-read"), "a startup file ran");
    // The spec of `git` is Lua, which has `commit`: only the file completes.
    pty.send("git comm\t");
    pty.expect("git commzz");
    pty.send("\x15");
    assert_eq!(pty.finish(), 0, "status");
    assert!(!dir.0.join("data").exists(), "a history file");
}

/// A release build has no test root: it reads only `/etc/pumice`.
#[cfg(not(debug_assertions))]
#[test]
fn release_build_ignores_the_test_root() {
    let line = "psh --profile t -c echo ran";
    check(("profile.t={}", line, 1, "/etc/pumice: no policy file"));
}
