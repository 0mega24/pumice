//! Tests of the psh binary: options, standard input and the invocation errors.

#![cfg(test)]

#[expect(dead_code, reason = "each test file uses a part of the helpers")]
mod common;

use common::{psh_stdin, stderr, stdout};
use std::os::unix::fs::FileTypeExt as _;
use std::os::unix::process::CommandExt as _;
use std::process::Command;

const VERSION: &str = concat!("psh (pumice) ", env!("CARGO_PKG_VERSION"), "\n");

/// Arguments, standard input, exact standard output, exit status, text in standard error.
type Case = (&'static [&'static str], &'static [u8], &'static str, i32, &'static str);

#[test]
fn invocation() {
    const AGENT_TTY: &str = concat!(
        r#"{"col":0,"command":"","kind":"exec","line":0,"#,
        r#""message":"--agent: can not be interactive","status":2,"type":"error"}"#,
        "\n",
    );
    let cases: &[Case] = &[
        (&["--version"], b"", VERSION, 0, ""),
        (&["-V"], b"", VERSION, 0, ""),
        (&["--nope"], b"", "", 2, "psh: --nope: option not supported yet\n"),
        (&[], b"", "", 0, ""),
        (&[], b"echo a\n", "a\n", 0, ""),
        (&[], b"echo a", "a\n", 0, ""),
        (&[], b"sh -c 'read x; echo got $x'\nhello\necho after\n", "got hello\nafter\n", 0, ""),
        (&["-s"], b"\n# note\necho yes &&\necho and\n\n# end\necho z\n", "yes\nand\nz\n", 0, ""),
        (&["-s", "/nonexistent/psh-script"], b"echo a\n", "a\n", 0, ""),
        (&["+"], b"", "", 127, ""),
        (&[], b"exit 7\n", "", 7, ""),
        (&[], b"sh -c 'exit 3'\n", "", 3, ""),
        (&[], b"echo a\necho b\nfi\necho c\n", "a\nb\n", 2, "psh: line 3: syntax error"),
        (&[], b"echo a\nif true\n", "a\n", 2, "syntax error"),
        (&[], b"echo a\necho \xff | od -An -tx1\n", "a\n ff 0a\n", 0, ""),
        (&["-c", "echo \u{ff} | od -An -tx1"], b"", " c3 bf 0a\n", 0, ""),
        (&["-i"], b"fi\necho $?\n", "2\n", 0, "$ psh: line 1: syntax error"),
        (&["-"], b"echo x\n", "x\n", 0, ""),
        (&["--"], b"echo y\n", "y\n", 0, ""),
        (&["-c", "--", "echo hi"], b"", "hi\n", 0, ""),
        (&["--", "-c"], b"", "", 127, ""),
        (&["-c", "echo hi", "name", "a", "b"], b"", "hi\n", 0, ""),
        (&["-Cc", "echo hi"], b"", "hi\n", 0, ""),
        (&["-c", "echo $LINENO\necho ${LINENO}"], b"", "1\n2\n", 0, ""),
        (&[], b"command exec 3<<E\nhere\nE\ncat <&3\n", "here\n", 0, ""),
        (&[], b"command exec 3</no/such; echo $?\n", "2\n", 0, "No such file"),
        (&[], b"a=$(echo hi >&3) 3>&1 true; echo ${a-unset}\n", "hi\nunset\n", 0, ""),
        (&["-Z", "echo hi"], b"", "", 2, "psh: -Z: option not supported yet\n"),
        (&["-ec", "echo hi"], b"", "hi\n", 0, ""),
        (&["+u", "-c", "echo hi"], b"", "hi\n", 0, ""),
        (&["-o", "echo hi"], b"", "", 2, "psh: -o: bad option name\n"),
        (&["+o"], b"", "", 2, "psh: +o: bad option name\n"),
        (&["-o", "errexit", "-o", "pipefail", "-c", "echo $-"], b"", "e\n", 0, ""),
        (&["+o", "monitor", "+m", "+i", "-c", "echo $-"], b"", "\n", 0, ""),
        (&["-m", "-o", "ignoreeof", "-c", "echo $-"], b"", "m\n", 0, ""),
        // zsh refuses `monitor` in a script, so no L3 case: it is `set -m`, job control included.
        (&["-c", "setopt monitor; true & fg >/dev/null; echo $?; echo $-"], b"", "0\nm\n", 0, ""),
        (&["-s", "+o", "vi"], b"set -o | grep -c ' off'\n", "18\n", 0, ""),
        (&["--posix", "-s"], b"set -o | grep posix\n", "posix           on\n", 0, ""),
        (&["-s"], b"set -o posix; set -o | grep posix\n", "posix           on\n", 0, ""),
        (&["-o", "posix", "-s"], b"set +o posix; set -o | grep -c posix\n", "0\n", 1, ""),
        (&["-c"], b"", "", 2, "psh: -c: option requires an argument\n"),
        (&["/nonexistent/psh-script"], b"", "", 127, ""),
        (&["--agent"], b"set -o | grep -cE '(errexit|nounset|pipefail) +on'\n", "3\n", 0, ""),
        (&["--agent", "-i", "-c", ":"], b"", "", 2, AGENT_TTY),
        (&["--env", "A", "-c", ":"], b"", "", 2, "psh: --env: needs --clean-env\n"),
        (&["--clean-env", "--env"], b"", "", 2, "psh: --env: needs a name\n"),
        #[cfg(not(feature = "data"))]
        (
            &["-c", "echo a |> /dev/null; echo $?"],
            b"",
            "2\n",
            0,
            "psh: line 1: structured pipelines need a psh built with data\n",
        ),
        (
            &[
                "--posix",
                "-c",
                "cd \"$(mktemp -d)\" && echo a |> b && echo * && rm b && rmdir \"$PWD\"",
            ],
            b"",
            "b\n",
            0,
            "",
        ),
    ];
    for &(args, input, want_out, want_status, want_err) in cases {
        let out = psh_stdin(args, input);
        let what = format!("{args:?} with {:?}", String::from_utf8_lossy(input));
        assert_eq!(stdout(&out), want_out, "stdout of {what}");
        assert_eq!(out.status.code(), Some(want_status), "status of {what}");
        assert!(stderr(&out).contains(want_err), "stderr of {what}: {}", stderr(&out));
    }
    // Without the editor, an expansion in a prompt keeps bytes that are not valid UTF-8.
    let out = psh_stdin(&["-i"], b"PS1='$(printf \"\\377> \")'\n:\n");
    assert!(out.stderr.windows(3).any(|w| w == b"\xff> "), "{:?}", out.stderr);
    // With a terminal as input and no script, agent mode would read the commands of a person.
    let pty = nix::pty::openpty(None, None).expect("open a pseudo-terminal");
    common::adopt_orphans();
    let tty = Command::new(common::PSH).arg("--agent").stdin(pty.slave).output().expect("psh");
    let want = "--agent: needs a script, -c, -s or --repl";
    assert!(stderr(&tty).contains(want), "{}", stderr(&tty));
}

/// `--agent --repl`: one shell for all the lines, each input ends with its status.
#[test]
fn agent_repl() {
    const R: &[&str] = &["--agent", "--repl"];
    let cases: &[Case] = &[
        (R, b"FOO=1\necho $FOO\n", "1\n", 0, "[status 0]\n[status 0]\n"),
        (R, b"false\necho ok\n", "ok\n", 0, "\"type\":\"error\"}\n[status 1]\n"),
        (R, b"echo $NOPE\necho ok\n", "ok\n", 0, "NOPE"),
        (R, b"if true\nthen echo a\nfi\n", "a\n", 0, "[status 0]\n"),
        (R, b"exit 3\necho no\n", "", 3, ""),
        // A program reads `/dev/null`, not the lines after it.
        (R, b"cat\necho ok\n", "ok\n", 0, ""),
        (&["--repl"], b"", "", 2, "psh: --repl: needs --agent\n"),
        (&["--agent", "--repl", "--timeout", "5"], b"", "", 2, "--repl: can not use --timeout"),
    ];
    for &(args, input, want_out, want_status, want_err) in cases {
        let out = psh_stdin(args, input);
        let what = format!("{args:?} with {:?}", String::from_utf8_lossy(input));
        assert_eq!(stdout(&out), want_out, "stdout of {what}");
        assert_eq!(out.status.code(), Some(want_status), "status of {what}");
        assert!(stderr(&out).contains(want_err), "stderr of {what}: {}", stderr(&out));
    }
    // An errexit inside `eval` or a dot file ends the whole input with one error line; only the
    // loop of the session shows a status, not `eval`, a trap or a dot file.
    let dir = common::TempDir::new();
    let dot = dir.file("dot", b"false; echo X\n", 0o644);
    let dotted = format!(". {}; echo after\n", dot.display());
    let counts: &[(&str, &str, usize, usize)] = &[
        ("eval \"false; echo X\"; echo after\n", "", 1, 1),
        (&dotted, "", 1, 1),
        ("eval \"echo a\"; echo b\n", "a\nb\n", 0, 1),
        ("trap 'echo TRAP' EXIT; false\n", "TRAP\n", 1, 1),
    ];
    for &(input, want_out, errors, statuses) in counts {
        let out = psh_stdin(R, input.as_bytes());
        let err = stderr(&out);
        assert_eq!(stdout(&out), want_out, "stdout of {input:?}");
        assert_eq!(err.matches("\"type\":\"error\"").count(), errors, "errors of {input:?}: {err}");
        assert_eq!(err.matches("[status").count(), statuses, "statuses of {input:?}: {err}");
    }
}

/// Run as `sh`, psh is in POSIX mode; with any other name it is not.
#[test]
fn argv0_sh_turns_posix_on() {
    for (name, want) in
        [("sh", "posix           on\n"), ("/bin/sh", "posix           on\n"), ("psh", "")]
    {
        let out = common::run_with(
            Command::new(common::PSH).arg0(name).args(["-c", "set -o | grep posix"]),
        );
        assert_eq!(stdout(&out), want, "argv0 {name}");
    }
}

