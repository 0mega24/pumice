//! Tests of the executor through the psh binary, for what a suite case of tests/posix can not
//! show: the search in PATH, signals, descriptor limits, script files and the error messages.

#![cfg(test)]

#[expect(dead_code, reason = "each test file uses a part of the helpers")]
mod common;

use common::{PSH, Row, TempDir, check_rows, run_in, run_limited, run_with, stderr, stdout};
use std::path::Path;
use std::process::Command;

fn run(script: &str) -> std::process::Output {
    run_in(&TempDir::new(), &[], script)
}

/// Runs `psh -c script` with `PATH` that starts with `dirs`.
fn run_in_path(script: &str, dirs: &[&Path]) -> std::process::Output {
    let mut parts: Vec<String> = dirs.iter().map(|d| d.display().to_string()).collect();
    parts.push(std::env::var("PATH").expect("PATH is set"));
    run_with(
        Command::new(PSH)
            .env("HOME", "/nonexistent")
            .args(["-c", script])
            .env("PATH", parts.join(":")),
    )
}

#[test]
fn statuses_and_messages() {
    let rows: &[Row] = &[
        ("sh -c 'kill -9 $$'", "", 137, ""), // dash prints "Killed", so no suite case
        ("sh -c 'kill -INT $$; echo survived' &", "survived\n", 0, ""),
        ("set -hmvx; echo \"$-\"", "hvxm\n", 0, ""), // dash has no -h, so no suite case
        ("exit x; echo no", "", 2, "bad number"),
        ("exit ''", "", 2, "bad number"),
        ("exit 1a", "", 2, "bad number"),
        ("exit -1", "", 2, "bad number"),
        ("psh-no-such-command; echo next", "next\n", 0, "psh-no-such-command: not found"),
        ("/", "", 126, "/: Permission denied\n"),
        ("\n\npsh-no-such-command", "", 127, "psh: line 3: psh-no-such-command: not found\n"),
        ("true\n)", "", 2, "psh: line 2: syntax error: "),
        // A function keeps the text it was defined in, here the backquote, for its line numbers.
        ("f() { :; }\nx=`\n\ng() { exit x; }; g`", "", 2, "psh: line 3: exit: x: bad number\n"),
        // A suite case runs a script file: no `main` without one, and `$0` names its functions.
        (
            "f() { echo \"${FUNCNAME[@]} ${#BASH_SOURCE[@]} ${BASH_SOURCE##*/}\"; }; f",
            "f 1 psh\n",
            0,
            "",
        ),
        // A name with a fixed value, which bash can change.
        ("shopt -u progcomp; echo $?", "1\n", 0, "shopt: progcomp: cannot change"),
        ("shopt -so bogus; echo $?", "1\n", 0, "shopt: bogus: invalid option name"),
        ("shopt -so debug; echo $?", "1\n", 0, "shopt: debug: cannot change, it is always off"),
    ];
    check_rows(&[], rows);
}

/// The home folder of `root` on this host: the hosts differ, so no suite case names it.
#[test]
fn tilde_of_a_known_user() {
    // `getent` is not in the Nix build sandbox; root is always in /etc/passwd.
    let passwd = std::fs::read_to_string("/etc/passwd").expect("/etc/passwd is text");
    let line = passwd.lines().find(|l| l.starts_with("root:")).expect("root entry");
    let home = line.split(':').nth(5).expect("home field").to_owned();
    let script = "HOME=/h; echo ~root ~root/x; x=a:~root:~root/b; echo \"$x\"";
    let out = run(script);
    assert_eq!(stdout(&out), format!("{home} {home}/x\na:{home}:{home}/b\n"));
}

