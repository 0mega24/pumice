//! Tests of the interactive shell through a pseudo-terminal: the prompt, the line editor and the
//! signal and error rules of an interactive shell (XCU 2.8.1, 2.11).

#![cfg(test)]

#[expect(dead_code, reason = "each test file uses a part of the helpers")]
mod common;

use common::{Pty, TempDir};

/// The text of `$HOME/env` (no file when empty); the steps, each the keys to type and a text
/// that the terminal then shows; the exit status after Ctrl-D at the next prompt.
type Row = (&'static str, &'static [(&'static str, &'static str)], i32);

const ROWS: &[Row] = &[
    // A non-root user gets the default prompt; a line runs and the next prompt follows.
    ("", &[("", "$ "), ("echo hi\r", "\r\nhi\r\n$ ")], 0),
    ("", &[("", "$ "), ("echo $-\r", "\r\nmi\r\n")], 0),
    // PS1 is expanded at each prompt; PS2 follows each line that does not end the command.
    ("", &[("", "$ "), ("x=1 PS1='<$x> ' PS2='$x> '\r", "<1> "), ("x=2\r", "<2> ")], 0),
    (
        "",
        &[("", "$ "), ("if true\r", "\r\n> "), ("then echo y\r", "\r\n> "), ("fi\r", "\r\ny\r\n")],
        0,
    ),
    ("", &[("", "$ "), ("echo a\\\r", "\r\n> "), ("b\r", "\r\nab\r\n")], 0),
    // The keys of the editor: Ctrl-A, Ctrl-E, Left, Right, Home, End, Backspace, Delete, Ctrl-D.
    ("", &[("", "$ "), ("cho\x01e\x05 x\r", "\r\nx\r\n")], 0),
    ("", &[("", "$ "), ("echo bc\x1b[D\x1b[Da\x1b[C\x1b[CX\r", "\r\nabcX\r\n")], 0),
    ("", &[("", "$ "), ("cho b\x1b[He\x1b[Fc\x1bOH:;\x1bOFd\r", "\r\nbcd\r\n")], 0),
    ("", &[("", "$ "), ("echo aXYb\x1b[D\x1b[D\x1b[D\x1b[3~\x04\r", "\r\nab\r\n")], 0),
    ("", &[("", "$ "), ("\x7fecho \u{e9}t\u{e9}\x7f\x7fa\r", "\r\n\u{e9}a\r\n")], 0),
    // Ctrl-C discards the line, also a line after PS2, and gives a new prompt.
    (
        "",
        &[
            ("", "$ "),
            ("echo no\x03", "^C\r\n$ "),
            ("if\r", "> "),
            ("\x03echo $?\r", "\r\n130\r\n"),
        ],
        0,
    ),
    // Errors that end a script give the next prompt (XCU 2.8.1); `exit` ends the shell.
    ("", &[("", "$ "), ("fi\r: ${x?}\r: $((1/0))\recho alive $?\r", "alive 2")], 0),
    ("", &[("", "$ "), ("exit 3\r", "\r\n")], 3),
    // Ctrl-D ends the shell with the status of the last command.
    ("", &[("", "$ "), ("false\r", "\r\n$ ")], 1),
    // SIGINT stops the command line; SIGQUIT and SIGTERM are ignored; children get the defaults.
    ("", &[("", "$ "), ("kill -INT $$; echo no\r", "\n$ "), ("echo $?\r", "\r\n130\r\n")], 0),
    ("", &[("", "$ "), ("kill -QUIT $$; kill -TERM $$; echo alive\r", "\r\nalive\r\n")], 0),
    (
        "",
        &[
            ("", "$ "),
            (
                "sh -c 'kill -TERM $$'; echo $?; (sh -c 'kill -TERM $PPID'; :); echo $?\r",
                "143\r\n143",
            ),
        ],
        0,
    ),
    // A command runs with the terminal in its old mode (canonical, echo).
    ("", &[("", "$ "), ("stty -a\r", " icanon")], 0),
    // Job control (XCU 2.11): Ctrl-Z stops the job in the foreground, `jobs` lists it, `bg` and
    // `fg` continue it, Ctrl-C ends it and stops the command line. A stop does not stop the line.
    (
        "",
        &[
            ("", "$ "),
            ("sh -c 'echo go; exec sleep 5'; echo next $?\r", "go\r\n"),
            (
                "\x1a",
                "\r\n[1] + Stopped                    sh -c 'echo go; exec sleep 5'\r\nnext 148\r\n$ ",
            ),
            ("jobs %?go\r", "[1] + Stopped                    sh -c 'echo go; exec sleep 5'\r\n$ "),
            ("bg %1\r", "[1] sh -c 'echo go; exec sleep 5'\r\n$ "),
            ("jobs\r", "[1] + Running                    sh -c 'echo go; exec sleep 5'\r\n$ "),
            ("fg\r", "\r\nsh -c 'echo go; exec sleep 5'\r\n"),
            ("\x03", "$ "),
            ("echo $?; jobs; fg\r", "130\r\npsh: line 1: fg: No current job\r\n"),
        ],
        2,
    ),
    // A job that ends is reported before the next prompt, and at once with `set -b`, also while a
    // line is typed; the line stays.
    (
        "",
        &[
            ("", "$ "),
            ("sleep 5 & kill -9 %1; wait\r", "[1] + Killed                     sleep 5\r\n$ "),
        ],
        0,
    ),
    (
        "",
        &[
            ("", "$ "),
            ("set -b; sleep 0.3 &\r", "$ "),
            ("echo ke", "[1] + Done                       sleep 0.3\r\n$ "),
            ("pt\r", "kept"),
        ],
        0,
    ),
    // A trap of a signal at the prompt runs at once and keeps the line; during a command in the
    // foreground it waits until the command ends (XCU 2.11).
    (
        "",
        &[
            ("", "$ "),
            ("trap 'echo got' USR1; (sleep 0.3; kill -USR1 $$) &\r", "$ "),
            ("echo ke", "got\r\n"),
            ("pt\r", "kept"),
        ],
        0,
    ),
    (
        "",
        &[
            ("", "$ "),
            ("trap 'echo t' USR1; (sleep 0.2; kill -USR1 $$) & sleep 0.5; echo s$?\r", "t\r\ns0"),
        ],
        0,
    ),
    // `exit` with a stopped job only warns; the next one ends the shell.
    (
        "",
        &[
            ("", "$ "),
            ("sh -c 'echo go; exec sleep 5'\r", "go\r\n"),
            ("\x1a", "Stopped"),
            ("exit\r", "You have stopped jobs.\r\n$ "),
        ],
        0,
    ),
    // The terminal gets the mode of the shell back when a job stops, and the terminal goes back
    // to the group that had it when job control ends.
    (
        "",
        &[
            ("", "$ "),
            ("sh -c 'stty -icanon; kill -TSTP $$'\r", "Stopped"),
            ("stty -a\r", " icanon"),
        ],
        0,
    ),
    ("", &[("", "$ "), ("set +m; \"$PSH\" -c 'set -m'; echo back\r", "back\r\n$ ")], 0),
    // The file that ENV names, after expansion, runs before the first prompt.
    ("x=from-env PS1='env> '", &[("", "env> "), ("echo $x\r", "from-env")], 0),
];

#[test]
fn rows() {
    for &(env, steps, want_status) in ROWS {
        let dir = TempDir::new();
        if !env.is_empty() {
            let _path = dir.file("env", env.as_bytes(), 0o644);
        }
        // nextest shows this when the row fails.
        eprintln!("row: {env:?} {steps:?}");
        // nextest shows this when the row fails.
        eprintln!("row: {env:?} {steps:?}");
        let mut pty = Pty::start(&dir);
        for &(keys, want) in steps {
            pty.send(keys);
            pty.expect(want);
        }
        assert_eq!(pty.finish(), want_status, "status of {steps:?}");
    }
}