#[test]
fn startup_variables() {
    // The test is the parent of the shell, and the new parent of an orphan: not the user's session
    // manager, which a `kill $PPID` in an orphan would end.
    const ORPHAN: &str = "sh -c 'sleep 0.2; read -r _ _ _ up _ </proc/$$/stat; echo $up' & exit";
    for script in ["echo $PPID", ORPHAN] {
        let out = psh_stdin(&["-c", script], b"");
        assert_eq!(stdout(&out), format!("{}\n", std::process::id()), "{script}");
    }

    let dir = common::TempDir::new();
    // The user that made the folder is the real and the effective one of the shell.
    let uid = std::os::unix::fs::MetadataExt::uid(&dir.0.metadata().expect("metadata"));
    for (flag, want) in [("+e", format!("{uid} {uid}\n")), ("--posix", "7 u\n".to_owned())] {
        let mut psh = Command::new(common::PSH);
        psh.env("UID", "7").env_remove("EUID").args([flag, "-c", "echo $UID ${EUID-u}"]);
        assert_eq!(stdout(&common::run_with(&mut psh)), want, "UID with {flag}");
    }
    let link = dir.0.join("link");
    std::os::unix::fs::symlink(&dir.0, &link).expect("symlink");
    let physical = dir.0.canonicalize().expect("canonical path");
    let link = link.to_str().expect("UTF-8 path");
    let physical = physical.to_str().expect("UTF-8 path");
    let cases = [
        (link.to_owned(), link),
        ("/".to_owned(), physical),
        // Same device, other inode: a mutant that ORs the two tests keeps it.
        (dir.0.parent().expect("parent").to_str().expect("UTF-8 path").to_owned(), physical),
        ("link".to_owned(), physical),
        (format!("{link}/."), physical),
        (format!("{link}/../link"), physical),
    ];
    for (given, want) in cases {
        let out = common::run_with(
            Command::new(common::PSH)
                .args(["-c", "echo \"$PWD\""])
                .env("PWD", &given)
                .current_dir(link),
        );
        assert_eq!(stdout(&out), format!("{want}\n"), "PWD={given}");
    }
    // `--agent` reads no `.pshrc`; `--clean-env` keeps four names and those of `--env`, also for
    // the shell itself: the here-document does not read the `TMPDIR` that was dropped.
    let _rc = dir.file(".pshrc", b"echo rc\n", 0o644);
    // A script without `#!` runs in a new shell, which keeps `--pure` and `--agent`.
    let _script = dir.file("s", b"echo hi\n", 0o755);
    for (flag, want) in [("--agent", "hi\n"), ("--pure", "hi\n"), ("+e", "rc\nrc\nhi\n")] {
        let out = common::run_in(&dir, &[flag], "./s");
        assert_eq!(stdout(&out), want, "{flag}");
    }
    let child =
        "cat <<E\ndoc\nE\nsh -c 'echo $A ${B-no} ${NO-no} $LANG $TERM ${HOME:+h} ${PATH:+p}'";
    let mut psh = Command::new(common::PSH);
    psh.env_clear().envs([("A", "1"), ("B", "2"), ("LANG", "C"), ("TERM", "x")]);
    // A name that starts with `=` can not be removed from a process, and must not stop psh.
    psh.envs([("TMPDIR", "/nonexistent"), ("=X", "1")]);
    psh.env("PATH", std::env::var_os("PATH").expect("PATH")).env("HOME", &dir.0);
    psh.args(["--agent", "--clean-env", "--env", "A", "--env", "NO", "-c", child]);
    let out = common::run_with(&mut psh);
    assert_eq!(stdout(&out), "doc\n1 no no C x h p\n", "{}", stderr(&out));
}

/// A login shell, by a name that starts with `-` or by `-l`, reads `/etc/profile`, then
/// `~/.profile`, then `~/.pshrc`, as sh, dash and bash do: on NixOS `/etc/profile` sets the whole
/// `PATH`.
#[cfg(feature = "test-hooks")]
#[test]
fn a_login_shell_reads_the_profiles_first() {
    let dir = common::TempDir::new();
    let _etc = dir.file("etc-profile", b"O=e\n", 0o644);
    let _profile = dir.file(".profile", b"O=${O-}p\n", 0o644);
    let _rc = dir.file(".pshrc", b"O=${O-}r\n", 0o644);
    // Arguments before `-c`, the name of the system profile in the folder, standard output.
    let rows: &[(&str, &[&str], &str, &str)] = &[
        ("-psh", &[], "etc-profile", "epr\n"),
        ("-psh", &["-i"], "etc-profile", "epr\n"),
        ("psh", &["-l"], "etc-profile", "epr\n"),
        ("psh", &["--login"], "etc-profile", "epr\n"),
        ("psh", &["--posix", "-l"], "etc-profile", "epr\n"),
        ("psh", &["-l"], "missing", "pr\n"),
        ("psh", &[], "etc-profile", "r\n"),
        ("psh", &["-i"], "etc-profile", "r\n"),
        ("-psh", &["--pure"], "etc-profile", "\n"),
        ("-psh", &["--agent"], "etc-profile", "\n"),
    ];
    for &(arg0, flags, etc, want) in rows {
        let mut psh = Command::new(common::PSH);
        psh.arg0(arg0).args(flags).args(["-c", "echo ${O-}"]);
        psh.env("HOME", &dir.0).env("XDG_CONFIG_HOME", &dir.0).env_remove("ENV");
        psh.env("PSH_TEST_ETC_PROFILE", dir.0.join(etc));
        let out = common::run_with(&mut psh);
        assert_eq!(stdout(&out), want, "{arg0} {flags:?} {etc}: {}", stderr(&out));
    }
}

/// Rows: flags, script, stdout, status, a text of the one line of standard error (empty: none) and
/// the lines of the trace file `t` as `status cwd argv`, two spaces apart; `.` is the
/// scratch folder.
#[test]
fn trace_lines() {
    const T: &str = "--trace t";
    const ALL: &str = r#"x=1; if :; then echo a; fi; env sleep 0.1; f() { sh -c 'exit 3'; }; f y
        env echo p | env sh -c 'cat; sleep 0.1'; : "$(printf '\377')"; cd /tmp; pwd"#;
    const LINES: &str = r#"0 . [":"]  0 . ["echo","a"]  0 . ["env","sleep","0.1"]
3 . ["sh","-c","exit 3"]  3 . ["f","y"]  0 . ["env","echo","p"]  0 . ["env","sh","-c","cat; sleep 0.1"]
0 . ["printf","\\377"]  0 . [":","�"]  0 . ["cd","/tmp"]  0 /tmp ["pwd"]"#;
    // The trace descriptor is not one of the script or of its programs.
    const FD: &str =
        r#""$0" --trace-fd 3 -c 'sh -c "readlink /proc/\$\$/fd/* | grep -c /t\$"' 3>t"#;
    const UNSEEN: &str = r#"1 . ["sh","-c","readlink /proc/$$/fd/* | grep -c /t$"]"#;
    // A command that can not be waited for has its line first, and `$!` stays its program.
    const LAST: &str = "P=$$; export P; env sh -c '[ $PPID = $P ] && echo up; exit 4' & wait
        (command -p exec true); f() { exec sh -c 'exit 6'; }; f";
    const FIRST: &str = r#"0 . ["export","P"]  0 . ["env","sh","-c","[ $PPID = $P ] && echo up; exit 4"]
0 . ["wait"]  0 . ["command","-p","exec","true"]  0 . ["exec","sh","-c","exit 6"]  0 . ["f"]"#;
    // A shell that waits only for the line holds no pipe of its program.
    const ENDS: &str = r"sh -c 'exec 1>&-; until [ -e a ]; do sleep 0.01; done' | sh -c 'cat; : >a'
        (sh -c 'exec 1>&- 3>&-; until [ -e b ]; do sleep 0.01; done') 3>&1 | sh -c 'cat; : >b'
        sh -c 'yes 2>/dev/null; : >c' | sh -c 'exec <&-; until [ -e c ]; do sleep 0.01; done'";
    // Nor does a signal to it end it before its program ends.
    const SIGNALS: &str = r"(sh -c 'for s in INT QUIT HUP TERM; do kill -$s $PPID; done; exit 7')
        echo $?";
    const IGNORED: &str = r#"7 . ["sh","-c","for s in INT QUIT HUP TERM; do kill -$s $PPID; done; exit 7"]
0 . ["echo","7"]"#;
    // A script can use the number of the trace.
    const TAKEN: &str = "exec 100>x; echo a; cat x; exec 100>&-; echo b";
    const MOVED: &str =
        r#"0 . ["exec"]  0 . ["echo","a"]  0 . ["cat","x"]  0 . ["exec"]  0 . ["echo","b"]"#;
    const PIPE: &str = r#""$0" --trace-fd 3 -c 'sleep 0.2; echo a; echo b' 3> >(:)"#;
    let rows: &[(&str, &str, &str, i32, &str, &str)] = &[
        (T, ALL, "a\np\n/tmp\n", 0, "", LINES),
        ("", FD, "0\n", 1, "", UNSEEN),
        (T, TAKEN, "a\nb\n", 0, "", MOVED),
        (T, "echo >&100", "", 2, "bad fd number", r#"2 . ["echo"]"#),
        (T, ": >${t?gone}", "", 2, "gone", r#"2 . [":"]"#),
        ("--trace /dev/null", ENDS, "", 0, "", ""),
        (T, SIGNALS, "7\n", 0, "", IGNORED),
        (T, LAST, "up\n", 6, "", FIRST),
        (
            "--trace /dev/full",
            "f() { echo a; }; f; echo b",
            "a\nb\n",
            0,
            "trace: No space left",
            "",
        ),
        ("", PIPE, "a\nb\n", 0, "trace: Broken pipe", ""),
        ("--trace /no/f", ":", "", 2, "--trace: /no/f: No such file or directory", ""),
        ("--trace-fd 9", ":", "", 2, "--trace-fd: 9: Bad file number", ""),
        ("--trace-fd x", ":", "", 2, "--trace-fd: x: not a descriptor", ""),
        ("--trace t --trace-fd 1", ":", "", 2, "--trace-fd: only one trace", ""),
    ];
    for &(flags, script, want_out, status, want_err, lines) in rows {
        let dir = common::TempDir::new();
        let now = || std::time::UNIX_EPOCH.elapsed().expect("clock").as_millis();
        let before = now();
        let out = common::run_in(&dir, &flags.split_whitespace().collect::<Vec<_>>(), script);
        let took = now() - before;
        let err = stderr(&out);
        assert_eq!(out.status.code(), Some(status), "{script}: {err}");
        assert_eq!(stdout(&out), want_out, "{script}");
        assert_eq!(err.lines().count(), usize::from(!want_err.is_empty()), "{script}: {err}");
        assert!(err.contains(want_err), "{script}: {err}");
        let trace = std::fs::read_to_string(dir.0.join("t")).unwrap_or_default();
        let got = trace.lines().map(|text| {
            let line: serde_json::Value = serde_json::from_str(text).expect(text);
            let number = |key: &str| u128::from(line[key].as_u64().expect(text));
            assert!((before..=before + took).contains(&number("start")), "{text}");
            let least = if line["argv"][2] == "0.1" { 100 } else { 0 };
            assert!((least..=took).contains(&number("dur_ms")), "{text}");
            assert_eq!(line["type"], "cmd", "{text}");
            let cwd = line["cwd"].as_str().expect(text);
            let cwd = if std::path::Path::new(cwd) == dir.0 { "." } else { cwd };
            format!("{} {cwd} {}", line["status"], line["argv"])
        });
        assert_eq!(got.collect::<Vec<_>>().join("\n"), lines.replace("]  ", "]\n"), "{script}");
    }
}

/// `psh history import`: the format, the file text, and the (time in ms, command) entries that the
/// history file then holds, in order. A line with no time takes the time before it.
type Import = (&'static str, &'static [u8], &'static [(u64, &'static str)]);