#[test]
fn the_environment_gives_exported_variables_with_valid_names() {
    let out = run_with(
        Command::new(PSH)
            .env("HOME", "/nonexistent")
            .args(["-c", "echo \"$GOOD_VAR\"; env | grep -E '^(GOOD_VAR|EQ|1X|_ok)='"])
            .env("GOOD_VAR", "v")
            .env("EQ", "b=c")
            .env("1X", "bad")
            .env("_ok", "1"),
    );
    let mut lines: Vec<String> = stdout(&out).lines().map(str::to_owned).collect();
    lines[1..].sort();
    assert_eq!(lines, ["v", "EQ=b=c", "GOOD_VAR=v", "_ok=1"], "{}", stderr(&out));
}

#[test]
fn ifs_from_the_environment_gets_the_default_value_and_stays_exported() {
    let script = "printf '[%s]' \"$IFS\"; env | grep -c '^IFS='";
    let out = run_with(
        Command::new(PSH).env("HOME", "/nonexistent").args(["-c", script]).env("IFS", ":"),
    );
    assert_eq!(stdout(&out), "[ \t\n]1\n", "as dash: {}", stderr(&out));
}

#[test]
fn a_script_with_no_shebang_gets_the_exported_variables() {
    let dir = TempDir::new();
    let script = dir.file("s", b"echo \"[$a] [$b]\"\n", 0o755);
    let out = run_with(
        Command::new(PSH)
            .env("HOME", "/nonexistent")
            .args(["-c", "a=1; export b=2; ./s"])
            .current_dir(&dir.0),
    );
    assert_eq!(stdout(&out), "[] [2]\n", "{}", stderr(&out));
    drop(script);
}

#[test]
fn a_change_of_path_voids_the_search_results() {
    let (first, second) = (TempDir::new(), TempDir::new());
    for (dir, text) in [(&first, "echo first"), (&second, "echo second")] {
        drop(dir.file("prog", format!("#!/bin/sh\n{text}\n").as_bytes(), 0o755));
    }
    let script = format!(
        "PATH={}; prog; PATH={}; prog; unset PATH; prog",
        first.0.display(),
        second.0.display()
    );
    let out = run(&script);
    assert_eq!(stdout(&out), "first\nsecond\n", "{}", stderr(&out));
    assert!(stderr(&out).contains("prog: not found"), "{}", stderr(&out));
}

#[test]
fn a_pipeline_works_when_standard_input_is_closed() {
    let out = run_with(Command::new("sh").args(["-c", "\"$0\" -c 'echo a | cat' <&-", PSH]));
    assert_eq!(stdout(&out), "a\n", "stdout");
}

#[test]
fn a_writer_stops_without_a_message_when_its_reader_exits() {
    let out = run("{ yes; } | head -n 1");
    assert_eq!(stderr(&out), "", "SIGPIPE stops yes with no message");
}

/// The parent of psh ignores SIGPIPE: psh and its children keep that, and a trap can not change
/// it (XCU 2.11). The Rust runtime ignores SIGPIPE itself, so only a run from a shell shows this.
#[test]
fn sigpipe_ignored_at_entry_stays_ignored() {
    let script = "trap 'echo trapped' PIPE; kill -s PIPE $$; echo alive";
    let ignored = format!("trap '' PIPE; exec \"$0\" -c \"{script}\"");
    let out = run_with(Command::new("dash").args(["-c", &ignored, PSH]));
    assert_eq!(stdout(&out), "alive\n", "the signal stays ignored and the trap is not run");
    let default =
        run_with(Command::new("dash").args(["-c", "exec \"$0\" -c 'kill -s PIPE $$'", PSH]));
    assert_eq!(default.status.code(), None, "with the default action SIGPIPE ends psh");
}

/// An interactive shell can reset a signal that was ignored at its start, and its children get
/// the default action then; a shell that is not interactive keeps it ignored (XCU `trap`).
#[test]
fn an_interactive_shell_resets_a_signal_ignored_at_start() {
    let script = "trap - TERM; \"$0\" -c 'kill -s TERM $$'; echo $?";
    for (flag, want) in [("-i", "143\n"), ("+i", "0\n")] {
        let start = format!("trap '' TERM; exec \"$0\" {flag} -c \"$1\" \"$0\"");
        let out = run_with(Command::new("dash").args(["-c", &start, PSH, script]));
        assert_eq!(stdout(&out), want, "psh {flag}");
    }
}

