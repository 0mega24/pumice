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
fn a_failed_fork_ends_the_script() {
    for script in ["(exit 0)", "env", "true | true", "true &"] {
        let out = run_limited("-u 1", script);
        assert_eq!(out.status.code(), Some(254), "status of {script:?}");
        assert!(stderr(&out).contains("fork: "), "message of {script:?}: {}", stderr(&out));
    }
}

/// Rows: the first and the last fork that fails, also counted when it is tried again, the options, the
/// script, standard output, status and standard error. A fork is tried 11 times in about 1 s.
#[test]
fn failed_forks() {
    const FORK: &str = "psh: line 1: fork: Resource temporarily unavailable\n";
    const JSON: &str = r#""command":"","kind":"exec","line":1,"message":"fork: Resource temporarily unavailable","status":254,"type":"error"}"#;
    // Bounded: with no failure it must not fill the machine.
    const LOOP: &str = "for i in 1 2 3; do sleep 1 & done; echo no";
    const TRAP: &str = "trap 'echo exit $?' EXIT; f() { env true; echo no; }; if f || echo no; then echo no; fi; echo no";
    // A failed fork reaps the children that ended. `wait` still has the status of each one.
    const REAPED: &str = "(exit 3) & a=$!; (exit 4) & b=$!
        for p in $a $b; do s=; until [ \"$s\" = Z ]; do read -r _ _ s _ </proc/$p/stat; done; done
        env true; [ -e /proc/$a ] || echo gone; wait $b; echo $?; wait $a; echo $?";
    // The signal is there when the fork fails: no more tries, its trap, then the end.
    const SIGNAL: &str = "trap 'echo int' INT; env true $(kill -s INT $$); echo no";
    // The stack runs out in the trap that the failed fork runs, then in a word before a fork that would fail.
    const DEEP: &str = "f() { f; }; trap f INT; env true $(kill -s INT $$); echo no";
    const WORD: &str = "s=1; while [ ${#s} -lt 400 ]; do s=\"($s)\"; done; ulimit -Ss 256
        eval \"env true \\$($s) \\$(:)\"; echo no";
    // The signals of the wait cost no try: it still takes about 1 s.
    const SIGNALS: &str = "trap : USR1; read -r a _ </proc/uptime
        trap 'read -r b _ </proc/uptime; echo $((${b/./} - ${a/./} > 90))' EXIT
        (while kill -s USR1 $$; do :; done) >/dev/null 2>&1 & env true";
    // A new process gets the ID 2 of a child that a failed fork reaped, and has a status of its own.
    // A container can refuse the namespace.
    const SAME_ID: &str =
        "unshare -Urpf --mount-proc \"$0\" -c '(exit 7) & until [ \"$s\" = Z ]; do
        read -r _ _ s _ </proc/2/stat; done; env true; echo 1 >/proc/sys/kernel/ns_last_pid
        sh -c \"echo \\$\\$; exit 3\"; echo $?' 2>/dev/null || printf '2\\n3\\n'";
    const LEAVE: &str =
        "trap 'exit 3' USR1; (read -r a _ </proc/uptime; b=$a
        until [ $((${b/./} - ${a/./})) -gt 30 ]; do read -r b _ </proc/uptime; done; kill -s USR1 $$) & env true; echo no";
    const INTERRUPT: &str = "trap 'exit 3' INT; env true $(kill -s INT $$); echo no";
    // A subshell with a limit of its own ends alone.
    const OWN: &str = "(ulimit -S -p 1; (:)) || echo sub $?; env echo after";
    // Both meet a limit that is not of the session, the second while the first looks: each has a line.
    const TWO: &str = "f() { (env true; env true; env true; :) & }; f; f; wait; env echo on";
    let agent = format!("{{\"col\":20,{JSON}\n");
    let json = format!("{{\"col\":1,{JSON}\n");
    let own = format!("{{\"col\":18,{JSON}\n");
    let limit = "psh: line 1: limit: more than 4096 new processes of this user; --limits pids=N changes it\n";
    let later = limit.replace("line 1", "line 2");
    let rows: &[(&str, &str, &str, &str, i32, &str)] = &[
        // With a limit of the session: the room is back at the look, or after it, it is the limit, and it is another one.
        ("1-11", "--limits pids=4096", "(echo a); echo b", "a\nb\n", 0, ""),
        ("1-12", "--limits pids=4096", "(echo a); echo b", "a\nb\n", 0, ""),
        ("1-12,14-14", "--limits pids=4096", "(echo a); echo b", "", 254, limit),
        ("1-13", "--limits pids=4096", "(echo a); echo b", "", 254, FORK),
        // The line comes before the trap that ends the shell.
        ("2-13,15-15", "--limits pids=4096", LEAVE, "", 3, &later),
        // A Ctrl-C ends the tries, which are then no reason to end the session.
        ("2-3,5-5", "--limits pids=4096", INTERRUPT, "", 3, ""),
        ("200-200", "--agent", OWN, "sub 254\nafter\n", 0, &own),
        ("4-99", "--limits pids=4096", TWO, "on\n", 0, &FORK.repeat(2)),
        ("1-10", "", "env echo a; echo b", "a\nb\n", 0, ""),
        ("1-11", "", "env echo a; echo b", "", 254, FORK),
        ("1-99", "", LOOP, "", 254, FORK),
        ("1-99", "--agent", LOOP, "", 254, &agent),
        ("1-99", "--json-errors", "env true", "", 254, &json),
        ("1-99", "", "(echo a); echo b", "", 254, FORK),
        ("1-99", "", "echo a | cat; echo b", "", 254, FORK),
        ("2-99", "", "echo a | cat; echo b", "", 254, FORK),
        ("1-99", "", ">x; echo b", "", 254, FORK),
        ("1-99", "", "x=$(echo a); echo b", "", 254, FORK),
        ("1-99", "", "echo <(echo a); echo b", "", 254, FORK),
        ("1-99", "", "command env true; echo b", "", 254, FORK),
        ("1-99", "", "eval env true; echo b", "", 254, FORK),
        ("1-99", "--timeout 9", "echo b", "", 254, FORK),
        ("1-99", "", TRAP, "exit 254\n", 254, FORK),
        ("2-99", "", "(env true; echo a); echo $?", "254\n", 0, FORK),
        ("3-5", "", REAPED, "gone\n4\n3\n", 0, ""),
        ("2-9", "", SIGNAL, "int\n", 254, FORK),
        ("2-3", "", SAME_ID, "2\n3\n", 0, ""),
        ("2-99", "", SIGNALS, "1\n", 254, &FORK.replace("line 1", "line 3")),
        ("2-99", "", DEEP, "", 1, "psh: line 1: f: recursion too deep\n"),
        ("1-99", "", WORD, "", 1, "psh: line 1: env: recursion too deep\n"),
    ];
    std::thread::scope(|scope| {
        for &(fails, flags, script, want, status, err) in rows {
            scope.spawn(move || {
                let dir = TempDir::new();
                // With a deadline: a wrong shell can try for ever.
                let args = ["-sKILL", "9", PSH].into_iter().chain(flags.split_whitespace());
                let mut command = Command::new("timeout");
                command.args(args).args(["-c", script]).current_dir(&dir.0);
                command.env("PSH_TEST_FORK_FAILS", fails).env("PSH_TEST_PAUSE", "look");
                let out = run_with(&mut command);
                let seen = (stdout(&out), out.status.code(), stderr(&out));
                assert_eq!(
                    seen,
                    (want.into(), Some(status), err.into()),
                    "{fails} {flags} {script}"
                );
            });
        }
    });
}