const IMPORTS: &[Import] = &[
    (
        "zsh",
        b": 1700000100:0;echo b\n: 1700000000:2;echo a\\\nmore\nplain\n\n: 1700000200:0;echo \x83\xe3\x83\x89\n",
        &[(1_700_000_000_000, "echo a\nmore"), (1_700_000_000_000, "plain"), (1_700_000_100_000, "echo b"),
            (1_700_000_200_000, "echo \u{e9}"),
        ],
    ),
    (
        "bash",
        b"#1700000000\necho one\n#1700000050\necho two\nls\n",
        &[(1_700_000_000_000, "echo one"), (1_700_000_050_000, "echo two"), (1_700_000_050_000, "ls")],
    ),
    (
        "fish",
        b"- cmd: echo one\n  when: 1700000000\n  paths:\n    - /tmp\n- cmd: echo two\\nx\\\\y\n  when: 1700000050\nnoise\n",
        &[(1_700_000_000_000, "echo one"), (1_700_000_050_000, "echo two\nx\\y")],
    ),
];

#[test]
fn history_import_reads_old_files_and_adds_nothing_twice() {
    for &(format, text, want) in IMPORTS {
        let dir = common::TempDir::new();
        let file = dir.file("old", text, 0o600);
        let run = || {
            let mut cmd = Command::new(common::PSH);
            cmd.args(["-c", &format!("history import {format} '{}'", file.display())]);
            common::run_with(cmd.env("HOME", &dir.0).env_remove("XDG_DATA_HOME"))
        };
        let history = dir.0.join(".local/share/pumice/history");
        for count in [want.len(), 0] {
            let out = run();
            assert_eq!(stdout(&out), format!("imported {count}\n"), "{format}: {}", stderr(&out));
            let saved = std::fs::read_to_string(&history).expect("history file");
            let got: Vec<(u64, String)> = saved
                .lines()
                .map(|l| serde_json::from_str::<serde_json::Value>(l).expect("json line"))
                .map(|e| {
                    (e["t"].as_u64().expect("time"), e["cmd"].as_str().expect("cmd").to_owned())
                })
                .collect();
            let want: Vec<_> = want.iter().map(|&(t, c)| (t, c.to_owned())).collect();
            assert_eq!(got, want, "{format}");
        }
    }
}

#[test]
fn history_import_rejects_a_bad_format_and_a_missing_file() {
    for args in ["import nope /dev/null", "import bash /nonexistent/h", "import", "", "list"] {
        let out = common::run_with(
            Command::new(common::PSH)
                .args(["-c", &format!("history {args}")])
                .env("HOME", "/nonexistent"),
        );
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(stderr(&out).contains("history import"), "{args:?}: {}", stderr(&out));
    }
}

/// `history` is a built-in, not an operand: a script file of that name runs with `import` as its
/// first argument (XCU `sh`, OPERANDS).
#[test]
fn a_script_named_history_gets_its_operands() {
    let dir = common::TempDir::new();
    let _script = dir.file("history", b"printf '%s\\n' \"$1\"\n", 0o644);
    let out = common::run_with(
        Command::new(common::PSH)
            .args(["--", "history", "import"])
            .current_dir(&dir.0)
            .env("HOME", &dir.0),
    );
    assert_eq!(
        (stdout(&out).as_str(), out.status.code()),
        ("import\n", Some(0)),
        "{}",
        stderr(&out)
    );
}