/// An `exec` that runs a script without `#!` replaces the shell, also an interactive one.
#[test]
fn exec_of_a_script_without_shebang_ends_an_interactive_shell() {
    let dir = TempDir::new();
    let script = dir.file("tool", b"exit 7\n", 0o755);
    let path = script.to_str().expect("path");
    let out = run_with(Command::new(PSH).args([
        "-i",
        "+m",
        "-c",
        "exec \"$1\"; echo RESUMED",
        "psh",
        path,
    ]));
    assert_eq!((out.status.code(), stdout(&out).as_str()), (Some(7), ""));
}

#[test]
fn a_background_list_reads_dev_null() {
    let out = common::psh_stdin(&["-c", "cat &"], b"x");
    assert_eq!(stdout(&out), "", "background cat does not read psh input");
}

#[test]
fn the_search_in_path() {
    let dir = TempDir::new();
    drop(dir.file("tool", b"exit 0\n", 0o644));
    let denied = run_in_path("tool", &[&dir.0]);
    assert_eq!(denied.status.code(), Some(126), "a file that is not executable");

    let (a, b) = (TempDir::new(), TempDir::new());
    let first = a.file("tool", b"#!/bin/sh\necho a\n", 0o644);
    drop(b.file("tool", b"#!/bin/sh\necho b\n", 0o755));
    assert_eq!(stdout(&run_in_path("tool", &[&a.0, &b.0])), "b\n", "the first executable one");

    drop(a.file("tool", b"#!/bin/sh\necho a\n", 0o755));
    let hashed = run_in_path(&format!("tool; rm {}; tool", first.display()), &[&a.0, &b.0]);
    assert_eq!(stdout(&hashed), "a\nb\n", "a remembered path that is gone is searched again");
    assert_eq!(hashed.status.code(), Some(0), "and the next program runs");
}

#[test]
fn an_empty_path_entry_is_the_current_folder() {
    let dir = TempDir::new();
    drop(dir.file("tool", b"#!/bin/sh\necho here\n", 0o755));
    let path = format!(":{}", std::env::var("PATH").expect("PATH is set"));
    let out = run_with(
        Command::new(PSH)
            .env("HOME", "/nonexistent")
            .args(["-c", "tool"])
            .env("PATH", path)
            .current_dir(&dir.0),
    );
    assert_eq!(stdout(&out), "here\n", "found in the current folder");
}

#[test]
fn script_files() {
    let dir = TempDir::new();
    let script = dir.file("s.sh", b"echo one\nfalse\n", 0o644);
    let out = run_with(Command::new(PSH).env("HOME", "/nonexistent").arg(&script));
    assert_eq!((stdout(&out).as_str(), out.status.code()), ("one\n", Some(1)), "a script file");

    let missing = run_with(Command::new(PSH).env("HOME", "/nonexistent").arg("/psh-no-such-file"));
    assert_eq!(missing.status.code(), Some(127), "missing");
    assert!(stderr(&missing).contains("No such file or directory"), "message");
    assert_eq!(
        run_with(Command::new(PSH).env("HOME", "/nonexistent").arg("/")).status.code(),
        Some(126),
        "a folder"
    );

    let bad = dir.file("bad.sh", b"echo \xff\n", 0o644);
    let utf8 = run_with(Command::new(PSH).env("HOME", "/nonexistent").arg(&bad));
    assert_eq!((utf8.status.code(), utf8.stdout.as_slice()), (Some(0), &b"\xff\n"[..]), "bytes");
}