/// Each script ends at the limit of its session with one line, whichever of its shells meets it, and leaves no
/// process. A namespace of its own counts its processes only: the shell is one of the 20.
#[test]
#[expect(clippy::too_many_lines, reason = "one table of rows")]
fn a_session_has_a_limit_of_processes() {
    const TEXT: &str = "limit: more than 20 new processes of this user, so psh ends all that the session started; --limits pids=N changes it";
    // psh does not see the processes of its session.
    const HAND: &str = "limit: more than 20 new processes of this user; --limits pids=N changes it";
    const JSON: &str = r#""command":"","kind":"limit","line":1,"message":"limit: more than 20 new processes of this user, so psh ends all that the session started; --limits pids=N changes it","status":254,"type":"error"}"#;
    // The trap makes room, then starts a program.
    const TRAP: &str = "p=; trap 'kill $p; wait; env echo clean' EXIT; for i in {1..60}; do sleep 9 & p=\"$p $!\"; done";
    const REPL: &str = "printf '%s\\n' 'p=; for i in {1..60}; do sleep 9 & p=\"$p $!\"; done' 'kill $p; wait' '(env echo clean; :)' |
        \"$0\" --agent --repl --limits pids=20 2>&1 | sed 's/.*limit: .*/LIMIT/'";
    // A subshell meets the limit first, and the shell ends as usual.
    const FIRST: &str = "trap 'read p <p; kill $p; env echo clean' EXIT; (p=; for i in {1..60}; do sleep 9 & p=\"$p $!\"; echo $p >p; done); echo $?";
    // The hook runs before the next input, which starts processes again.
    const HOOK: &str = "mkdir -p .config/pumice; echo 'psh.hook(\"pre_exec\", function() io.write((select(2, psh.run(\"env echo ran\")))) end)' >.config/pumice/config.lua
        printf '%s\\n' 'p=; (for i in {1..60}; do sleep 9 & p=\"$p $!\"; echo $p >p; done)' 'read p <p; kill $p' 'echo on' |
        HOME=$PWD \"$0\" --limits pids=20 -i 2>/dev/null";
    // The hooks after the command that met the limit start programs too.
    const AFTER: &str = "mkdir -p .config/pumice; echo 'local function say(code) return function() io.write((select(2, psh.run(code)))) end end
        psh.hook(\"post_exec\", say(\"kill $p; env echo post\")); psh.hook(\"prompt\", say(\"env echo prompt\"))' >.config/pumice/config.lua
        printf '%s\\n' 'p=; for i in {1..60}; do sleep 9 & p=\"$p $!\"; done' |
        HOME=$PWD \"$0\" --limits pids=20 -i 2>/dev/null";
    // `--limits` needs the number of tasks; the default does not say that it has none.
    const NO_PROC: &str = "mount -t tmpfs t /proc; \"$0\" --limits pids=20 -c 'echo no'; echo $?
        \"$0\" --agent -c 'echo yes'";
    // What left the shell in each way ends too, but not a process that the session did not start. The shell can end
    // before them, when its child met the limit.
    const ALL: &str = r#"sleep 78 & "$0" --limits pids=20 -c 'setsid sleep 77 & (nohup sleep 77 >f 2>&1 &); env -i "$(command -v sleep)" 77 & for i in {1..60}; do sleep 77 & done'; echo $?
        until [ $(ALIVE) = 1 ]; do sleep 0.1; done"#;
    // The same with no other way to find them than the range of the IDs, then with none.
    const RANGE: &str = r#"unshare -m sh -c 'mount -t tmpfs t /proc; mkdir -p /proc/sys/kernel
        echo 4194304 >/proc/sys/kernel/pid_max; echo 0 0 0 1/0 99 >/proc/loadavg
        exec "$0" --limits pids=20 -c "for i in {1..60}; do sleep 77 & done"' "$0"; echo $?; ALIVE"#;
    const HIDDEN: &str = "mount -t tmpfs t /proc; for i in {1..60}; do sleep 9 & done";
    // The shell sees a bomb of another program, with 90 of 100 processes: the file says that the machine is full.
    const BOMB: &str = "sh -c 'for i in 91X; do sleep 60 & done; echo 0 0 0 1/999 0 >l; wait'";
    const INPUTS: &str = "printf '%s\\n' \"BOMB\" 'env echo next' | \"$0\" --agent --repl --limits pids=100 2>&1 | sed 's/.*limit: .*/LIMIT/'";
    // More than half of the number are of the session, but not enough: another one fills the machine. Then the
    // server of a run that ended fills it.
    const INNOCENT: &str =
        "sh -c 'for i in 60X; do sleep 2 & done; echo 0 0 0 1/999 0 >l; wait; echo lives'";
    const SERVER: &str = r#""$0" --limits pids=100 -c 'sh -c "for i in 60X; do sleep 60 & done
        echo 0 0 0 1/999 0 >l; : >few; until [ -e go ]; do sleep 0.1; done
        for i in 31X; do sleep 60 & done; wait" & until [ -e few ]; do sleep 0.1; done'
        echo $?; [ $(ALIVE) -ge 60 ] && echo lives; : >go; until [ $(ALIVE) = 0 ]; do sleep 0.1; done"#;
    // The shell does not wait, and looks at its end.
    const END: &str = "BOMB & until read -r _ _ _ n _ <l; [ \"$n\" = 1/999 ]; do :; done; echo end";
    // A program that takes the place of the shell fills the machine, and it has no child that it did not start.
    const EXEC: &str = r#"echo "BOMB" >bomb; "$0" --limits pids=100 -c 'exec sh bomb' 2>g; echo $?
        until [ $(ALIVE) = 0 ]; do sleep 0.1; done; echo 0 0 0 1/0 0 >l
        "$0" --limits pids=20 -c 'exec sh -c "wait; read -r c </proc/\$\$/task/\$\$/children; echo [\$c]"'"#;
    // Jobs with a group of their own: one that stopped gets `SIGTERM` and has time to end, and those that ignore it get
    // `SIGKILL`. The end of the first of these starts nothing in the other: all stop before.
    const JOBS: &str = r#"mkfifo f; PSH_TEST_PAUSE=kill "$0" --timeout 1 -c 'set -m
        sh -c "trap \"sleep 0.3; echo term; exit\" TERM; kill -s STOP \$\$" &
        sh -c "trap \"\" TERM; exec sleep 77 >f" & sh -c "trap \"\" TERM; read x <f; echo no" &
        while :; do :; done'; echo $?; ALIVE"#;
    // A subshell that waits in the place of its program does not take the end of the session for a stop of a user, and
    // the shell does not take it for one of its job. The caller of a session does not see a stop.
    const PIPE: &str = "( (for i in {1..60}; do sleep 9 & done) | sleep 60 ); echo after";
    const INPUT: &str = "( sleep 60 < <(for i in {1..60}; do sleep 9 & done) ) 2>g || echo after";
    const JOB: &str = "set -m; sleep 60 | (for i in {1..60}; do sleep 9 & done)";
    const JOB_INPUT: &str =
        "printf '%s\\n' 'set -m; sleep 60 | (for i in {1..60}; do sleep 9 & done)' |
        \"$0\" --agent --repl --limits pids=20 >f 2>&1; grep -c Stopped f; tail -n1 f";
    const CALLER: &str = r#"echo "BOMB" >bomb
        "$0" --trace t -c '( "$0" --limits pids=100 -c "exec sh bomb" ); echo $?' 2>g"#;
    // The outer shell does not look for the limit, so the inner one does.
    const NESTED: &str = r#"echo "BOMB" >bomb; "$0" --limits pids=100 -c 'sh bomb'; echo $?"#;
    // The jobs get `SIGTERM` together with the script, and `SIGKILL` at the same time: a second grace makes 5 s. The
    // tries are for a slow machine.
    const TOGETHER: &str = r#"set -m; sh -c "trap ': >term; exit' TERM; while :; do sleep 0.1; done" &
        trap "" TERM; until [ -e term ]; do :; done; echo together; while :; do :; done"#;
    const ONE_END: &str = r#"for i in 1 2 3; do s=$(date +%s%N); "$0" --timeout 1 -c 'set -m; trap "" TERM; sleep 77 & while :; do :; done' 2>g
        [ $(($(date +%s%N) - s)) -lt 4900000000 ] && echo once && break; done"#;
    // A server that left with `setsid` lives.
    const LEFT: &str = r#""$0" --timeout 3 -c 'setsid sh -c ": >ready; exec sleep 60" >f 2>&1 &
        until [ -e ready ]; do sleep 0.01; done; sleep 30'; echo $?; ALIVE"#;
    let inside = |flags: &str, script: &str| {
        let words =
            |text: String, number| text.replace(&format!("{number}X"), &"x ".repeat(number));
        let script = [91, 60, 31].into_iter().fold(script.replace("BOMB", BOMB), words);
        let script = script.replace("ALIVE", "cat /proc/[0-9]*/stat 2>g | grep -c '(sleep) [^Z]'");
        let dir = TempDir::new();
        let mut command = Command::new("timeout");
        // The limit counts from the tasks of the host, which this says are none.
        let start = "echo 0 0 0 1/0 0 >l && mount --bind l /proc/loadavg && exec \"$0\" \"$@\"";
        command.args(["-sKILL", "15", "unshare", "-Urpf", "--mount-proc", "sh", "-c", start, PSH]);
        command.args(flags.split_whitespace()).args(["-c", &script]).current_dir(&dir.0);
        run_with(&mut command)
    };
    // The kernel does not hold the limit for root, and a container can refuse the namespace.
    if inside("", "ulimit -Sp 1; (:)").status.code() != Some(254) {
        let why = "a_session_has_a_limit_of_processes: root, or no user namespace: not run\n";
        std::io::Write::write_all(&mut std::io::stderr(), why.as_bytes()).expect("standard error");
        return;
    }
    let line = format!("psh: line 1: {TEXT}\n");
    let many = line.replace("20", "100");
    let hidden = format!("psh: line 1: {HAND}\n");
    let rows: &[(&str, &str, &str, i32, &str)] = &[
        // Bounded, for a shell with no limit.
        ("--limits pids=20", "for i in {1..60}; do sleep 9 & done; echo no", "", 254, &line),
        (
            "--limits pids=20",
            "f() { [ $1 = 60 ] || (f $(($1 + 1))); }; f 0; echo $?",
            "254\n",
            0,
            &line,
        ),
        // Many shells meet the limit at the same time. The session is over at the next fork of the shell, which
        // starts one job only: with a second fork it could meet the limit itself.
        (
            "--limits pids=20",
            "f() { [ $1 = 6 ] || { f $(($1 + 1)) & f $(($1 + 1)) & wait; }; }; f 0 & wait; echo $?; env true",
            "0\n",
            254,
            &line,
        ),
        ("--agent --limits pids=20", "for i in {1..60}; do sleep 9 & done", "", 254, JSON),
        ("--limits pids=20", TRAP, "clean\n", 254, &line),
        ("", REPL, "LIMIT\n[status 254]\n[status 0]\nclean\n[status 0]\n", 0, ""),
        ("--limits pids=20", FIRST, "254\nclean\n", 0, &line),
        ("", HOOK, "ran\nran\nran\non\n", 0, ""),
        ("", AFTER, "prompt\npost\nprompt\n", 254, ""),
        ("", NO_PROC, "2\nyes\n", 0, "psh: --limits: pids needs /proc/loadavg\n"),
        ("", ALL, "254\n", 0, &line),
        ("", RANGE, "254\n0\n", 1, &line),
        ("--limits pids=20", HIDDEN, "", 254, &hidden),
        ("--limits pids=100", "BOMB; echo no", "", 254, &many),
        ("--limits pids=100", "x=$(BOMB); echo no", "", 254, &many),
        ("--limits pids=100", "BOMB & wait; echo no", "", 254, &many),
        ("--limits pids=100", INNOCENT, "lives\n", 0, ""),
        ("--timeout 14", NESTED, "254\n", 0, &many),
        (
            "--timeout 14 --limits pids=100",
            "trap 'env echo clean' EXIT; BOMB; echo no",
            "clean\n",
            254,
            &many,
        ),
        ("", INPUTS, "LIMIT\n[status 254]\nnext\n[status 0]\n", 0, ""),
        ("", SERVER, "0\nlives\n", 0, ""),
        ("--limits pids=100", END, "end\n", 254, &many.replace("line 1: ", "")),
        ("--trace t --limits pids=20", PIPE, "after\n", 0, &line),
        ("--max-output 100000 --limits pids=20", PIPE, "after\n", 0, &line),
        ("--agent --trace t --limits pids=20", INPUT, "after\n", 0, ""),
        ("--agent --max-output 100000 --limits pids=20", INPUT, "after\n", 0, ""),
        ("--limits pids=20", JOB, "", 254, &line),
        ("", JOB_INPUT, "0\n[status 254]\n", 0, ""),
        ("", CALLER, "137\n", 0, ""),
        ("--timeout 3", TOGETHER, "together\n", 124, "psh: timeout\n"),
        ("", ONE_END, "once\n", 0, ""),
        ("", EXEC, "137\n[]\n", 0, ""),
        ("", JOBS, "term\n124\n0\n", 1, "psh: timeout\n"),
        ("", LEFT, "124\n1\n", 0, "psh: timeout\n"),
        // The namespace has no process with the ID 1 after the first fork: no limit is the reason.
        (
            "",
            "unshare -p \"$0\" --limits memory=1G -c '(:); (:)'",
            "",
            254,
            "psh: line 1: fork: Cannot allocate memory\n",
        ),
        // The limit of another shell has the text of the system.
        (
            "--limits pids=20",
            "\"$0\" -c 'for i in {1..60}; do sleep 9 & done'",
            "",
            254,
            "psh: line 1: fork: Resource temporarily unavailable\n",
        ),
    ];
    let inside = &inside;
    std::thread::scope(|scope| {
        for &(flags, script, want_out, status, want) in rows {
            scope.spawn(move || {
                let out = inside(flags, script);
                let err = stderr(&out);
                assert_eq!(out.status.code(), Some(status), "{flags} {script}: {err}");
                assert_eq!(stdout(&out), want_out, "{flags} {script}: {err}");
                assert!(err.trim_end().ends_with(want.trim_end()), "{flags} {script}: {err}");
                assert_eq!(err.lines().count(), want.lines().count(), "{flags} {script}: {err}");
            });
        }
    });
}

/// psh ignores SIGXFSZ, and its programs get the disposition that psh got or that a trap set. A program that
/// a limit of the size or the CPU time ends has a message, in the foreground only.
#[test]
fn a_limit_of_the_size_or_the_time() {
    const BIG: &str = "head -c 9999 /dev/zero";
    const SIZE: &str = "File size limit exceeded";
    const LUA: &str = "mkdir -p .config/pumice; k='kill -s XFSZ $$'
        echo \"print(select(2, os.execute('$k'))); print(select(2, io.popen('$k'):close()))\" >.config/pumice/config.lua
        \"$0\" -ic :";
    const HELP: &str = "printf '#!/bin/sh\\nkill -s XFSZ $$; echo --a' >h; chmod +x h; PATH=.:$PATH; complete --from-help h";
    let rows = [
        (
            "printf %09999d 1 >f; echo $?",
            "psh: line 1: printf: write error: File too large\n1\n".into(),
        ),
        ("BIG >f; echo $?", format!("psh: line 1: {BIG} >f: {SIZE}\n153\n")),
        (": | BIG >f; echo $?", format!("psh: line 1: {BIG} >f: {SIZE}\n153\n")),
        ("(exec BIG >f); echo $?", format!("psh: line 1: (exec {BIG} >f): {SIZE}\n153\n")),
        ("(\nexec BIG >f); echo $?", format!("psh: line 1: (: {SIZE}\n153\n")),
        ("BIG >f | :; BIG >f & wait $!; echo $?", "153\n".into()),
        (
            "trap '' XFSZ; BIG >f 2>g; echo $?; trap - XFSZ; BIG >f; echo $?",
            format!("1\npsh: line 1: {BIG} >f: {SIZE}\n153\n"),
        ),
        (
            "trap '' XFSZ; (exec BIG >f 2>g); echo $?; \"$0\" -c 'BIG >f 2>g; echo $?'",
            "1\n1\n".into(),
        ),
        (
            "trap 'echo t' XFSZ; printf %09999d 1 >f 2>g; echo $?; (BIG; :) >f 2>g; echo $?",
            "t\n1\n0\n".into(),
        ),
        (
            "echo 'BIG >f' >s; chmod +x s; ./s; echo $?",
            format!("psh: line 1: {BIG} >f: {SIZE}\n153\n"),
        ),
        // The programs that Lua and `complete --from-help` start.
        (LUA, "signal\t25\nsignal\t25\n".into()),
        (HELP, "psh: line 1: complete: --from-help h: no flags found\n".into()),
        // The default of psh itself is to ignore it, also after a trap and in a subshell.
        (
            "p() { printf %09999d 1 >f 2>g; echo $?; }; trap - XFSZ; p; trap '' XFSZ; trap - XFSZ; p
            trap : XFSZ; trap - XFSZ; p; trap : XFSZ; (p); (trap - XFSZ; p)",
            "1\n1\n1\n1\n1\n".into(),
        ),
        ("\"$0\" --pure -ic 'exec /no; printf %09999d 1 >f; echo $?' 2>g", "1\n".into()),
        (
            // The source text: an expanded word can be a secret.
            "T=s3cret; sh -c 'kill -s XCPU $$' $T; echo $?",
            "psh: line 1: sh -c 'kill -s XCPU $$' $T: CPU time limit exceeded\n152\n".into(),
        ),
        ("sh -c 'kill -s TERM $$'; echo $?; sh -c 'exit 153'; echo $?", "143\n153\n".into()),
    ];
    // The start decides what the programs get, so it does not come from the runner of the tests.
    let run = |flags: &[&str], script: &str| {
        let dir = TempDir::new();
        let mut command = Command::new("env");
        command.args(["--default-signal=XFSZ", PSH]).args(flags).args(["-c", script]);
        command.env("HOME", &dir.0).env_remove("XDG_CONFIG_HOME");
        run_with(command.current_dir(&dir.0))
    };
    for (script, want) in rows {
        let script = format!("exec 2>&1; ulimit -c 0; ulimit -f 1; {}", script.replace("BIG", BIG));
        assert_eq!(stdout(&run(&[], &script)), want, "{script}");
    }
    let out = run(&["--json-errors"], "ulimit -c 0; ulimit -f 1; head -c 9999 /dev/zero >f");
    let line = r#"{"col":27,"command":"","kind":"exec","line":1,"message":"head -c 9999 /dev/zero >f: File size limit exceeded","status":153,"type":"error"}"#;
    assert_eq!((stderr(&out), out.status.code()), (format!("{line}\n"), Some(153)));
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
