//! Tests of the psh binary: options, standard input and the invocation errors.

#![cfg(test)]

#[expect(dead_code, reason = "each test file uses a part of the helpers")]
mod common;

use common::{psh_stdin, stderr, stdout};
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
        (&[], b"echo a\necho \xff\n", "a\n", 2, "psh: line 2: "),
        (&[], b"echo a\necho \xff\n", "a\n", 2, "not valid UTF-8"),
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
    let tty = Command::new(common::PSH).arg("--agent").stdin(pty.slave).output().expect("psh");
    assert!(stderr(&tty).contains("can not be interactive"), "{}", stderr(&tty));
}

/// Run as `sh`, psh is in POSIX mode (0034); with any other name it is not.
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
    let ppid = psh_stdin(&["-c", "echo $PPID"], b"");
    assert_eq!(stdout(&ppid), format!("{}\n", std::process::id()), "PPID");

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

/// Rows: flags, script, status, and (kind, line, col, command, status, message) of each line (0012).
#[test]
fn json_error_lines() {
    const A: &str = "--agent";
    const J: &str = "--json-errors";
    const E: &str = "exit status 1";
    const SYNTAX: &str = "syntax error: expected a command, found `fi`";
    const SOURCED: &str = "./f: syntax error: expected a command, found `fi`";
    const NO_OPTION: &str = "--nosuch: option not supported yet";
    const NO_FILE: &str = "/no/f: No such file or directory";
    let rows: &[(&str, &str, i32, &[Line])] = &[
        (J, ":\nfi", 2, &[("parse", 2, 1, "", 2, SYNTAX)]),
        (J, "echo fi >f; . ./f", 2, &[("parse", 1, 1, "", 2, SOURCED)]),
        (J, "echo é; fi", 2, &[("parse", 1, 10, "", 2, SYNTAX)]),
        ("--agent -i", ":", 2, &[("exec", 0, 0, "", 2, "--agent: can not be interactive")]),
        ("--nosuch --json-errors", ":", 2, &[("exec", 0, 0, "", 2, NO_OPTION)]),
        (J, "true; nosuch", 127, &[("exec", 1, 7, "", 0, "nosuch: not found")]),
        (J, ":\necho >/no/f", 2, &[("exec", 2, 6, "", 0, NO_FILE)]),
        (A, "echo $X", 2, &[("exec", 1, 6, "", 0, "X: parameter not set")]),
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
}