#[test]
fn a_file_that_is_run_with_no_interpreter() {
    let dir = TempDir::new();
    let binary = dir.file("bin", b"\x7fELF\xff\xfe\n", 0o755);
    let out = run(&binary.display().to_string());
    assert_eq!(out.status.code(), Some(126), "a binary file");
    assert!(stderr(&out).ends_with("/bin: cannot execute binary file\n"), "{}", stderr(&out));

    let unreadable = dir.file("plain", b"echo one\n", 0o111);
    let script = run(&unreadable.display().to_string());
    assert_eq!((script.status.code(), stdout(&script).as_str()), (Some(126), ""), "a script");
    assert!(stderr(&script).contains("Permission denied"), "{}", stderr(&script));
}

/// Rows: a script that recurses without end, and the name in its error.
#[test]
fn endless_recursion_is_an_error() {
    // One word or text with many levels in it, in each call.
    let deep = [
        (": ", "${a[", "0", "]}", "", 20),
        (": ", "{a,", "b", "}", "", 60),
        ("[[ aa != ", "+(", "a", ")", " ]]", 60),
        ("eval 'x() { ", "{ ", ":", "; }", "; }'", 150),
    ]
    .map(|(before, open, inner, close, after, n)| {
        let (open, close) = (open.repeat(n), close.repeat(n));
        format!("f() {{ {before}{open}{inner}{close}{after}; f; }}; f")
    });
    let rows = [
        ("f() { f; }; f", "f"),
        // An error in arithmetic near the end is the same one, and no level goes on after it.
        ("f() { n=$((n+1)); f; }; f", "f"),
        ("f() { { n=$((n+1)); f; } always { n=$((n+1)); f; }; }; f", "f"),
        ("f() { n=$((n+1)); compgen -F f; compgen -F f; }; f", "f"),
        ("f() { let n=n+1; [ ! a ]; f; }; f", "f"),
        ("[ !{,}{,}{,}{,}{,}{,}{,}{,}{,}{,}{,}{,}{,}{,}{,}{,} ]", "["),
        ("a() { b; }; b() { (exit 3); eval a; }; b", ""),
        ("r='eval \"$r\"'; eval \"$r\"", "eval"),
        ("echo '. ./d' >d; . ./d", "."),
        ("trap f USR1; f() { kill -s USR1 $$; }; f", "f"),
        ("alias a='eval a'; eval a", "eval"),
        ("f() { while :; do case x in x) if { f; }; then :; fi;; esac; done; }; f", "f"),
        ("f() { : \"${x:-\"$((1 + ${#x} $(f)))\"}\"; f; }; f() { f || f; f; }; f", "f"),
        // Code after the call goes down again from each level: 2^depth calls, if the error lets it run.
        ("f() { { f; } always { f; }; }; f", "f"),
        ("f() { compgen -F f; compgen -F f; }; f", "f"),
        ("command{,}{,}{,}{,}{,}{,}{,}{,}{,}{,}{,}{,} :", "command"),
        ("unguarded{,}{,}{,}{,}{,}{,}{,}{,}{,}{,}{,}{,} :", "unguarded"),
    ];
    for (script, name) in rows.into_iter().chain(deep.iter().map(|script| (&**script, "f"))) {
        // The stack at the start, then one that the script makes smaller or larger.
        for (limit, change) in [("1024", ""), ("256", ""), ("8192", "ulimit -Ss 512; ")] {
            let script = format!("trap 'echo out' EXIT; {change}{{\n{script}\n}} >o; echo next");
            let out = run_limited(&format!("-Ss {limit}"), &script);
            let err = stderr(&out);
            assert!(err.ends_with(&format!("{name}: recursion too deep\n")), "{script:?}: {err}");
            assert_eq!(err.lines().count(), 1, "one error of {script:?}: {err}");
            assert_eq!((out.status.code(), &*stdout(&out)), (Some(1), "out\n"), "{script:?}");
        }
    }
    // Each level is a process, on the stack of the one before it: its caller goes on.
    let nested = run_limited("-Ss 1024", "echo ./s >s; chmod +x s; ./s; echo $?");
    let want = ("1\n".to_owned(), "psh: line 1: ./s: recursion too deep\n".to_owned());
    assert_eq!((stdout(&nested), stderr(&nested)), want);
}