type Line = (&'static str, u32, u32, &'static str, u8, &'static str);

/// Rows: flags, script, status, and (kind, line, col, command, status, message) of each line.
#[test]
fn json_error_lines() {
    const A: &str = "--agent";
    const J: &str = "--json-errors";
    const E: &str = "exit status 1";
    const SYNTAX: &str = "syntax error: expected a command, found `fi`";
    const SOURCED: &str = "./f: syntax error: expected a command, found `fi`";
    const NO_OPTION: &str = "--nosuch: option not supported yet";
    const NO_FILE: &str = "/no/f: No such file or directory";
    const NESTED: &str = "f: recursion too deep (FUNCNEST=3)";
    let rows: &[(&str, &str, i32, &[Line])] = &[
        (J, ":\nfi", 2, &[("parse", 2, 1, "", 2, SYNTAX)]),
        (J, "echo fi >f; . ./f", 2, &[("parse", 1, 1, "", 2, SOURCED)]),
        (J, "echo é; fi", 2, &[("parse", 1, 10, "", 2, SYNTAX)]),
        ("--agent -i", ":", 2, &[("exec", 0, 0, "", 2, "--agent: can not be interactive")]),
        ("--nosuch --json-errors", ":", 2, &[("exec", 0, 0, "", 2, NO_OPTION)]),
        (J, "true; nosuch", 127, &[("exec", 1, 7, "", 0, "nosuch: not found")]),
        (J, ":\necho >/no/f", 2, &[("exec", 2, 6, "", 0, NO_FILE)]),
        (A, "echo $X", 2, &[("exec", 1, 6, "", 2, "X: parameter not set")]),
        (A, "echo ${x?gone}", 2, &[("exec", 1, 6, "", 2, "x: gone")]),
        (A, "FUNCNEST=3\nf() { f; }; f", 1, &[("exec", 2, 7, "", 1, NESTED)]),
        (A, "set -o nosuch", 2, &[("exec", 1, 1, "", 2, "set: Illegal option -o nosuch")]),
        (A, ": >/no/f", 2, &[("exec", 1, 3, "", 2, NO_FILE)]),
        // The shell goes on: the status of the line stays unknown.
        (
            A,
            "set +e; command set -o nosuch",
            2,
            &[("exec", 1, 9, "", 0, "set: Illegal option -o nosuch")],
        ),
        (A, ":\n false", 1, &[("status", 2, 2, "false", 1, E)]),
        (A, "false | true", 1, &[("status", 1, 1, "false", 1, E)]),
        (A, "true |\nfalse", 1, &[("status", 2, 1, "false", 1, E)]),
        (
            A,
            "false |\n sh -c 'exit 3' | true",
            3,
            &[("status", 2, 2, "sh -c 'exit 3'", 3, "exit status 3")],
        ),
        (A, "(false); :", 1, &[("status", 1, 1, "", 1, E)]),
        (A, "shopt -s lastpipe; :|false", 1, &[("status", 1, 22, "false", 1, E)]),
        (
            A,
            ": ; shopt -s failglob; /*/no/f",
            1,
            &[("exec", 1, 24, "", 0, "no match: /*/no/f"), ("status", 1, 24, "", 1, E)],
        ),
        (A, "set +e; false; :", 0, &[]),
    ];
    for &(flag, script, status, lines) in rows {
        let out =
            common::run_in(&common::TempDir::new(), &flag.split(' ').collect::<Vec<_>>(), script);
        assert_eq!(out.status.code(), Some(status), "{script}");
        let got = stderr(&out);
        let got = got.lines().map(|l| serde_json::from_str::<serde_json::Value>(l).expect(l));
        let want = lines.iter().map(|&(kind, line, col, command, code, message)| {
            serde_json::json!({"type": "error", "kind": kind, "line": line, "col": col,
                "command": command, "status": code, "message": message})
        });
        assert_eq!(got.collect::<Vec<_>>(), want.collect::<Vec<_>>(), "{script}");
    }
    // The column is that of `{` or of the call: the size of the environment decides where the stack ends.
    let deep = stderr(&common::run_in(&common::TempDir::new(), &[A], "f() { f; }\nf"));
    let mut got: serde_json::Value = serde_json::from_str(&deep).expect(&deep);
    got["col"] = 0.into();
    let want = serde_json::json!({"type": "error", "kind": "exec", "line": 1, "col": 0,
        "command": "", "status": 1, "message": "f: recursion too deep"});
    assert_eq!(got, want);
}

/// With `--json-errors`, the Lua errors of `config.lua` and of a hook are JSON lines, with a
/// newline of the message inside the string. `io.stderr:write` of the user stays as written.
#[test]
fn lua_errors_are_json_lines() {
    let rows = [
        ("error('a\\nb', 0)", ":", Some("a\nb")),
        ("psh.hook('cd', function() error('x\\ny', 0) end)", "cd /", Some("x\ny")),
        ("psh.prompt{left=function() error('p\\nq', 0) end}", "", Some("p\nq")),
        ("io.stderr:write('raw\\n')", ":", None),
    ];
    for (config, script, message) in rows {
        let dir = common::TempDir::new();
        std::fs::create_dir_all(dir.0.join("c/pumice")).expect("folder");
        dir.file("c/pumice/config.lua", config.as_bytes(), 0o644);
        let mut command = Command::new(common::PSH);
        command.args(["-i", "--json-errors"]).env("HOME", &dir.0);
        command.args(["-c", script].iter().take_while(|_| !script.is_empty()));
        let got = stderr(&common::run_with(command.env("XDG_CONFIG_HOME", dir.0.join("c"))));
        let Some(message) = message else {
            assert_eq!(got, "raw\n", "{config}");
            continue;
        };
        let line: serde_json::Value =
            serde_json::from_str(got.lines().next().unwrap_or_default()).unwrap_or_default();
        let text = line["message"].as_str().unwrap_or_default();
        assert!(text.ends_with(message) && line["kind"] == "exec", "{config}: {got}");
    }
}

/// A chunk of bytecode can crash Lua: `load`, `loadfile` and `dofile` of user code read text only.
#[test]
fn lua_loads_text_only() {
    let dir = common::TempDir::new();
    std::fs::create_dir_all(dir.0.join("c/pumice")).expect("folder");
    let bin = dir.0.join("bin.luac");
    let config = format!(
        "local f = io.open('{0}', 'wb'); f:write(string.dump(function() end)); f:close()\n\
         io.write(load('return 1')(), tostring(load(string.dump(function() end))), \
         tostring(loadfile('{0}')), tostring(pcall(dofile, '{0}')))\n\
         package.path = '{1}/?.lua'; io.open('{1}/probe.lua', 'wb'):write(string.dump(function() \
         return 42 end)):close(); io.write(tostring(pcall(require, 'probe')))",
        bin.display(),
        dir.0.display()
    );
    dir.file("c/pumice/config.lua", config.as_bytes(), 0o644);
    let mut command = Command::new(common::PSH);
    command.args(["-i", "-c", ":"]).env("HOME", &dir.0).env("XDG_CONFIG_HOME", dir.0.join("c"));
    assert_eq!(stdout(&common::run_with(&mut command)), "1nilnilfalsefalse");
}

/// Rows: flags, script, stdout, status and the start of standard error (empty: none). Each row ends
/// before its sleeps do, also when a program or its child ignores SIGTERM, and leaves no `sleep LEFT`
/// of a group that it made.
#[test]
#[expect(clippy::too_many_lines, reason = "one table of rows")]
fn limits_end_a_run_or_a_command() {
    const T: &str = "--timeout 0.3";
    const C: &str = "--cmd-timeout 0.3";
    const TEXT: &str = "psh: timeout";
    const TRAPS: &str = r#"sh -c 'trap "" TERM; sleep 30'"#;
    const RUN: &str = r#"{"col":0,"command":"","kind":"timeout","line":0,"message":"timeout","status":124,"type":"error"}"#;
    const ONE: &str = r#"{"col":1,"command":"sleep 30","kind":"timeout","line":1,"message":"timeout","status":124,"type":"error"}"#;
    // A command that a timeout ends has its trace line, also in a stage of a pipeline.
    const SEEN: &str = r#"sleep 30 | :; sleep 30; grep -c '"status":124' t"#;
    const STAGE: &str = r#""$0" --timeout 1 --trace t -c 'true | sh -c "trap \"\" TERM; sleep 30"'
        grep -c '"status":124' t"#;
    // A signal to the shell, or to the process that waits for a command, goes on to the group.
    const KILL: &str =
        r#""$0" --timeout 9 -c 'sleep 30; :' & sleep 0.2; kill $!; wait $!; echo $?"#;
    const WAITER: &str = "sh -c 'kill $PPID; sleep 30'; echo $?";
    // Not timed: a builtin, a function and the process of `$!`. Timed: a program of a list.
    const OWN: &str = "f() { sleep 0.5 & wait $!; }; f; echo $?; { sleep 30; echo $?; } & wait";
    // No core file: a dump of the abort is slow on a loaded host.
    const GROW: &str =
        r#"ulimit -c 0; "$0" --rlimit as=50000000 -c 'x=a; while :; do x=$x$x; done'; echo $?"#;
    // It starts large: a debug build on a small CI machine is slow to get there from one byte.
    const CALLS: &str = r#"printf -v x %9999999s; f() { f "$1$1"; }; f "$x""#;
    // A child ends alone, and no `EXIT` trap runs: it could need memory.
    const SHORT: &str =
        "trap 'echo no' EXIT; g() { x=a; while :; do x=$x$x; done; }; (g); echo $?; g";
    // A read that is too large for the memory is an error of its command.
    const LARGE: &str = "truncate -s 1G s; command . ./s; echo $?; x=$(<s); echo $?; x=$(head -c 99999999 /dev/zero)";
    const NO_ROOM: &str = "psh: line 1: .: cannot open ./s: out of memory\npsh: line 1: s: out of memory\npsh: line 1: read: out of memory\n";
    const MEMORY: &str = r#"{"col":0,"command":"","kind":"limit","line":0,"message":"out of memory","status":2,"type":"error"}"#;
    // `$PPID` is the parent of the script's process, and an end that is seen late is the script's.
    const PARENT: &str = "read -r _ _ _ top _ </proc/$$/stat; echo $((top - PPID))";
    const LATE: &str = "read -r _ _ _ top _ </proc/$$/stat
        { until grep -q ') Z ' /proc/$$/stat; do sleep 0.02; done; sleep 0.5; kill -CONT $top; } >/dev/null 2>&1 &
        kill -STOP $top; echo done";
    // After the end of the run, a trap starts programs, and `compgen -C` starts one at any time.
    const AFTER: &str = r#"trap 'trap "" TERM; sleep LEFT >/dev/null 2>&1' TERM
        sh -c 'trap "" TERM; sleep 30'"#;
    const PIPED: &str =
        r#"trap 'trap "" TERM; sleep 0.3; sleep LEFT 2>/dev/null >&2 | :' TERM; sleep 30"#;
    const LIST: &str = r#"exec 2>/dev/null; compgen -C 'sh -c "exec sleep LEFT"'"#;
    // `--max-output`: `O` also caps a script that runs `yes`.
    const O: &str = "--max-output 3 --rlimit cpu=5";
    const OVER: &str = "psh: output cut at 3 bytes";
    const CUT5: &str = "12345\npsh: output cut at 5 bytes\n";
    const LIMIT: &str = r#"{"col":1,"command":"env printf 1234567890","kind":"limit","line":1,"message":"output cut at 5 bytes","status":0,"type":"error"}"#;
    const Y: &str =
        "y\ny\npsh: output cut at 3 bytes\n141\ny\ny\npsh: output cut at 3 bytes\n141\n2\n";
    const YES: &str = "yes; echo $?; true | yes; echo $?; env grep -c ':141' t";
    // Not counted: a file, an inner stage, a substitution, a builtin, a function, `exec`.
    const FREE: &str = "env echo 1234 100>x >f; read a <f; env echo 5678 | { read b; echo $a $b; }
        f() { echo $(env echo abcd); }; f; exec env echo efgh";
    // A script with no `#!` runs in the child, which must not keep the read end.
    const BARE: &str = "echo 'while :; do echo y; done' >s; chmod +x s; ./s";
    const SLEEPS: &str =
        "env sh -c 'printf 123456; sleep 30'; echo $?; env sh -c 'printf 12\\\\n; sleep 30'";
    const SIZES: &str = r#"for n in 9000 99999; do "$0" --max-output $n -c 'head -c 70000 /dev/zero' | wc -c; done"#;
    const GONE: &str =
        r#""$0" --max-output 99999 --rlimit cpu=5 -c 'yes; echo $? >&2' | head -c 2"#;
    const FULL: &str = r#""$0" --max-output 9 -c 'env echo' >/dev/full"#;
    // A timeout ends a program also when no one reads the output of the shell.
    const STALL: &str = r#""$0" --max-output 999999 --cmd-timeout 0.3 -c 'env sh -c "trap \"echo term >&2; : >termed; exit\" TERM; yes"' |
        { n=0; until [ -e termed ] || [ $((n += 1)) -gt 200 ]; do sleep 0.05; done; echo read >&2; cat >/dev/null; }"#;
    // A command that redirects its standard output is not capped, also back to the same file.
    const MOVED: &str =
        "exec 3>&1; env printf 1234 >&3; true | env printf 5678 >&3; command env printf abcd >&3
        env printf efgh >>/dev/stdout; env printf ijkl 1<>/dev/stdout
        { env printf mnop; } >&3; true | (env printf qrst) >&3; f() { env printf uvwx; }; f >&3";
    const NULL: &str = r#""$0" --max-output 3 -c 'env printf 123456 >/dev/null' >/dev/null"#;
    // The timeouts also end the copy to a reader that does not read, with or without the program.
    // The trap keeps the script to reap its child: an orphan would hold the group in a test.
    const UNREAD: &str = r#"for t in --cmd-timeout --timeout; do for n in 1048576 100000; do
        { "$0" --max-output 1000000 $t 0.2 -c "trap : TERM; head -c $n /dev/zero"; echo $? >&2; } 2>>$t$n |
        { until grep -qx 124 ./$t$n 2>/dev/null; do sleep 0.05; done; echo read >>./$t$n
        cat >/dev/null; } & done; done; wait; cat ./--* >&2"#;
    let late = "psh: timeout\n124\nread\n".repeat(4);
    let rows: &[(&str, &str, &str, i32, &str)] = &[
        ("--timeout 9", PARENT, "0\n", 0, ""),
        (T, LATE, "done\n", 0, ""),
        // A script that ends with 124 by itself is no timeout, when the supervisor wakes late.
        (T, "kill -STOP $PPID; { sleep 0.5; kill -CONT $PPID; } & exit 124", "", 124, ""),
        ("--timeout 0.3 --cmd-timeout 9", AFTER, "", 124, TEXT),
        ("--timeout 0.3 --trace t", PIPED, "", 124, TEXT),
        (T, LIST, "", 124, TEXT),
        ("--timeout 0.3 --json-errors", "sleep 30", "", 124, RUN),
        (T, "sleep 30 | { read x; }", "", 124, TEXT),
        (T, "sleep 30 & wait", "", 124, TEXT),
        (T, "while :; do :; done", "", 124, TEXT),
        (T, TRAPS, "", 124, TEXT),
        (T, "trap 'sleep 0.3; echo term' TERM; sleep 30; echo on", "term\non\n", 124, TEXT),
        ("--timeout 9 --cmd-timeout 9", "echo a | cat; sh -c 'exit 3'", "a\n", 3, ""),
        ("", KILL, "143\n", 0, ""),
        ("--cmd-timeout 9", WAITER, "143\n", 0, ""),
        (C, "sleep 30; echo next $?", "next 124\n", 0, TEXT),
        (C, r#"sh -c '(trap "" TERM; sleep 30) & sleep 30'"#, "", 124, TEXT),
        (C, "x=$(sleep 30); echo $?; (sleep 30); echo $?", "124\n124\n", 0, TEXT),
        (C, OWN, "0\n124\n", 0, TEXT),
        ("--agent --cmd-timeout 0.3", "sleep 30; echo no", "", 124, ONE),
        ("--cmd-timeout 0.3 --trace t", SEEN, "2\n", 0, TEXT),
        ("", STAGE, "1\n", 0, TEXT),
        ("--timeout 0.3 --cmd-timeout 0.3", TRAPS, "", 124, TEXT),
        ("--rlimit nofile=16", "exec 3<&0; ulimit -n; ulimit -Hn", "16\n16\n", 0, ""),
        ("--rlimit nofile=16", "exec 19<&0; echo no", "", 2, "psh: line 1: "),
        ("--rlimit cpu=1,nofile=32", "ulimit -t; ulimit -n", "1\n32\n", 0, ""),
        ("--rlimit cpu=1", "sh -c 'while :; do :; done'", "", 137, ""),
        ("", GROW, "2\n", 0, "psh: out of memory\n"),
        ("--rlimit as=50000000", CALLS, "", 2, "psh: out of memory\n"),
        ("--rlimit as=50000000", SHORT, "2\n", 2, "psh: out of memory\npsh: out of memory\n"),
        ("--rlimit as=50000000", LARGE, "2\n1\n", 2, NO_ROOM),
        ("--rlimit as=50000000 --json-errors", "x=a; while :; do x=$x$x; done", "", 2, MEMORY),
        ("--timeout 0", ":", "", 2, "psh: --timeout: 0: not a positive number of seconds"),
        ("--timeout inf", ":", "", 2, "psh: --timeout: inf: not a positive number of seconds"),
        ("--cmd-timeout 1s", ":", "", 2, "psh: --cmd-timeout: 1s: not a positive number"),
        ("--timeout", "", "", 2, "psh: --timeout: -c: not a positive number"),
        ("--timeout 1 --timeout 2", ":", "", 2, "psh: --timeout: given twice"),
        ("--cmd-timeout 1 -i", ":", "", 2, "psh: a timeout: can not be interactive"),
        (
            "--rlimit stack=1",
            ":",
            "",
            2,
            "psh: --rlimit: stack=1: not cpu=N, as=N, nofile=N, data=N",
        ),
        ("--rlimit nofile=x", ":", "", 2, "psh: --rlimit: nofile=x: not cpu=N"),
        ("--rlimit cpu=1 --rlimit cpu=1", ":", "", 2, "psh: --rlimit: given twice"),
        ("--rlimit nofile=99999999999", ":", "", 2, "psh: --rlimit: Operation not permitted"),
        (
            "--json-errors --rlimit x",
            ":",
            "",
            2,
            r#"{"col":0,"command":"","kind":"exec","line":0,"message":"--rlimit: x: "#,
        ),
        ("--max-output 5 --json-errors", "env printf 1234567890", CUT5, 0, LIMIT),
        ("--max-output 3", "env printf 12; env printf '3\n'", "123\n", 0, ""),
        ("--max-output 3", FREE, "1234 5678\nabcd\nefgh\n", 0, ""),
        (
            "--max-output 3",
            "env sh -c 'echo err >&2'; env echo 1234 | cat",
            "123\npsh: output cut at 3 bytes\n",
            0,
            "err\npsh: output cut",
        ),
        ("--max-output 3 --rlimit cpu=5 --trace t", YES, Y, 0, OVER),
        (O, BARE, "y\ny\npsh: output cut at 3 bytes\n", 141, OVER),
        (
            "--max-output 3 --cmd-timeout 0.3",
            SLEEPS,
            "123\npsh: output cut at 3 bytes\n124\n12\n",
            124,
            OVER,
        ),
        ("", SIZES, "9031\n70000\n", 0, "psh: output cut at 9000 bytes"),
        ("", GONE, "y\n", 0, "141"),
        ("", FULL, "", 0, "psh: line 1: --max-output: No space"),
        ("", STALL, "", 0, "term\n"),
        ("--max-output 0", ":", "", 2, "psh: --max-output: 0: not a positive"),
        ("--max-output 1 --max-output 1", ":", "", 2, "psh: --max-output: given twice"),
        ("--max-output 1 -i", ":", "", 2, "psh: --max-output: can not be interactive"),
        ("--max-output 3", MOVED, "12345678abcdefghijklmnopqrstuvwx", 0, ""),
        ("", NULL, "", 0, ""),
        ("", UNREAD, "", 0, &late),
    ];
    // Its own for each run of this test, so that a search finds no sleep of another.
    let left = format!("29.{}", std::process::id());
    // The rows run at the same time: some of them sleep for seconds.
    std::thread::scope(|scope| {
        for &(flags, script, want_out, status, want_err) in rows {
            let script = script.replace("LEFT", &left);
            scope.spawn(move || {
                let args: Vec<_> = flags.split_whitespace().collect();
                let clock = std::time::Instant::now();
                let out = common::run_in(&common::TempDir::new(), &args, &script);
                let (took, err) = (clock.elapsed(), stderr(&out));
                // A CPU limit counts the CPU time of the run, which a loaded host slows down.
                let wide = if flags.contains("rlimit") { 30 } else { 10 };
                assert!(took.as_secs() < wide, "{flags} {script}: {took:?} {err}");
                assert_eq!(out.status.code(), Some(status), "{flags} {script}: {err}");
                assert_eq!(stdout(&out), want_out, "{flags} {script}");
                assert!(err.starts_with(want_err), "{flags} {script}: {err}");
                assert_eq!(err.is_empty(), want_err.is_empty(), "{flags} {script}: {err}");
            });
        }
    });
    // A gone group ends the wait before the 2 s of grace. One quick run proves it: a full wait is never shorter.
    let in_time = |_| {
        let clock = std::time::Instant::now();
        let out =
            common::run_in(&common::TempDir::new(), &["--timeout", "0.1"], "while :; do :; done");
        out.status.code() == Some(124) && clock.elapsed().as_millis() < 2000
    };
    assert!((0..5).any(in_time), "the wait lasts as long as the grace");
    // A process that got `SIGKILL` can take a moment to go.
    std::thread::sleep(std::time::Duration::from_millis(200));
    let cmdline = format!("sleep\0{left}\0").into_bytes();
    let all = std::fs::read_dir("/proc").expect("/proc").flatten();
    let alive: Vec<_> = all
        .filter(|one| std::fs::read(one.path().join("cmdline")).is_ok_and(|line| line == cmdline))
        .map(|one| one.file_name())
        .collect();
    if !alive.is_empty() {
        drop(Command::new("kill").args(&alive).status());
    }
    assert!(alive.is_empty(), "still running: sleep {left}: {alive:?}");
}

/// Rows: flags, script, standard output, status, standard error. The sizes of `ulimit` are blocks of 512 bytes for
/// `-f` and KiB for `-d`.
#[test]
#[expect(clippy::too_many_lines, reason = "one table of rows")]
fn session_limits() {
    const SHOW: &str = "ulimit -Sf; ulimit -Hf; ulimit -Sd; ulimit -Hd";
    const FREE: &str = "unlimited\nunlimited\nunlimited\nunlimited\n";
    const AGENT: &str = "134217728\nunlimited\nunlimited\nunlimited\n";
    // Tasks of the user, or of the host, can make the number larger, and a hard limit smaller.
    const PIDS: &str = "s=$(ulimit -Sp) h=$(ulimit -Hp); [ $s = $h ] || [ $s -ge 4096 ] && echo ok";
    const BIG: &str = "head -c 9999 /dev/zero >f || echo $?; echo on";
    const GROW: &str = "x=a; while :; do x=$x$x; done";
    const FILE: &str = "psh: line 1: head -c 9999 /dev/zero >f: file over 1K; --limits file_size=SIZE changes it\n";
    const WRITE: &str =
        "psh: line 1: printf: write error: File too large; --limits file_size=SIZE changes it\n";
    const FILE_JSON: &str = r#"{"col":1,"command":"","kind":"limit","line":1,"message":"head -c 9999 /dev/zero >f: file over 1K; --limits file_size=SIZE changes it","status":153,"type":"error"}"#;
    const WRITE_JSON: &str = r#"{"col":1,"command":"","kind":"limit","line":1,"message":"printf: write error: File too large; --limits file_size=SIZE changes it","status":0,"type":"error"}"#;
    const MEMORY: &str = "psh: out of memory; --limits memory=SIZE changes it\n";
    const MEMORY_JSON: &str = r#"{"col":0,"command":"","kind":"limit","line":0,"message":"out of memory; --limits memory=SIZE changes it","status":2,"type":"error"}"#;
    const CD: &str = r#"{"col":1,"command":"","kind":"exec","line":1,"message":"cd: can't cd to /no; --limits pids=N changes it","status":0,"type":"error"}"#;
    // A hook that catches an error at a limit leaves nothing for the next error, which is of no limit.
    const CAUGHT: &str = r#"truncate -s 1G big; mkdir -p .config/pumice
        echo 'psh.hook("prompt", function() assert(not pcall(psh.run, "cat big")) end)' >.config/pumice/config.lua
        echo '{ :; } </nope' | HOME=$PWD "$0" --json-errors --limits memory=60M -i 2>&1 | grep -o '"kind":.*nope: '"#;
    const READ: &str = "psh: line 1: s: out of memory; --limits memory=SIZE changes it\n";
    // A nested shell adds nothing to the limit that is there, and only an option raises it, up to the hard one.
    const NESTED: &str = r#"s=$(ulimit -Sp); "$0" --agent -c "[ \$(ulimit -Sp) -le $s ] && echo ok; ulimit -Sf"
        "$0" --agent --limits file_size=4K -c 'ulimit -Sf'; ulimit -f 6; "$0" --agent --limits file_size=4K -c 'ulimit -Sf'"#;
    // The limit of another shell, or one that the script set, gets the text of the system.
    const OTHER: &str = r#""$0" -c 'printf %09999d 1 >f'; ulimit -Sf 1; printf %09999d 1 >f"#;
    const SYSTEM: &str = "psh: line 1: printf: write error: File too large\n";
    const MARK: &str = r#"m=$(ulimit -Sw); [ $m = unlimited ] || echo marked
        [ $("$0" --agent --timeout 9 -c 'ulimit -Sw') = $m ] && echo kept"#;
    // A shell with an ID that no process has, and one that a program replaced.
    const OLD: &str = r#"m=9223372034707292160; ulimit -Sw $m; [ $("$0" --agent -c 'ulimit -Sw') = $m ] || echo own"#;
    const GONE: &str = r#"m=$(ulimit -Sw); export m; exec sh -c '[ $("$0" --agent -c "ulimit -Sw") = $m ] || echo own' "$0""#;
    // A run that leaves a server returns at once, and what watches the server ends with it.
    const KEEPER: &str = r#"p=$("$0" --agent -c 'sleep 60 >f 2>&1 & echo $!' KEEPER)
        keepers() { [ "$(grep -lazx '[K]EEPER' /proc/[0-9]*/cmdline 2>g)" ]; }; keepers && echo seen; kill $p
        while keepers; do sleep 0.1; done; echo ok"#;
    let twice = SYSTEM.repeat(2);
    let bad = |value: &str| {
        format!("psh: --limits: {value}: not pids=N, memory=SIZE, file_size=SIZE or off\n")
    };
    let json = |line: &str| format!("{line}\n");
    let rows: &[(&str, &str, &str, i32, String)] = &[
        ("", SHOW, FREE, 0, String::new()),
        ("--agent", SHOW, AGENT, 0, String::new()),
        ("--agent", PIDS, "ok\n", 0, String::new()),
        ("--agent --limits off", SHOW, FREE, 0, String::new()),
        ("--limits off --agent", SHOW, FREE, 0, String::new()),
        (
            "--agent --limits memory=1G",
            SHOW,
            "134217728\nunlimited\n1048576\nunlimited\n",
            0,
            String::new(),
        ),
        (
            "--limits file_size=3K,memory=2M",
            SHOW,
            "6\nunlimited\n2048\nunlimited\n",
            0,
            String::new(),
        ),
        ("--limits file_size=1024", "ulimit -Sf", "2\n", 0, String::new()),
        ("--limits file_size=1T", "ulimit -Sf", "2147483648\n", 0, String::new()),
        ("--agent --rlimit fsize=1024", "ulimit -Sf; ulimit -Hf", "2\n2\n", 0, String::new()),
        ("--rlimit fsize=1024 --limits file_size=4K", "ulimit -Sf", "2\n", 0, String::new()),
        (
            "--rlimit data=99999744,nproc=9999",
            "ulimit -Hd; ulimit -Hp",
            "97656\n9999\n",
            0,
            String::new(),
        ),
        ("--agent", NESTED, "ok\n134217728\n8\n6\n", 0, String::new()),
        ("--limits file_size=1K", BIG, "153\non\n", 0, FILE.into()),
        ("--limits file_size=1K --json-errors", BIG, "153\non\n", 0, json(FILE_JSON)),
        ("--limits file_size=1K", "printf %09999d 1 >f; echo $?", "1\n", 0, WRITE.into()),
        (
            "--limits file_size=1K --json-errors",
            "printf %09999d 1 >f || :",
            "",
            0,
            json(WRITE_JSON),
        ),
        ("--limits file_size=1K", OTHER, "", 1, twice),
        ("--limits memory=50M", GROW, "", 2, MEMORY.into()),
        ("--limits memory=50M --json-errors", GROW, "", 2, json(MEMORY_JSON)),
        ("--limits memory=50M", "truncate -s 1G s; x=$(<s); echo $?", "1\n", 0, READ.into()),
        ("--limits memory=50M --rlimit data=60000000", GROW, "", 2, "psh: out of memory\n".into()),
        ("", CAUGHT, "\"kind\":\"exec\",\"line\":1,\"message\":\"/nope: \n", 0, String::new()),
        // The kind is of the error, not of its text.
        ("--json-errors", "cd '/no; --limits pids=N changes it'", "", 2, json(CD)),
        // The mark is there with a limit of processes or of the time, and a nested shell keeps it.
        ("", "ulimit -Sw", "unlimited\n", 0, String::new()),
        ("--limits file_size=1T", "ulimit -Sw", "unlimited\n", 0, String::new()),
        ("--agent --limits off --timeout 9", "ulimit -Sw", "unlimited\n", 0, String::new()),
        // Only while the shell of the mark lives and looks for the limit of processes.
        ("--timeout 9", MARK, "marked\n", 1, String::new()),
        ("", OLD, "own\n", 0, String::new()),
        ("--agent", GONE, "own\n", 0, String::new()),
        ("--limits pids=4096", MARK, "marked\nkept\n", 0, String::new()),
        ("--agent", MARK, "marked\nkept\n", 0, String::new()),
        ("", KEEPER, "seen\nok\n", 0, String::new()),
        ("--limits pids=0", ":", "", 2, bad("pids=0")),
        ("--limits pids=1K", ":", "", 2, bad("pids=1K")),
        ("--limits file_size=0K", ":", "", 2, bad("file_size=0K")),
        ("--limits memory=1k", ":", "", 2, bad("memory=1k")),
        ("--limits memory=+1", ":", "", 2, bad("memory=+1")),
        ("--limits memory=99999999T", ":", "", 2, bad("memory=99999999T")),
        ("--limits swap=1", ":", "", 2, bad("swap=1")),
        ("--limits pids=9,off", ":", "", 2, bad("pids=9,off")),
        ("--limits off --limits off", ":", "", 2, "psh: --limits: given twice\n".into()),
    ];
    std::thread::scope(|scope| {
        for (flags, script, want, status, err) in rows {
            scope.spawn(move || {
                let args: Vec<_> = flags.split_whitespace().collect();
                let out = common::run_in(&common::TempDir::new(), &args, script);
                let seen = (stdout(&out), out.status.code(), stderr(&out));
                assert_eq!(seen, ((*want).into(), Some(*status), err.clone()), "{flags} {script}");
            });
        }
    });
}

/// `PATH` has only fakes that print their arguments: no row can run a real program, and standard
/// output shows that a command ran. No row calls a function that forks, or writes to the device.
#[test]
fn footgun_guard() {
    // The scripts of a rule, split at ` @ `.
    const RM: &str = "rm -rf / @ rm -fr //usr/./ @ rm -R /etc/ @ rm /. --recursive @ rm -rf ~ @ \
        rm -r -- x /var @ rm --no-preserve-root x @ v=; rm -rf \"$v\"/ @ v=; rm -rf \"$v\"/* @ \
        set +u; rm -rf \"$no\"/* @ \"$PWD/rm\" -r / @ command rm -r / @ exec rm -r / @ \
        command -p \"$PWD/rm\" -r / @ command -pp \"$PWD/rm\" -r /usr/ @ rm -rf /tmp/.. @ cd /; rm -rf * @ \
        unguarded true; rm -r /";
    const FORK: &str = ":(){ :|:& };: @ f(){ f|f & } @ g() { g & } @ h() (h | h) @ \
        f() { { f; } & } @ f() { if :; then x | f; fi; } @ f() { :; true && f & } @ \
        f(){ \"f\" | \"f\"; } @ f(){ 'f' & } @ f(){ \\f | x; }";
    const DEVICE: &str = "true >\"$B\" @ true >>\"$B\" @ true <>\"$B\" @ true >|\"$B\" @ \
        true &>\"$B\" @ { :; } >\"$B\" @ >\"$B\" @ exec >\"$B\" @ dd of=\"$B\" @ mkfs.ext4 \"$M\"";
    const A: &str = "--agent";
    const TEXT: &str = "psh: guard: rm-root: rm -r /; use 'unguarded' to run it";
    let dir = common::TempDir::new();
    for name in ["rm", "chmod", "chown", "chgrp", "dd", "mkfs.ext4"] {
        dir.file(name, b"#!/bin/sh\necho \"ran $*\"\n", 0o755);
    }
    let block = |p: &&str| std::fs::metadata(p).is_ok_and(|m| m.file_type().is_block_device());
    let mounts = std::fs::read_to_string("/proc/self/mounts").expect("mounts");
    let m = mounts.lines().filter_map(|l| l.split(' ').next()).find(block).unwrap_or_default();
    // Nothing can open the node of systemd, which is there also when `/dev` hides every device. A
    // nix build sandbox has no block device at all.
    let nodes = ["/run/systemd/inaccessible/blk", "/dev/loop0"];
    let b = nodes.into_iter().find(block).unwrap_or_default();
    let sandbox = std::env::var_os("HOME").is_some_and(|home| home == "/homeless-shelter");
    assert!(sandbox || !b.is_empty(), "no block device for the block rows: {nodes:?}");
    let path = dir.0.to_str().expect("a UTF-8 temp folder");
    let check = |flags: &str, script: &str, want_out: &str, status: i32, want_err: &str| {
        if script.contains("$B") && b.is_empty() || script.contains("$M") && m.is_empty() {
            let skipped = format_args!("footgun_guard: no block device, not run: {script}\n");
            std::io::Write::write_fmt(&mut std::io::stderr(), skipped).expect("standard error");
            return;
        }
        let full = format!("PATH='{path}' B='{b}' M='{m}'\n{script}");
        let out = common::run_in(&dir, &flags.split_whitespace().collect::<Vec<_>>(), &full);
        let (got, err) = (stdout(&out), stderr(&out));
        assert_eq!((got.as_str(), out.status.code()), (want_out, Some(status)), "{script}: {err}");
        let named = err.contains("guard") == want_err.contains("guard");
        assert!(named && err.contains(want_err), "{flags} {script}: {err}");
    };
    let chmod = "chmod -R 7 / @ chown --recursive u /usr @ chgrp -vR g /etc @ \
        chown -R --reference x /usr @ cd /; chmod -R -w usr";
    let rules =
        [("rm-root", RM), ("chmod-root", chmod), ("fork-bomb", FORK), ("block-device", DEVICE)];
    for (rule, scripts) in rules {
        let line = format!(r#""kind":"guard","line":2,"message":"{rule}","status":1"#);
        scripts.split(" @ ").for_each(|script| check(A, script, "", 1, &line));
    }
    let json = r#"{"col":1,"command":"rm -rf /","kind":"guard","line":2,"message":"rm-root","status":1,"type":"error"}"#;
    check(A, "rm -rf /", "", 1, json);
    check("-o guard", "rm -r /", "", 1, TEXT);
    check("", "set -o guard; rm -r /; echo $?", "1\n", 0, TEXT);
    check("-o guard", "exec >\"$B\" || echo $?", "1\n", 0, "guard: block-device: >\"$B\"");
    check("-o guard", "f() { f|f; }; echo $?; command -v f", "1\n", 127, "guard: fork-bomb: f()");
    // Flags, a script that is not refused, and its standard output.
    let runs = [
        ("", "rm -r /; case $(set -o) in *guard*) echo on;; esac", "ran -r /\n"),
        ("--posix --agent", "rm -r /", "ran -r /\n"),
        ("--agent +o guard", "rm -r /", "ran -r /\n"),
        (A, "set +o guard; rm -r /", "ran -r /\n"),
        (A, "set -o guard; case $(set -o) in *guard*) echo on;; esac", "on\n"),
        (A, "unguarded rm -rf /; unguarded", "ran -rf /\n"),
        (A, "x=1 unguarded command rm -r /", "ran -r /\n"),
        (A, "command unguarded rm -r /", "ran -r /\n"),
        (A, "f() { rm -R /; }; unguarded f", "ran -R /\n"),
        ("-o guard", "unguarded true >>\"$B\"; true <\"$B\"; echo ran", "ran\n"),
        (A, "rm -r /usr/x; rm -f /; rm -- -r /", "ran -r /usr/x\nran -f /\nran -- -r /\n"),
        (A, "chmod -r /; chmod -R 7 x; dd of=x", "ran -r /\nran -R 7 x\nran of=x\n"),
        (A, "mkfs.ext4 x; rm() { echo fn; }; rm -r / >x; echo ok", "ran x\nok\n"),
        (A, "f() { f; }; g() { x | while y; do g; done; }; echo ok", "ok\n"),
        (A, "chmod -R --reference /etc x", "ran -R --reference /etc x\n"),
        (A, "chgrp -R --reference=/ x", "ran -R --reference=/ x\n"),
        (A, "cd /; rm -rf ./x; chown -R root ./x", "ran -rf ./x\nran -R root ./x\n"),
        (A, "cd; rm -rf \"\"", "ran -rf \n"),
        ("-o guard", "command unguarded true >\"$B\"; echo ran", "ran\n"),
    ];
    for (flags, script, out) in runs {
        check(flags, script, out, 0, "");
    }
    let mut pty = common::Pty::start_as(&dir, common::PSH, &[("PATH", path)]);
    pty.send("rm -r /\r");
    pty.expect(TEXT);
    pty.send("unguarded rm -r /\r");
    pty.expect("ran -r /");
    assert_eq!(pty.finish(), 0, "status of the interactive shell");
}

/// The error of the render of an async segment, which comes after the first prompt, is a
/// JSON line too.
#[test]
fn async_render_errors_are_json_lines() {
    let dir = common::TempDir::new();
    std::fs::create_dir_all(dir.0.join("config/pumice")).expect("folder");
    let config = "psh.prompt{left={{async={'sh','-c','sleep 0.3'}, \
                  render=function() error('p\\nq', 0) end}, '> '}}";
    dir.file("config/pumice/config.lua", config.as_bytes(), 0o644);
    let mut pty = common::Pty::start_with(&dir, common::PSH, &[], &["--json-errors"]);
    let out = pty.expect(r#""message":"prompt: p\nq""#);
    assert!(out.contains(r#""kind":"exec""#) || out.is_empty() || out.contains('{'), "{out:?}");
    assert_eq!(pty.finish(), 0);
}

/// `--help` names every long option of the man page, so a reader with no man page sees them all.
#[test]
fn help_names_every_long_option() {
    let out = Command::new(common::PSH).arg("--help").output().expect("psh");
    let help = stdout(&out);
    // The built-in reference after the marker has the long options of built-ins, not of psh.
    let (page, _) = include_str!("../../../man/psh.1").split_once(".\\\" docs:begin").unwrap();
    let page = page.replace('\\', "");
    let missing: Vec<&str> = page
        .split_whitespace()
        .filter(|word| word.len() > 2 && word.starts_with("--"))
        .map(|word| word.trim_end_matches(|c: char| !c.is_ascii_lowercase()))
        .filter(|option| !help.contains(option))
        .collect();
    assert_eq!((out.status.code(), missing), (Some(0), vec![]), "{help}");
}

/// A new option in `main.rs` needs its line in the man page.
#[test]
fn man_page_has_every_long_option() {
    let page = include_str!("../../../man/psh.1").replace('\\', "");
    let missing: Vec<&str> = include_str!("../src/main.rs")
        .split('"')
        .skip(1)
        .step_by(2)
        .filter(|s| {
            s.len() > 2
                && s.starts_with("--")
                && s.bytes().all(|b| b == b'-' || b.is_ascii_lowercase())
        })
        .filter(|option| !page.contains(option))
        .collect();
    assert!(missing.is_empty(), "options not in man/psh.1: {missing:?}");
}

const CONFIG: &str = include_str!("../../../examples/config.lua");
const PSHRC: &str = include_str!("../../../examples/pshrc");

/// Runs `psh args` with `HOME` and an empty standard input, as a script; `-i` makes it interactive.
fn in_home(dir: &common::TempDir, args: &[&str], stdin: &str) -> std::process::Output {
    let mut command = Command::new(common::PSH);
    command.args(args).current_dir(&dir.0).env("HOME", &dir.0).env_remove("XDG_CONFIG_HOME");
    command.env("PSH_TEST_POLICY_ROOT", &dir.0).env_remove("XDG_DATA_HOME").env("PS1", "");
    common::run_stdin(&mut command, stdin.as_bytes())
}

#[test]
fn init_config_writes_the_starters_and_keeps_files() {
    let dir = common::TempDir::new();
    let (config, rc) = (dir.0.join(".config/pumice/config.lua"), dir.0.join(".pshrc"));
    let first = in_home(&dir, &["--init-config"], "");
    let want = format!("wrote {}\nwrote {}\n", config.display(), rc.display());
    assert_eq!((stdout(&first), first.status.code()), (want, Some(0)), "{}", stderr(&first));
    assert_eq!(std::fs::read_to_string(&config).expect("config"), CONFIG);
    assert_eq!(std::fs::read_to_string(&rc).expect("rc"), PSHRC);
    // A file of the user stays as it is.
    std::fs::write(&rc, "mine\n").expect("write");
    let again = in_home(&dir, &["--init-config"], "");
    let kept = format!("kept {}\nkept {}\n", config.display(), rc.display());
    assert_eq!((stdout(&again), again.status.code()), (kept, Some(0)));
    assert_eq!(std::fs::read_to_string(&rc).expect("rc"), "mine\n");
    assert_eq!(std::fs::read_to_string(&config).expect("config"), CONFIG);
}

#[test]
fn init_config_fails_when_it_can_not_write() {
    use std::os::unix::fs::PermissionsExt as _;

    let dir = common::TempDir::new();
    std::fs::set_permissions(&dir.0, std::fs::Permissions::from_mode(0o500)).expect("chmod");
    let out = in_home(&dir, &["--init-config"], "");
    std::fs::set_permissions(&dir.0, std::fs::Permissions::from_mode(0o700)).expect("chmod");
    assert_eq!(out.status.code(), Some(1), "{}", stdout(&out));
    assert!(stderr(&out).contains("psh: --init-config: "), "{}", stderr(&out));
}

#[test]
fn init_config_takes_no_other_option() {
    let dir = common::TempDir::new();
    for args in
        [&["--init-config", "--pure"][..], &["--pure", "--init-config"], &["--init-config", "x"]]
    {
        let out = in_home(&dir, args, "");
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(stderr(&out).contains("--init-config"), "{args:?}: {}", stderr(&out));
    }
    assert!(!dir.0.join(".pshrc").exists());
}

const HINT: &str = "psh: no config yet; psh --init-config writes a commented starter\n";

/// The hint: only an interactive start with neither startup file shows it.
#[test]
fn the_hint_is_for_an_interactive_start_with_no_files() {
    // The files, the arguments and whether the hint shows.
    let rows: &[(&[&str], &[&str], bool)] = &[
        (&[], &["-i"], true),
        (&[".pshrc"], &["-i"], false),
        (&[".config/pumice/config.lua"], &["-i"], false),
        (&[], &["-i", "--pure"], false),
        (&[], &["-c", "true"], false),
        (&[], &["--agent", "-c", "true"], false),
        (&[], &["--profile", "none", "-c", "true"], false),
    ];
    for &(files, args, shown) in rows {
        let dir = common::TempDir::new();
        for file in files {
            drop(std::fs::create_dir_all(dir.0.join(file).parent().expect("parent")));
            std::fs::write(dir.0.join(file), "").expect("write");
        }
        let out = in_home(&dir, args, "exit\n");
        assert_eq!(stderr(&out).contains(HINT), shown, "{files:?} {args:?}: {}", stderr(&out));
    }
}

/// Each Lua block of the reference and of the plugin chapter in the book is a `config.lua` that starts with no
/// error.
#[test]
fn the_book_lua_reference_stays_valid() {
    let reference = [
        include_str!("../../../docs/book/src/config/lua.md"),
        include_str!("../../../docs/book/src/config/plugins.md"),
    ]
    .concat();
    let dir = common::TempDir::new();
    std::fs::create_dir_all(dir.0.join(".config/pumice")).expect("folder");
    let blocks = reference.split("```lua\n").skip(1).filter_map(|rest| rest.split("```").next());
    let mut count = 0;
    // The plugin of the sample is not installed.
    for block in blocks.filter(|block| !block.contains("psh.plugin")) {
        // The warning for slow hooks is off: a loaded host would add `psh:` lines.
        let block = format!("psh.opt.timings_warn = false; {block}");
        std::fs::write(dir.0.join(".config/pumice/config.lua"), &block).expect("write");
        let out = in_home(&dir, &["-i"], "exit\n");
        // A prompt of the block is drawn on standard error, an error of the block starts with `psh:`.
        assert!(!stderr(&out).contains("psh:"), "{block}: {}", stderr(&out));
        count += 1;
    }
    assert!(count > 20, "{count} blocks");
}

/// The examples work: no error at start, the commands that they define run.
#[test]
fn the_examples_stay_valid() {
    let dir = common::TempDir::new();
    let examples = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let config = |text: &str| {
        std::fs::create_dir_all(dir.0.join(".config/pumice")).expect("folder");
        // The warning for slow hooks is off: a loaded host would add lines to standard error.
        let text = format!("psh.opt.timings_warn = false; {text}");
        std::fs::write(dir.0.join(".config/pumice/config.lua"), text).expect("write");
    };
    std::fs::write(dir.0.join(".pshrc"), PSHRC).expect("write");
    // The sample of the README must not go stale.
    let readme = include_str!("../../../README.md");
    let sample = readme.split("```lua\n").nth(1).and_then(|rest| rest.split("```").next());
    let sample = sample.expect("a lua block in the README");
    // The plugin of the sample is not installed, and `psh.table` needs the `data` feature.
    let sample = sample
        .lines()
        .filter(|line| {
            !line.contains("psh.plugin") && (cfg!(feature = "data") || !line.contains("psh.table"))
        })
        .fold(String::new(), |all, line| all + line + "\n");
    // Interactive, with the starters; the programs of `psh.use` are not on PATH.
    for text in [CONFIG, include_str!("../../../examples/config-batteries.lua"), &sample] {
        config(text);
        let out = in_home(&dir, &["-i"], "mkcd a/b && pwd\nexit\n");
        assert_eq!(stderr(&out), "", "{text}");
        assert_eq!(stdout(&out), format!("{}/a/b\n", dir.0.display()));
    }
    // A script runs `.pshrc` to its guard.
    let script = in_home(&dir, &["-c", "echo $EDITOR; alias ll"], "");
    assert_eq!((stdout(&script), stderr(&script).contains("ll")), ("vi\n".into(), true));
    // The guard is POSIX, so `sh` and `--posix` read `.pshrc` too.
    let posix = in_home(&dir, &["--posix", "-c", "echo $EDITOR"], "");
    assert_eq!((stdout(&posix), stderr(&posix)), ("vi\n".into(), String::new()));
    // A plugin of a local folder.
    config(&format!("psh.plugin('{}')", examples.join("plugin").display()));
    let plugin = in_home(&dir, &["-i"], "hello you\nexit\n");
    assert_eq!((stdout(&plugin), stderr(&plugin)), ("hello, you\n".into(), String::new()));
    // Only a debug build reads the test policy root.
    #[cfg(feature = "test-hooks")]
    {
        let policy = dir.0.join("restricted.toml");
        std::fs::copy(examples.join("restricted.toml"), &policy).expect("copy");
        let mut command = Command::new(common::PSH);
        command.args(["--profile", "backup", "-c", "echo ok"]).current_dir("/");
        command.env("HOME", &dir.0).env("PSH_TEST_POLICY_ROOT", &dir.0);
        let out = common::run_stdin(&mut command, b"");
        assert_eq!((stdout(&out), stderr(&out)), ("ok\n".into(), String::new()));
    }
}

/// Only an interactive shell names the closest command.
#[test]
fn a_script_gets_no_suggestion() {
    for args in
        [&["-c", "claude() { :; }; cluade"][..], &["--agent", "-c", "claude() { :; }; cluade"]]
    {
        let out = psh_stdin(args, b"");
        assert_eq!(out.status.code(), Some(127), "{args:?}");
        assert!(!stderr(&out).contains("did you mean"), "{args:?}: {}", stderr(&out));
    }
}

#[test]
fn from_help_writes_a_generated_spec() {
    let dir = common::TempDir::new();
    dir.file("fake", b"#!/bin/sh\necho '  -q, --quiet  Be quiet.'\n", 0o755);
    dir.file("plain", b"#!/bin/sh\necho 'nothing here'\n", 0o755);
    let kept = dir.0.join(".local/share/pumice/generated/mine.lua");
    std::fs::create_dir_all(kept.parent().expect("parent")).expect("folder");
    std::fs::write(&kept, "return {}\n").expect("own file");
    dir.file("mine", b"#!/bin/sh\necho '  -a  A.'\n", 0o755);
    // (command, status, text that the error output has)
    let rows =
        [("fake", "0", ""), ("plain", "1", "no flags"), ("mine", "1", "not generated by psh")];
    for (name, status, note) in rows {
        let script =
            format!("PATH={}:$PATH; complete --from-help {name}; echo $?", dir.0.display());
        let mut cmd = Command::new(common::PSH);
        cmd.args(["-c", &script]);
        let out = common::run_with(cmd.env("HOME", &dir.0).env_remove("XDG_DATA_HOME"));
        assert_eq!(stdout(&out), format!("{status}\n"), "{name}: {}", stderr(&out));
        assert!(stderr(&out).contains(note), "{name}: {}", stderr(&out));
    }
    let made = std::fs::read_to_string(dir.0.join(".local/share/pumice/generated/fake.lua"));
    let made = made.expect("generated file");
    assert!(made.starts_with("-- generated by psh\n"), "{made}");
    assert!(made.contains(r#"short = "q", long = "quiet", desc = "Be quiet""#), "{made}");
    assert!(!dir.0.join(".local/share/pumice/generated/plain.lua").exists());
    assert_eq!(std::fs::read_to_string(kept).expect("kept"), "return {}\n");
}

#[test]
fn update_completions_writes_a_spec_for_each_man_page() {
    let dir = common::TempDir::new();
    for sub in ["bin", "man/man1", "man/man8", "data/pumice/generated"] {
        std::fs::create_dir_all(dir.0.join(sub)).expect("folder");
    }
    // `git` has a shipped spec, `keep` a file that psh did not write.
    for name in ["alpha", "beta", "git", "keep"] {
        let _program = dir.file(&format!("bin/{name}"), b"#!/bin/sh\n", 0o755);
    }
    let page = |flag: &str| format!(".TH X 1\n.SH OPTIONS\n.TP\n.B \\-\\-{flag}\nText.\n");
    let _plain = dir.file("man/man1/alpha.1", page("all").as_bytes(), 0o644);
    let _git = dir.file("man/man1/git.1", page("all").as_bytes(), 0o644);
    let _keep = dir.file("man/man1/keep.1", page("all").as_bytes(), 0o644);
    let _beta = dir.file("man/man8/beta.8", page("quiet").as_bytes(), 0o644);
    let gzip = Command::new("gzip").arg(dir.0.join("man/man8/beta.8")).status().expect("gzip");
    assert!(gzip.success());
    let generated = dir.0.join("data/pumice/generated");
    std::fs::write(generated.join("keep.lua"), "mine\n").expect("write");
    let run = || {
        let path = format!("{}:{}", dir.0.join("bin").display(), std::env::var("PATH").unwrap());
        let mut command = Command::new(common::PSH);
        command.arg("--update-completions").env("PATH", path).env("HOME", &dir.0);
        command.env("MANPATH", dir.0.join("man")).env("XDG_DATA_HOME", dir.0.join("data"));
        common::run_stdin(&mut command, b"")
    };
    let read = |name: &str| std::fs::read_to_string(generated.join(name)).expect(name);
    let first = run();
    assert_eq!(
        (stdout(&first), first.status.code()),
        ("written 2, skipped 2\n".to_owned(), Some(0)),
        "{}",
        stderr(&first)
    );
    assert!(read("alpha.lua").starts_with("-- generated by psh\n"));
    assert!(read("alpha.lua").contains(r#"long = "all""#));
    assert!(read("beta.lua").contains(r#"long = "quiet""#));
    assert_eq!(read("keep.lua"), "mine\n");
    assert!(!generated.join("git.lua").exists());
    // A file that psh wrote is replaced.
    std::fs::write(dir.0.join("man/man1/alpha.1"), page("other")).expect("write");
    let again = run();
    assert_eq!(stdout(&again), "written 2, skipped 2\n", "{}", stderr(&again));
    assert!(read("alpha.lua").contains(r#"long = "other""#));
    assert_eq!(read("keep.lua"), "mine\n");
}