/// One word with more levels than a small stack has room for, so that no place on the stack decides.
#[test]
fn a_stack_that_runs_out_in_a_word_ends_the_command() {
    let nest = |open: &str, n| format!("{}1{}", open.repeat(n), ")".repeat(n));
    let (sum, group) = (format!("$({})", nest("(", 190)), nest("@(", 60));
    let rows = [
        // With an alias, a substitution parses its text again in the child.
        (format!("[[ 1 != {group} && -n $(echo hit >&3) ]]"), "", "psh"),
        (format!("[[ 1 == {group} || -n $(echo hit >&3) ]]"), "", "psh"),
        (format!("compgen -C 'echo hit >&3;' -W '{sum}'"), "", "compgen"),
        (format!("shopt -s extglob; compgen -W '1 2' -X '{group}'"), "", "compgen"),
        (format!("PS4='{sum}'; set -x; : a"), "", ":"),
        (format!("PS4='{sum}'; set -x; eval 'echo hit'"), "", "eval"),
        // The child writes the error, and has only a status to give.
        (format!(">o{sum}"), "1\n", "psh"),
    ];
    for (script, after, name) in rows {
        let script = format!("alias zz=:; exec 3>&1\n{script}\necho $?");
        let out = run_limited("-Ss 256", &script);
        let (code, err) = (i32::from(after.is_empty()), stderr(&out));
        assert_eq!((out.status.code(), &*stdout(&out)), (Some(code), after), "{script}: {err}");
        assert!(err.ends_with(&format!("{name}: recursion too deep\n")), "{script}: {err}");
        assert_eq!(err.lines().count(), 1, "one error of {script}: {err}");
    }
}

#[test]
fn recursion_that_ends_works() {
    // 2,000 levels need more than 1 MiB and less than 64 MiB in each build.
    let script = "f() { [ $1 = 0 ] || f $(($1 - 1)); }; ulimit -Ss SIZE; f 2000; echo ok";
    let run = |size| stdout(&run_limited("-Ss 8192", &script.replace("SIZE", size)));
    assert_eq!((run("1024"), run("65536")), (String::new(), "ok\n".to_owned()));
    // A stack that is small from the start still runs functions.
    let small = run_limited("-Ss 160", &script.replace("ulimit -Ss SIZE; f 2000", "f 1"));
    assert_eq!(stdout(&small), "ok\n", "{}", stderr(&small));
}

#[test]
fn funcnest_limits_the_function_calls() {
    const F: &str = "f() { [ $1 = 1 ] || f $(($1 - 1)); }; ";
    let limited = "psh: line 1: f: recursion too deep (FUNCNEST=3)\n";
    for (nest, calls, ends) in [
        ("3", 3, true),
        ("3", 4, false),
        ("' 3 '", 4, false),
        ("0", 9, true),
        ("-1", 9, true),
        ("3x", 9, true),
        ("''", 9, true),
    ] {
        // A sourced file and `eval` are no function calls.
        let script = format!("{F}FUNCNEST={nest}; echo 'eval f {calls}' >d; . ./d; echo ok");
        let out = run(&script);
        let want = if ends { (Some(0), "ok\n", "") } else { (Some(1), "", limited) };
        assert_eq!((out.status.code(), &*stdout(&out), &*stderr(&out)), want, "{script}");
    }
    let rows: &[Row] = &[
        ("g() { local FUNCNEST=1; f; }; f() { :; }; g; echo no", "", 1, "(FUNCNEST=1)"),
        ("g() { local FUNCNEST=1; }; f() { g; }; g; f; echo ok", "ok\n", 0, ""),
    ];
    check_rows(&[], rows);
}

#[test]
fn a_failed_fork_gives_status_two() {
    for script in ["(exit 0)", "env", "true | true", "true &"] {
        let out = run_limited("-u 1", script);
        assert_eq!(out.status.code(), Some(2), "status of {script:?}");
        assert!(stderr(&out).contains("fork: "), "message of {script:?}: {}", stderr(&out));
    }
}

#[test]
fn a_failed_pipe_gives_status_two_after_the_started_commands() {
    // The first pipe fails at the lowest limit; one more descriptor lets it open, and then a
    // later pipe fails after a command has started.
    let mut failures = 0;
    for limit in 4..=10 {
        let out = run_limited(&format!("-n {limit}"), "true | true | true | true | true");
        if stderr(&out).contains("pipe: ") {
            assert_eq!(out.status.code(), Some(2), "status with {limit} descriptors");
            failures += 1;
        }
    }
    assert!(failures >= 2, "a pipe failed after a command had started");
}

#[test]
fn an_ignored_sigchld_does_not_lose_the_status() {
    let out = run_with(
        Command::new("bash")
            .args(["-c", "trap '' CHLD; exec \"$0\" -c 'sh -c \"exit 3\"'", PSH])
            .env("HOME", "/nonexistent"),
    );
    assert_eq!(out.status.code(), Some(3), "{}", stderr(&out));
}

#[test]
fn the_operands_of_dash_c_give_dollar_zero_and_the_positional_parameters() {
    let out = run_with(Command::new(PSH).env("HOME", "/nonexistent").args([
        "-c",
        "echo \"$0\" \"$1\" $#",
        "name",
        "a",
        "b",
    ]));
    assert_eq!(stdout(&out), "name a 2\n", "with operands");
    let bare =
        run_with(Command::new(PSH).env("HOME", "/nonexistent").args(["-c", "echo \"$0\" $#"]));
    assert_eq!(stdout(&bare), format!("{PSH} 0\n"), "$0 is argv[0] without operands");
}

/// The two lines of `out` are the same process ID.
fn same_pid(out: &std::process::Output, what: &str) {
    let text = stdout(out);
    let mut lines: Vec<&str> = text.lines().collect();
    lines.sort_unstable();
    assert_eq!(lines.len(), 2, "{what}: {}", stderr(out));
    assert!(lines[0].parse::<u32>().is_ok_and(|pid| pid > 1), "{what}: a process ID");
    assert_eq!(lines[0], lines[1], "{what}");
}

#[test]
fn dollar_dollar_and_dollar_bang_are_process_ids() {
    same_pid(&run("echo $$; sh -c 'echo $PPID'"), "$$ is the parent of a child");
    // psh forks the background list and then the command; dash runs the command in the list's
    // process. `$!` is the list, so it is the command or its parent.
    let out = run("sh -c 'echo $$ $PPID' & echo $!");
    let text = stdout(&out);
    let (child, bang): (Vec<&str>, Vec<&str>) = text.lines().partition(|line| line.contains(' '));
    let bang = bang.first().copied().unwrap_or_default();
    assert!(bang.parse::<u32>().is_ok_and(|pid| pid > 1), "$! is a process ID: {text:?}");
    let ids: Vec<&str> = child.first().map_or_else(Vec::new, |line| line.split(' ').collect());
    assert!(ids.contains(&bang), "$! is the background command or its parent: {text:?}");
}

#[test]
fn a_script_with_no_interpreter_line_gets_its_name_and_its_own_process_id() {
    let dir = TempDir::new();
    drop(dir.file("s", b"echo \"$0\"; echo $$; sh -c 'echo $PPID'\n", 0o755));
    let out = run_in(&dir, &[], "./s");
    let first = stdout(&out).lines().next().map(str::to_owned);
    assert_eq!(first.as_deref(), Some("./s"), "$0: {}", stderr(&out));
    same_pid(&run_in(&dir, &[], "./s | tail -n 2"), "$$ of the script shell");
}

#[test]
fn set_minus_v_shows_in_the_option_flags() {
    let rows: &[Row] = &[
        // dash writes the input to stderr under -v, so a suite case can not show $- here.
        ("set -v; set -; echo \"[$-]\"; set -v; set +; echo \"[$-]\"", "[]\n[v]\n", 0, ""),
    ];
    check_rows(&[], rows);
}
