//! Tests of the interactive shell through a pseudo-terminal: the prompt, the line editor and the
//! signal and error rules of an interactive shell (XCU 2.8.1, 2.11).

#![cfg(test)]

#[expect(dead_code, reason = "each test file uses a part of the helpers")]
mod common;

use std::fmt::Debug;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

use common::{PSH, Pty, TempDir, check_rows, run_in, run_with, stderr, stdout};

/// The text of `$HOME/env` (no file when empty); the steps, each the keys to type and a text
/// that the terminal then shows; the exit status after Ctrl-D at the next prompt.
type Row = (&'static str, Steps, i32);

type Steps = &'static [(&'static str, &'static str)];

const ROWS: &[Row] = &[
    // A non-root user gets the default prompt; a line runs and the next prompt follows.
    ("", &[("", "$ "), ("echo hi\r", "\r\nhi\r\n$ ")], 0),
    ("", &[("", "$ "), ("echo $-\r", "\r\nmi\r\n")], 0),
    // `zle -U` types its text at the next prompt: a CR runs the line, and the rest waits for the
    // line after it; an arrow is the key.
    (
        "",
        &[
            ("", "$ "),
            ("zle -U \"$(printf 'echo q1\\recho q2')\"\r", "echo q2"),
            ("\r", "\r\nq2\r\n$ "),
            ("zle -U \"$(printf 'echo ac\\033[Db')\"\r", "echo abc"),
            ("\r", "\r\nabc\r\n"),
        ],
        0,
    ),
    // Also from a startup file, before the first prompt.
    ("zle -U 'echo early'", &[("", "echo early"), ("\r", "\r\nearly\r\n")], 0),
    // PS1 is expanded at each prompt; PS2 follows each line that does not end the command.
    ("", &[("", "$ "), ("x=1 PS1='<$x> ' PS2='$x> '\r", "<1> "), ("x=2\r", "<2> ")], 0),
    (
        "",
        &[("", "$ "), ("if true\r", "\r\n> "), ("then echo y\r", "\r\n> "), ("fi\r", "\r\ny\r\n")],
        0,
    ),
    ("", &[("", "$ "), ("echo a\\\r", "\r\n> "), ("b\r", "\r\nab\r\n")], 0),
    // Endless recursion ends the line, also out of the files of `.`, and the shell goes on.
    (
        "",
        &[
            ("", "$ "),
            ("f() { f; }; f; echo no\r", "psh: line 1: f: recursion too deep\r\n$ "),
            ("printf '. ./d\\n. ./d\\n' >d; . ./d; echo no\r", ".: recursion too deep\r\n$ "),
            ("echo ': $((1+1)); . ./e; . ./e' >e; . ./e; echo no\r", ": recursion too deep\r\n$ "),
            ("echo st=$?\r", "\r\nst=1\r\n$ "),
        ],
        0,
    ),
    // The keys of the editor: Ctrl-A, Ctrl-E, Left, Right, Home, End, Backspace, Delete, Ctrl-D.
    ("", &[("", "$ "), ("cho\x01e\x05 x\r", "\r\nx\r\n")], 0),
    ("", &[("", "$ "), ("echo bc\x1b[D\x1b[Da\x1b[C\x1b[CX\r", "\r\nabcX\r\n")], 0),
    ("", &[("", "$ "), ("cho b\x1b[He\x1b[Fc\x1bOH:;\x1bOFd\r", "\r\nbcd\r\n")], 0),
    ("", &[("", "$ "), ("echo aXYb\x1b[D\x1b[D\x1b[D\x1b[3~\x04\r", "\r\nab\r\n")], 0),
    ("", &[("", "$ "), ("\x7fecho \u{e9}t\u{e9}\x7f\x7fa\r", "\r\n\u{e9}a\r\n")], 0),
    // Move: Ctrl-B, Ctrl-F, Alt-B, Alt-F. Kill and yank: Ctrl-K, Ctrl-U, Ctrl-W, Alt-D, Alt-Backspace,
    // Ctrl-Y. Ctrl-H deletes, Ctrl-T swaps the last two characters.
    ("", &[("", "$ "), ("echo bc\x02\x02a\x06\x06X\r", "\r\nabcX\r\n")], 0),
    ("", &[("", "$ "), ("echo foo bar\x1bb\x1bbX\x1bfY\r", "\r\nXfooY bar\r\n")], 0),
    ("", &[("", "$ "), ("echo one two\x01\x1bf\x0b\x19\x19\r", "\r\none two one two\r\n")], 0),
    ("", &[("", "$ "), ("zzz\x15echo u\r", "\r\nu\r\n")], 0),
    ("", &[("", "$ "), ("echo aa bb\x17\r", "\r\naa\r\n")], 0),
    ("", &[("", "$ "), ("echo aa bb\x01\x1bf\x1bd\r", "\r\nbb\r\n")], 0),
    ("", &[("", "$ "), ("echo aa bb\x1b\x7f\r", "\r\naa\r\n")], 0),
    ("", &[("", "$ "), ("echo yx\x14\r", "\r\nxy\r\n")], 0),
    ("", &[("", "$ "), ("echo xy\x08z\r", "\r\nxz\r\n")], 0),
    // Backward keys at the start of the line change nothing: Backspace, Ctrl-H, Ctrl-W, Alt-Backspace, Ctrl-T.
    ("", &[("", "$ "), ("echo x\x01\x7f\x08\x17\x1b\x7f\x14\r", "\r\nx\r\n")], 0),
    // Ctrl-L clears the screen and draws the prompt and the line at the top.
    ("", &[("", "$ "), ("echo k\x0c", "\x1b[H\x1b[2J$ echo k"), ("\x15", "\x1b[K")], 0),
    // A command of many lines recalled from history shows as many lines; Up and Down move between
    // them, and go to history only at the first or last line.
    (
        "",
        &[
            ("", "$ "),
            ("echo first\r", "first\r\n$ "),
            ("if true\r", "\r\n> "),
            ("then echo y\r", "\r\n> "),
            ("fi\r", "y\r\n$ "),
            ("\x1b[A", "$ if true\r\nthen echo y\r\nfi"),
            ("\x1b[A\x1b[A\x05 ; echo hi\r", "\r\nhi\r\ny\r\n"),
        ],
        0,
    ),
    // A wide character takes two columns, so the cursor goes to column 9 (0-based) before the
    // second one.
    (
        "",
        &[
            ("", "$ "),
            ("echo \u{65e5}\u{672c}\x02", "\r\x1b[9C"),
            ("X\r", "\r\n\u{65e5}X\u{672c}\r\n"),
        ],
        0,
    ),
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
    // The file that ENV names, after expansion, runs before the first prompt.
    // AUTO_CD: a lone word that is a folder runs `cd` and the `not_found` hook does not run; a word
    // that is not a folder still gives the message.
    (
        "setopt AUTO_CD",
        &[("", "$ "), ("/\r", "\r\n$ "), ("pwd\r", "\r\n/\r\n"), ("/nosuch\r", "No such")],
        127,
    ),
    // AUTO_CD runs the redirections of the line: a failed one is reported and the folder stays.
    // A folder named `-P` is a folder, not an option of `cd`.
    (
        "setopt AUTO_CD",
        &[
            ("", "$ "),
            ("/ < /nonexistent\r", "No such file"),
            ("pwd\r", "/psh-test"),
            ("mkdir -- -P\r", "$ "),
            ("-P\r", "$ "),
            ("pwd\r", "/-P\r\n"),
        ],
        0,
    ),
    // `set -o posix` turns AUTO_CD off: the folder is a command that can not run.
    (
        "setopt AUTO_CD; set -o posix",
        &[("", "$ "), ("/\r", "Permission denied"), ("pwd\r", "\r\n/")],
        0,
    ),
    ("x=from-env PS1='env> '", &[("", "env> "), ("echo $x\r", "from-env")], 0),
    // Up and Down walk the history; Down past the newest line gives the line being typed back.
    (
        "",
        &[("", "$ "), ("echo one\r", "one\r\n$ "), ("\x1b[A", "$ echo one"), ("\r", "\r\none\r\n")],
        0,
    ),
    (
        "",
        &[
            ("", "$ "),
            ("echo a\recho b\r", "b\r\n$ "),
            ("\x1b[A\x1b[A", "$ echo a"),
            ("\x1b[B", "$ echo b"),
            ("\x1b[B\r", "\r\n$ "),
        ],
        0,
    ),
    // With text typed, Up and Down visit only the lines that hold it: newest first, no repeats, not
    // the text itself; Down past the newest gives the text back.
    (
        "",
        &[
            ("", "$ "),
            ("echo gi1\recho zz\recho gi2\recho gi1\r", "gi1\r\n$ "),
            ("gi\x1b[A", "$ echo gi1"),
            ("\x1b[A", "$ echo gi2"),
            ("\x1b[B", "$ echo gi1"),
            ("\x1b[B", "$ gi"),
            ("\x15", "$ "),
        ],
        0,
    ),
    // Ctrl-R finds the newest line with the text; Enter runs it; Ctrl-G leaves the search.
    (
        "",
        &[
            ("", "$ "),
            ("echo alpha\recho beta\r", "beta\r\n$ "),
            ("\x12al", "`al': echo alpha"),
            ("\r", "\r\nalpha\r\n$ "),
            ("\x12be\x07echo ok\r", "\r\nok\r\n"),
        ],
        0,
    ),
    // Each further Ctrl-R goes to an older match, and more text stays there; after the oldest one it
    // starts again at the newest.
    (
        "",
        &[
            ("", "$ "),
            ("echo a1\recho a2\recho a3\r", "a3\r\n$ "),
            ("\x12echo\x12", "`echo': echo a2"),
            ("\x12", "`echo': echo a1"),
            (" a", "`echo a': echo a1"),
            ("\x12\x12", "`echo a': echo a3"),
            ("\x12\r", "\r\na2\r\n$ "),
            ("echo keep\x12zz\r", "\r\nkeep\r\n"),
        ],
        0,
    ),
    // `fc -l` lists with numbers, not the line of a repeat or one that starts with a space.
    (
        "",
        &[
            ("", "$ "),
            ("echo a\recho a\r echo b\r", "b\r\n$ "),
            ("fc -l\r", "1\techo a\r\n$ "),
            ("fc -ln\r", "\techo a\r\n\tfc -l\r\n$ "),
        ],
        0,
    ),
    // `fc -s old=new` runs the line again with the change; `-e` edits it first.
    (
        "",
        &[
            ("", "$ "),
            ("echo one\r", "one\r\n$ "),
            ("fc -s one=two\r", "echo two\r\ntwo\r\n$ "),
            ("fc -e 'sed -i s/two/six/'\r", "echo six\r\nsix\r\n$ "),
            ("fc -s\r", "six\r\n$ "),
        ],
        0,
    ),
    // An editor that ends with a status other than 0 stops `fc`: the command does not run again.
    (
        "",
        &[
            ("", "$ "),
            ("echo replayed\r", "replayed\r\n$ "),
            ("fc -e false\r", "editor failed\r\n$ "),
            ("echo done\r", "\r\ndone\r\n$ "),
        ],
        0,
    ),
    // `!` in PS1 is the number of the line, `!!` a `!`.
    ("PS1='!:!!> '", &[("", "1:!> "), ("echo\r", "2:!> ")], 0),
];

/// The rows of signals and jobs, in their own test so that each stays inside the time limit.
const JOB_ROWS: &[Row] = &[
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
            // The same with no job control: the signal does not end the program.
            ("set +m; (sleep 0.2; kill -USR1 $$) & sleep 0.5; echo n$?\r", "t\r\nn0"),
        ],
        0,
    ),
    // A shell that waits only for the trace line stops with its program, continues it, and ends
    // by its signal.
    (
        "",
        &[
            ("", "$ "),
            ("exec \"$PSH\" --trace t\r", "$ "),
            ("(sh -c 'kill -STOP $$; echo go$?')\r", "Stopped"),
            ("jobs -p >p; kill -CONT $(cat p)\r", "go0"),
            ("x=0; (sh -c 'kill -INT $$'); x=1\r", "\n$ "),
            ("echo x$x\r", "x0"),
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
    // `wait` gives the status of a reported job once; a pid that was waited for is not known
    // after the report either (XCU `wait`).
    (
        "",
        &[
            ("(exit 7) & p=$!\rsleep .2\r", "Done(7)"),
            ("wait $p; echo a$?; wait $p; echo b$?\r", "a7\r\nb127\r\n"),
            ("(exit 8) & p=$!; wait $p; echo c$?\r", "c8\r\n"),
            ("", "Done(8)"),
            ("wait $p; echo d$?\r", "d127\r\n"),
        ],
        0,
    ),
    // `wait` with no operand: the pids are not known after it, reported before it or after it.
    (
        "",
        &[
            ("(exit 7) & p=$!\rsleep .2\r", "Done(7)"),
            ("wait; wait $p; echo a$?\r", "a127\r\n"),
            ("(exit 8) & p=$!; wait\r", "Done(8)"),
            ("wait $p; echo b$?\r", "b127\r\n"),
        ],
        0,
    ),
    // A shell with job control takes the terminal without a stop, and ignores SIGTSTP. The shell in
    // the shell is in a group that can stop.
    (
        "",
        &[
            ("PS1='in''> ' \"$PSH\"\r", "in> "),
            ("kill -s TSTP $$; echo al''ive\r", "alive\r\nin> "),
        ],
        0,
    ),
    // A name that is not found gets the closest command, once; the status stays 127.
    (
        "",
        &[
            ("", "$ "),
            ("claude() { :; }\r", "$ "),
            ("cluade --resume\r", "cluade: not found\r\npsh: did you mean 'claude'?\r\n$ "),
            ("echo $?\r", "\r\n127\r\n"),
            ("zzzzqqq\r", "zzzzqqq: not found\r\n$ "),
        ],
        127,
    ),
];

/// The rows of the vi keymap, in their own test so that each stays inside the time limit.
const VI_ROWS: &[Row] = &[
    // `set -o vi` (XCU sh, vi-mode): ESC and the next key typed at once are two keys. h, l, w, b, 0,
    // $, then i, a, A, I.
    ("", &[("", "$ "), ("set -o vi\recho abc\x1bhiX\r", "\r\naXbc\r\n")], 0),
    ("", &[("", "$ "), ("set -o vi\recho one two\x1bbbiX\r", "\r\nXone two\r\n")], 0),
    ("", &[("", "$ "), ("set -o vi\recho one\x1b0wiX\r", "\r\nXone\r\n")], 0),
    ("", &[("", "$ "), ("set -o vi\recho ab\x1b0$iX\r", "\r\naXb\r\n")], 0),
    ("", &[("", "$ "), ("set -o vi\recho ab\x1b0AX\r", "\r\nabX\r\n")], 0),
    ("", &[("", "$ "), ("set -o vi\ra b\x1bIecho \r", "\r\na b\r\n")], 0),
    ("", &[("", "$ "), ("set -o vi\recho b\x1b0waX\r", "\r\nbX\r\n")], 0),
    // x, a count, dw, cw, u and p.
    ("", &[("", "$ "), ("set -o vi\recho abc\x1bxx\r", "\r\na\r\n")], 0),
    ("", &[("", "$ "), ("set -o vi\recho abcd\x1b0w3x\r", "\r\nd\r\n")], 0),
    ("", &[("", "$ "), ("set -o vi\recho one two\x1bbbdw\r", "\r\ntwo\r\n")], 0),
    ("", &[("", "$ "), ("set -o vi\recho one two\x1bbbcwx\x1b\r", "\r\nx two\r\n")], 0),
    ("", &[("", "$ "), ("set -o vi\recho one two\x1bbbdwu\r", "\r\none two\r\n")], 0),
    ("", &[("", "$ "), ("set -o vi\recho yx\x1b0wxp\r", "\r\nxy\r\n")], 0),
    // A count that does not fit in a number does not stop the shell.
    ("", &[("", "$ "), ("set -o vi\recho a\x1b99999999999999999999wiX\r", "\r\nXa\r\n")], 0),
    // k and j walk the history, `/` searches it back; Enter in command mode runs the line.
    (
        "",
        &[
            ("", "$ "),
            ("set -o vi\recho a\recho b\r", "b\r\n$ "),
            ("\x1bkk", "$ echo a"),
            ("j", "$ echo b"),
            ("\r", "\r\nb\r\n"),
        ],
        0,
    ),
    (
        "",
        &[
            ("", "$ "),
            ("set -o vi\recho alpha\recho beta\r", "beta\r\n$ "),
            ("\x1b/al\r", "$ echo alpha"),
            ("\r", "\r\nalpha\r\n"),
        ],
        0,
    ),
    // r, with a count (the cursor ends on the last character changed) and past the end; a digit and
    // a command letter after it are text, and Backspace ends it.
    ("", &[("", "$ "), ("set -o vi\recho abc\x1bhrX\r", "\r\naXc\r\n")], 0),
    ("", &[("", "$ "), ("set -o vi\recho abcd\x1b0w2r5iY\r", "\r\n5Y5cd\r\n")], 0),
    ("", &[("", "$ "), ("set -o vi\recho abc\x1bh9ru\r", "\r\nauu\r\n")], 0),
    ("", &[("", "$ "), ("set -o vi\recho abc\x1br\x7fhiX\r", "\r\naXbc\r\n")], 0),
    // Backspace moves left as h, alone and after an operator.
    ("", &[("", "$ "), ("set -o vi\recho abc\x1b\x7f\x08iX\r", "\r\nXabc\r\n")], 0),
    ("", &[("", "$ "), ("set -o vi\recho abc\x1bd\x7f\r", "\r\nac\r\n")], 0),
    // ~ toggles the case and moves right, with a count and past the end.
    ("", &[("", "$ "), ("set -o vi\recho aBc\x1b0w~~iX\r", "\r\nAbXc\r\n")], 0),
    ("", &[("", "$ "), ("set -o vi\recho aB-\u{e9}\x1b0w9~iX\r", "\r\nAb-X\u{c9}\r\n")], 0),
    // `.` repeats the last change with its count, or a new one that it keeps; with the text that it
    // put in; on a later line too. u takes it back as one change. With nothing to repeat it does nothing.
    ("", &[("", "$ "), ("set -o vi\recho abcdefghi\x1b0w2x.3.iX\r", "\r\nXhi\r\n")], 0),
    ("", &[("", "$ "), ("set -o vi\recho abcdefgh\x1b0wx3..\r", "\r\nh\r\n")], 0),
    ("", &[("", "$ "), ("set -o vi\recho abc\x1b0wrXl.l\x7f\x7f\r", "\r\nXXc\r\n")], 0),
    ("", &[("", "$ "), ("set -o vi\recho a b c\x1b0wcwXY\x1bw.\r", "\r\nXY XY c\r\n")], 0),
    ("", &[("", "$ "), ("set -o vi\recho a b c\x1b0wcwXY\x1bw.u\r", "\r\nXY b c\r\n")], 0),
    ("", &[("", "$ "), ("set -o vi\raa bb echo k\x1b0wd0w.\r", "\r\nk\r\n")], 0),
    ("", &[("", "$ "), ("set -o vi\recho a\x1b.3.iX\r", "\r\nXa\r\n")], 0),
    (
        "",
        &[
            ("", "$ "),
            ("set -o vi\recho a\x1bcwXY\r", "\r\nXY\r\n$ "),
            ("echo b\x1b.\r", "\r\nXY\r\n"),
        ],
        0,
    ),
    // cw with a count stops at the end of the last word; `.` takes the count too.
    ("", &[("", "$ "), ("set -o vi\recho a b c\x1b0w2cwX\r", "\r\nX c\r\n")], 0),
    ("", &[("", "$ "), ("set -o vi\recho a b c d e\x1b0wc2wX\x1bw.\r", "\r\nX X e\r\n")], 0),
    ("", &[("", "$ "), ("set -o vi\recho a b\x1b0w9cwX\r", "\r\nX\r\n")], 0),
    // n and N repeat the search back and forward, on a later line too; an empty `/` takes the old text,
    // and a search with no match or no text changes nothing.
    (
        "",
        &[
            ("", "$ "),
            ("set -o vi\recho alpha\recho beta\recho alto\r", "alto\r\n$ "),
            ("\x1bnN/al\r", "$ echo alto"),
            ("n", "$ echo alpha"),
            ("nN", "$ echo alto"),
            ("N\r", "\r\nalto\r\n"),
            ("\x1bnn", "$ echo alpha"),
            ("N/\r\r", "\r\nalpha\r\n"),
        ],
        0,
    ),
    // v runs the line after VISUAL, else EDITOR, changed it; the history gets only the result, and $?
    // is the status before. A number edits that command, if there is one. When the editor fails,
    // nothing runs.
    (
        "",
        &[
            ("", "$ "),
            ("set -o vi; unset VISUAL; EDITOR='sed -i s/one/two/'; false\r", "$ "),
            ("echo one $?\x1bv", "\r\necho two $?\r\ntwo 1\r\n$ "),
            ("fc -ln\r", "false\r\n\techo two $?\r\n$ "),
            ("VISUAL='sed -i s/two/six/'\r", "$ "),
            ("echo no\x1b2v", "\r\necho six $?\r\nsix 0\r\n$ "),
            ("echo stay\x1b99v\r", "\r\nstay\r\n$ "),
            ("VISUAL=false\r", "$ "),
            ("echo lost\x1bv", "editor failed\r\n$ "),
            ("echo $?\r", "\r\n1\r\n$ "),
        ],
        0,
    ),
    // The lines before it stay when the editor takes a line after PS2.
    (
        "",
        &[
            ("", "$ "),
            ("set -o vi; unset VISUAL; EDITOR='sed -i s/one/two/'\r", "$ "),
            ("echo a \\\r", "> "),
            ("one\x1bv", "a two\r\n$ "),
            ("fc -ln\r", "\techo a \\\r\ntwo\r\n$ "),
        ],
        0,
    ),
    // The text of VISUAL is a command: its quotes count, as in `fc -e`.
    (
        "",
        &[
            ("", "$ "),
            ("set -o vi; VISUAL=\"sed -i 's/one/two/'\"\r", "$ "),
            ("echo one\x1bv", "\r\necho two\r\ntwo\r\n$ "),
        ],
        0,
    ),
    // `.` repeats u too.
    ("", &[("", "$ "), ("set -o vi\recho abc\x1bxu..\r", "\r\nabc\r\n")], 0),
    // `set -o emacs` gives the emacs keys back: ESC b is Alt-B.
    ("", &[("", "$ "), ("set -o vi\rset -o emacs\recho a\x1bbX\r", "\r\nXa\r\n")], 0),
];

#[test]
fn rows() {
    run_rows(ROWS);
}

#[test]
fn job_rows() {
    at_once(JOB_ROWS, run_rows);
}

#[test]
fn vi_rows() {
    run_rows(VI_ROWS);
}

/// Runs each row on a thread of its own, for the tables whose rows wait for timers: one after the
/// other, they come near the time limit of a test. A panic names the row as its thread.
fn at_once<T: Debug + Sync>(rows: &[T], run: fn(&[T])) {
    std::thread::scope(|scope| {
        for row in rows.chunks(1) {
            let thread = std::thread::Builder::new().name(format!("{row:?}"));
            let _running = thread.spawn_scoped(scope, move || run(row)).expect("start a thread");
        }
    });
}

fn run_rows(rows: &[Row]) {
    for &(env, steps, want_status) in rows {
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

thread_local! {
    /// Only the rows of `timings` want the warning for a slow hook in their output. In the others a
    /// hook that load makes slow would put a line in the middle of the text that a row waits for.
    static WARN_SLOW: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Writes `text` as the `config.lua` of the configuration folder `config` of `dir`, on its first
/// line with the warning for slow hooks off (the lines of the text keep their numbers).
fn config_lua(dir: &TempDir, config: &str, text: &str) {
    fs::create_dir_all(dir.0.join(config).join("pumice")).expect("folder");
    let quiet = if WARN_SLOW.get() { "" } else { "psh.opt.timings_warn = false; " };
    let text = format!("{quiet}{text}");
    let _path = dir.file(&format!("{config}/pumice/config.lua"), text.as_bytes(), 0o644);
}

/// The rows of `config.lua` and the `lua` built-in: the text of `config.lua`, then as in `Row`.
const LUA_ROWS: &[Row] = &[
    // The variables, the environment and the aliases of the shell.
    (
        "psh.var.X = 'a'; psh.env.Y = 12; psh.alias('hi', 'echo alias')",
        &[("", "$ "), ("echo $X$Y; env | grep ^[XY]=; hi\r", "\r\na12\r\nY=12\r\nalias\r\n")],
        0,
    ),
    // `psh.quote` makes one word of shell text; a value that is not a string is an error.
    (
        "io.open('q', 'w'):write(psh.quote(\"it's\")):close()",
        &[("", "$ "), ("cat q\r", "'it'\\''s'")],
        0,
    ),
    ("psh.quote(1)", &[("", "config.lua:1: psh.quote: a string expected\r\n$ ")], 0),
    (
        "psh.run('A=1 B=2; export B')\n\
         psh.var.R = psh.var.A .. psh.env.B .. tostring(psh.env.A) .. tostring(psh.var.nope)\n\
         psh.env.A = nil; psh.var.B = nil; psh.var.API = psh.api",
        &[("", "$ "), ("echo $R.$A.$B.$API\r", "\r\n12nilnil.1..0.1.0\r\n")],
        0,
    ),
    // `not_found` runs after the message, with the name and the arguments.
    (
        "psh.hook('not_found', function(name, args)\n\
         io.stderr:write('NF[', name, ']', table.concat(args, ','), '\\n') end)",
        &[("", "$ "), ("nosuch a 'b c'\r", "not found\r\nNF[nosuch]a,b c\r\n$ ")],
        127,
    ),
    // An error names the file and the line; what was set before it stays.
    (
        "psh.var.A = 1\n\nerror('boom')\npsh.var.A = 2",
        &[("", "psh: "), ("", "config.lua:3: boom\r\n$ "), ("echo a$A\r", "\r\na1\r\n")],
        0,
    ),
    (
        "psh.var.A = 1\nx = = 1",
        &[("", "config.lua:2: unexpected symbol"), ("echo a$A\r", "a\r\n")],
        0,
    ),
    ("psh.run('readonly R=1')\npsh.var.R = 2", &[("", "config.lua:2: R: is read only\r\n$ ")], 0),
    ("psh.var['a b'] = 1", &[("", "config.lua:1: a b: not a valid name\r\n$ ")], 0),
    ("psh.var.A = {}", &[("", "config.lua:1: error converting Lua table"), ("", "$ ")], 0),
    ("psh.var.A = 'a\\0b'", &[("", "config.lua:1: a NUL byte in the text\r\n$ ")], 0),
    ("\npsh.opt.nope = 1", &[("", "config.lua:2: nope: no such option\r\n$ ")], 0),
    ("psh.opt.ignore_dups = 'no'", &[("", "config.lua:1: ignore_dups: true or false expected")], 0),
    // `psh.run` runs in the shell and gives the status and both outputs; more than a pipe holds too.
    (
        "local s, o, e = psh.run('echo hi; echo err >&2; x=1; (exit 3)'); psh.var.R = s .. o .. e\n\
         psh.var.N = #select(2, psh.run('head -c 1048576 /dev/zero'))",
        &[("", "$ "), ("echo \"$R.$x.$N\"\r", "\r\n3hi\r\nerr\r\n.1.1048576\r\n")],
        0,
    ),
    // A syntax error, a `return` and a `break` end the text only. The copies of the descriptors are
    // not the script's, and a closed descriptor stays closed.
    (
        "psh.var.R = psh.run('fi') .. psh.run('return 4; echo no') .. psh.run('break')",
        &[("", "$ "), ("echo $R\r", "\r\n240\r\n")],
        0,
    ),
    (
        "psh.var.R = psh.run('for n in 100 101 102 103; do echo x >&$n && exit 9; done 2>/dev/null')",
        &[
            ("", "$ "),
            ("lua 'print(psh.run(\"echo x >&1; echo y >&2\"))' >&-\recho $R\r", "\r\n2\r\n"),
        ],
        0,
    ),
    // The `lua` built-in: the same state, its errors, an interactive subshell, a redirection.
    (
        "local run = psh.run; function later() return (select(2, run('echo later'))) end",
        &[
            ("", "$ "),
            ("lua 'io.write(later(), psh.var.PS2, 7)'\r", "later\r\n> 7$ "),
            ("lua 'error(\"x\")'; echo s$?\r", "\r\npsh: lua:1: x\r\ns1\r\n$ "),
            ("lua; echo s$?\r", "lua: usage: lua chunk\r\ns2\r\n$ "),
            ("lua 'io.write(1)' >f; echo 2 $(cat f) $(lua 'print(3)')\r", "\r\n2 1 3\r\n$ "),
        ],
        0,
    ),
    // A chunk in a chunk; the outer one goes on with the shell.
    (
        "",
        &[("", "$ "), ("lua 'psh.run(\"lua psh.var.Z=5\") print(psh.var.Z + 1)'\r", "\r\n6\r\n$ ")],
        0,
    ),
    // `os.exit` ends the shell on the normal path, from the prompt, from `config.lua`, under `pcall`
    // and in shell code that Lua runs.
    ("", &[("", "$ "), ("trap 'echo b''ye' EXIT; lua 'os.exit(3)'\r", "\r\nbye\r\n")], 3),
    ("psh.run(\"trap 'echo bye' EXIT\"); os.exit(5)", &[("", "bye\r\n")], 5),
    ("pcall(os.exit, false)", &[], 1),
    (
        "coroutine.wrap(pcall)(os.exit, 6); pcall(psh.run, 'exit 7')\n\
         while true do pcall(function() while true do end end) end",
        &[],
        6,
    ),
    (
        "",
        &[
            ("", "$ "),
            ("trap 'echo b''ye' EXIT; lua 'pcall(os.exit, 3); while true do end'\r", "\r\nbye\r\n"),
        ],
        3,
    ),
    ("psh.run('exit 4')", &[], 4),
    // Ctrl-C stops a chunk that loops, in a coroutine too, and one that waits for a command.
    (
        "function wait() psh.run([[sh -c 'echo go >/dev/tty; exec sleep 5']]); print('no') end",
        &[
            ("", "$ "),
            ("lua 'print(1 + 1) while true do end'\r", "\r\n2\r\n"),
            ("\x03", "psh: lua:1: interrupted\r\n$ "),
            (
                "lua 'coroutine.wrap(function() print(2 + 2) while true do end end)()'\r",
                "\r\n4\r\n",
            ),
            ("\x03", "interrupted\r\n$ "),
            (
                "lua 'print(3 + 3) while true do pcall(function() while true do end end) end'\r",
                "6\r\n",
            ),
            ("\x03", "interrupted\r\n$ "),
            ("lua 'wait()'\r", "go\r\n"),
            ("\x03", "interrupted\r\n$ "),
        ],
        130,
    ),
    // Ctrl-C counts also when another signal is pending. A long chunk with no Ctrl-C runs to its end.
    (
        "for _ = 1, 100000 do end; psh.var.R = 'end'",
        &[
            ("", "$ "),
            ("echo $R; trap 'echo h''up' HUP\r", "\r\nend\r\n$ "),
            ("lua 'os.execute(\"kill -HUP $PPID\") print(1 + 1) while true do end'\r", "\r\n2\r\n"),
            ("\x03", "psh: lua:1: interrupted\r\n"),
            ("", "hup\r\n"),
            ("", "$ "),
        ],
        130,
    ),
    // An error with no place in Lua names the file or the built-in.
    (
        "return psh.run({})",
        &[("", "/pumice/config.lua: error converting Lua table"), ("", "$ ")],
        0,
    ),
    (
        "",
        &[
            ("", "$ "),
            ("lua 'return psh.run({})'\r", "\r\npsh: lua: error converting Lua table"),
            ("lua 'error(\"a: b\", 0)'\r", "\r\npsh: lua: a: b\r\n"),
        ],
        1,
    ),
];

/// The rows of `psh.bind` and `psh.hook`, as in `LUA_ROWS`.
const BIND_HOOK_ROWS: &[Row] = &[
    // `psh.bind`: an action name, a function that changes the line, one that runs a program (the
    // prompt comes back), a function key; a bad key, action or event is an error with its place.
    (
        "psh.bind('ctrl-o', 'UnixLineDiscard')\n\
         psh.bind('alt-u', function(l, c) return (l:gsub('ab', 'AB')), c end)\n\
         psh.bind('ctrl-g', function() os.execute('printf X') end)\n\
         psh.bind('f5', function(l) return l .. ' ok' end)",
        &[
            ("", "$ "),
            ("echo no\x0fecho yes\r", "\r\nyes\r\n"),
            ("echo ab\x1bu\r", "\r\nAB\r\n"),
            ("echo\x1b[15~\r", "\r\nok\r\n"),
            ("\x07", "X"),
            ("echo g\r", "\r\ng\r\n"),
        ],
        0,
    ),
    ("psh.bind('ctrl-zz', 'KillLine')", &[("", "config.lua:1: ctrl-zz: no such key\r\n$ ")], 0),
    ("\npsh.bind('ctrl-g', 'Nope')", &[("", "config.lua:2: Nope: no such action\r\n$ ")], 0),
    ("psh.hook('nope', print)", &[("", "config.lua:1: nope: no such event\r\n$ ")], 0),
    ("psh.editor { mode = 'vi' }", &[("", "$ "), ("echo ab\x1bx\r", "\r\na\r\n")], 0),
    ("psh.editor { mode = 'x' }", &[("", "config.lua:1: mode: vi or emacs expected\r\n$ ")], 0),
    // Each hook event once, in order, with its arguments.
    (
        "L = ''\n\
         local function log(...) L = L .. table.concat({...}, ',') .. ';' end\n\
         psh.hook('startup', function() log('s') end)\n\
         psh.hook('prompt', function(st) log('p', st) end)\n\
         psh.hook('pre_exec', function(c) log('e', c) end)\n\
         psh.hook('post_exec', function(c, st, d) log('x', c, st, type(d)) end)\n\
         psh.hook('cd', function(a, b) log('c', b) end)\n\
         psh.hook('history_add', function(l) log('h', l) end)\n\
         psh.hook('exit', function(st) io.stderr:write('bye', st, '\\n') end)\n\
         psh.hook('exit', function() psh.run('echo second') end)\n\
         psh.bind('ctrl-g', function() io.stderr:write(L, '\\n') end)",
        &[
            ("", "$ "),
            ("cd /\r", "\r\n$ "),
            ("\x07", "s;p,0;e,cd /;c,/;x,cd /,0,number;h,cd /;p,0;\r\n"),
            ("trap 'echo T' EXIT; exit 3\r", "\r\nbye3\r\nT\r\n"),
        ],
        3,
    ),
    // A `cd` hook that reads the stack sees the finished change of `pushd` and `popd`.
    (
        "psh.hook('cd', function() io.write(select(2, psh.run('dirs -p | wc -l'))) end)",
        &[
            ("", "$ "),
            ("setopt pushd_silent\r", "\r\n$ "),
            ("cd /\r", "\r\n1\r\n$ "),
            ("pushd /tmp\r", "\r\n2\r\n$ "),
            ("popd\r", "\r\n1\r\n$ "),
        ],
        0,
    ),
    // The exit hook runs once, in the shell that owns it, not in a command substitution.
    (
        "psh.hook('exit', function() io.write('H') end)",
        &[("", "$ "), ("echo \"$(printf x)\"\r", "\r\nx\r\n$ ")],
        0,
    ),
    // A command that a hook runs does not change `$?` of the command of the user.
    (
        "for _, e in ipairs { 'prompt', 'pre_exec', 'post_exec' } do\n\
         psh.hook(e, function() psh.run('true') end) end",
        &[("", "$ "), ("false\r", "$ "), ("echo s$?\r", "\r\ns1\r\n")],
        0,
    ),
    // Ctrl-C stops a hook that loops, and the hook runs again later.
    (
        "psh.hook('pre_exec', function(c) if c == 'loop' then io.write('L') while true do end end io.write('H') end)",
        &[("", "$ "), ("loop\r", "L"), ("\x03", "interrupted"), ("", "$ "), ("echo 1\r", "H")],
        0,
    ),
    // `os.exit` in a `cd` hook and in an `exit` hook ends the shell with its status.
    ("psh.hook('cd', function() os.exit(5) end)", &[("", "$ "), ("cd /\r", "C\r\n")], 5),
    ("psh.hook('exit', function() os.exit(7) end)", &[("", "$ "), ("exit 3\r", "C\r\n")], 7),
    // A bound function sees the history, and what it adds stays.
    (
        "psh.bind('ctrl-g', function()\n\
         psh.history.add('zz')\n\
         return table.concat(psh.history.search('echo', 5), '|')\n\
         end)",
        &[("", "$ "), ("echo a\recho b\r", "$ "), ("\x07\r", "\r\na\r\n"), ("fc -l\r", "\tzz\r\n")],
        0,
    ),
    // What a completion function adds is not in the list of this session: `fc` gives 3 words.
    (
        "psh.complete('echo', { args = function() psh.history.add('echo zz') return { 'one' } end })",
        &[("", "$ "), ("echo o\t\r", "\r\none\r\n$ "), ("set -- $(fc -l); echo $#\r", "\r\n3\r\n")],
        0,
    ),
    // The actions of vi mode need its state, so a key can not be bound to them.
    ("psh.bind('ctrl-g', 'ViDelete')", &[("", "config.lua:1: ViDelete: no such action\r\n$ ")], 0),
    // A key of the SS3 form, F1 to F4 and Delete are named; a non-ASCII Alt key is an error.
    (
        "for k, c in pairs { left = 'x', f1 = 'y', delete = 'd' } do\n\
         psh.bind(k, function(l) return l .. c end) end",
        &[
            ("", "$ "),
            ("echo a\x1bOD\r", "\r\nax\r\n"),
            ("echo a\x1bOP\r", "\r\nay\r\n"),
            ("echo a\x1b[3~\r", "\r\nad\r\n"),
        ],
        0,
    ),
    ("psh.bind('alt-é', 'KillLine')", &[("", "config.lua:1: alt-é: no such key\r\n$ ")], 0),
    // A hook that gives `false` keeps the line out of the history.
    (
        "psh.hook('history_add', function(l) return not l:find('secret') end)",
        &[("", "$ "), ("echo secret\r", "$ "), ("echo ok\r", "$ "), ("fc -l\r", "1\techo ok\r\n")],
        0,
    ),
    // A command that a hook runs does not save the line of the user before `history_add` ran.
    (
        "psh.hook('pre_exec', function() psh.run('true') end)\n\
         psh.hook('history_add', function(l) return not l:find('secret') end)",
        &[("", "$ "), ("echo secret\r", "$ "), ("echo ok\r", "$ "), ("fc -l\r", "1\techo ok\r\n")],
        0,
    ),
    // A hook that fails 3 times in a row is turned off, with one message.
    (
        "psh.hook('pre_exec', function() error('bad') end)",
        &[
            ("", "$ "),
            ("echo 1\r", "config.lua:1: bad"),
            ("echo 2\r", "config.lua:1: bad"),
            ("echo 3\r", "pre_exec hook failed 3 times: turned off\r\n"),
            ("echo 4\r", "\x1b[8C\r\n4\r\n$ "),
        ],
        0,
    ),
];

/// The rows of `psh.history`, the history options, `psh.command` and `psh.abbr`, as in `LUA_ROWS`.
const HISTORY_COMMAND_ROWS: &[Row] = &[
    // `psh.history`.
    (
        "",
        &[
            ("", "$ "),
            ("echo aa\recho ab\recho c\r", "$ "),
            (
                "lua 'psh.history.add(\"zz\") psh.var.R = table.concat(psh.history.search(\"ec\", 2), \"|\")'\r",
                "$ ",
            ),
            ("echo $R\r", "\r\necho c|echo ab\r\n"),
            ("fc -l\r", "\tzz\r\n"),
        ],
        0,
    ),
    // The history options.
    (
        "psh.opt.ignore_dups = false; psh.opt.ignore_space = false; psh.opt.history_size = 7\n\
         psh.var.R = psh.opt.history_size .. tostring(psh.opt.ignore_dups)",
        &[
            ("", "$ "),
            ("echo $HISTSIZE$R\r echo a\r echo a\r", "\r\n77false\r\n"),
            ("fc -l\r", "2\t echo a\r\n3\t echo a\r\n"),
        ],
        0,
    ),
    // `hist_reduce_blanks`: off by default; on, blanks outside quotes collapse, and `setopt` is the same switch.
    (
        "psh.opt.hist_reduce_blanks = true\npsh.var.R = tostring(psh.opt.hist_reduce_blanks)",
        &[
            ("", "$ "),
            ("echo  a   \"b   c\"  \\  d  $R\r", "\r\na b   c   d true\r\n"),
            ("fc -l\r", "1\techo a \"b   c\" \\  d $R\r\n"),
            ("setopt | grep -c histreduce; unsetopt histreduceblanks; echo  x    y\r", "\r\n1\r\n"),
            ("echo  x    y\r", "\r\nx y\r\n"),
            ("fc -l 4\r", "4\techo  x    y\r\n"),
        ],
        0,
    ),
    // A Lua command named like a zsh built-in (`print`, `setopt`) keeps its place.
    (
        "psh.command('print', function(a) io.write('lua ', table.concat(a, ','), '\\n') end)",
        &[("", "$ "), ("print a b\r", "\r\nlua a,b\r\n")],
        0,
    ),
    // `psh.command`: operands, stdin, the status, a pipeline, a redirection, an error, and a function
    // of the same name wins.
    (
        "psh.command('hi', function(a) io.write('hi ', table.concat(a, ','), ' ', io.read('l'), '\\n') return 3 end)\n\
         psh.command('up', function() io.write(io.read('a'):upper()) end)\n\
         psh.command('bad', function() error('oops') end)\n\
         psh.command('f', function() print('lua') end)\n\
         psh.command('pwd', function() print('lua') end)",
        &[
            ("", "$ "),
            ("echo in | hi a b; echo s$?\r", "\r\nhi a,b in\r\ns3\r\n"),
            ("echo abc | up | cat; up </dev/null >o; echo s$?\r", "\r\nABC\r\ns0\r\n"),
            ("echo in | command hi a; echo s$?\r", "\r\nhi a in\r\ns3\r\n"),
            ("bad; echo s$?\r", "config.lua:3: oops\r\ns1\r\n"),
            ("f() { echo func; }; f\r", "\r\nfunc\r\n"),
            ("echo p$(pwd)\r", "\r\np/"),
        ],
        0,
    ),
    // `psh.abbr`: at Space and at Enter, in command position only unless `anywhere`; history keeps
    // the expanded line.
    (
        "psh.abbr('gs', 'echo status')\npsh.abbr('X', 'any', { anywhere = true })",
        &[
            ("", "$ "),
            ("gs x\r", "\r\nstatus x\r\n"),
            ("gs\r", "\r\nstatus\r\n"),
            ("echo gs\r", "\r\ngs\r\n"),
            ("echo X\r", "\r\nany\r\n"),
            ("fc -ln -1\r", "echo any"),
            ("echo 'hello X world'\r", "\r\nhello X world\r\n"),
            ("echo 'a\rgs\r'\r", "\r\na\r\ngs\r\n"),
            (">o gs x\r", "$ "),
            ("cat o\r", "\r\nstatus x\r\n"),
        ],
        0,
    ),
];

/// The rows of `psh.prompt` and the errors of `psh.theme`, as in `LUA_ROWS`.
const PROMPT_ROWS: &[Row] = &[
    // The prompt: a string, a function (it sees `$?` also after another one ran code), a list.
    ("psh.prompt { left = 'L> ' }", &[("", "L> "), ("echo hi\r", "\r\nhi\r\nL> ")], 0),
    (
        "local function status() return (select(2, psh.run('printf %s $?'))) end\n\
         psh.prompt { left = { function() psh.run('true') end, status, { '> ' } } }",
        &[("", "0> "), ("(exit 3)\r", "\r\n3> "), ("echo s$?\r", "\r\ns3\r\n0> ")],
        0,
    ),
    // The right prompt ends at the edge of the 80 columns, with a blank before it or not at all.
    (
        "psh.prompt { left = 'L> ', right = { ('R'):rep(70), '\\27[0m' } }",
        &[("", "L>        RRR"), ("abcdefg", "L> abcdefg\r\x1b[10C"), ("\x15", "L>        RRR")],
        0,
    ),
    ("psh.prompt { left = 'L> ', right = ('R'):rep(77) }", &[("", "L> \r\x1b[3C")], 0),
    // After Enter the transient prompt takes the place of the left and the right one.
    (
        "psh.prompt { left = 'dir\\nL> ', right = 'R', transient = 'T> ' }",
        &[("", "L> "), ("echo hi\r", "\x1b[KT> echo hi\x1b[J"), ("", "\r\nhi\r\ndir")],
        0,
    ),
    // An async segment: the placeholder, then the text when the command ends, with no key typed,
    // and the line typed stays. The next prompt starts with the last text.
    (
        "psh.prompt { left = { {\n\
         async = { 'sh', '-c', 'sleep 0.2; echo X; read x || echo $x-; echo no >&2; exit 4' },\n\
         placeholder = 'P',\n\
         render = function(out, status) return out:gsub('\\n', '') .. status end,\n\
         }, '> ' } }",
        &[("", "P> "), ("echo a", "X-4> echo a"), ("\r", "\r\na\r\nX-4> ")],
        0,
    ),
    // A segment that fails prints its error once, and the prompt is `PS1`: at the prompt, when the
    // command of an async segment ends (the line comes back), and after Ctrl-C.
    (
        "psh.prompt { left = function()\nerror('boom') end }",
        &[("", "config.lua:2: boom\r\n$ "), ("echo hi\r", "\r\nhi\r\n$ ")],
        0,
    ),
    (
        "psh.prompt { left = { { async = { 'sleep', '0.2' }, \n\
         render = function() error('boom') end }, '> ' } }",
        &[("", "> "), ("echo a", "config.lua:2: boom\r\n$ echo a"), ("\r", "\r\na\r\n$ ")],
        0,
    ),
    // Output with no end is a failure too.
    (
        "psh.prompt { left = { { async = { 'yes' }, render = tostring }, '> ' } }",
        &[("", "psh: prompt: yes: more than 64 KiB of output\r\n$ "), ("echo a\r", "\r\na\r\n$ ")],
        0,
    ),
    (
        "psh.prompt { left = function() print(1 + 1) while true do end end }",
        &[("", "2\r\n"), ("\x03", "config.lua:1: interrupted\r\n"), ("", "$ ")],
        130,
    ),
    // `os.exit` in a segment ends the shell.
    ("psh.prompt { left = function() os.exit(3) end }", &[], 3),
    (
        "psh.prompt { left = { { async = { 'true' }, render = function() os.exit(4) end } } }",
        &[],
        4,
    ),
    // The prompt that was set last is in effect; an assignment for one command does not set it.
    (
        "psh.prompt { left = 'L> ' }; local rc = io.open(psh.var.HOME .. '/.pshrc', 'w')\n\
         rc:write(\"PS1='$ '\"); rc:close()",
        &[("", "$ "), ("lua 'psh.prompt { left = \"L> \" }'\r", "L> "), ("PS1=x true\r", "\nL> ")],
        0,
    ),
    // A wrong prompt or theme is an error at its line.
    (
        "\npsh.prompt { lft = '' }",
        &[("", "config.lua:2: lft: no such part of the prompt\r\n$ ")],
        0,
    ),
    ("\npsh.prompt { left = { 1 } }", &[("", "config.lua:2: a segment can not be a number")], 0),
    ("psh.prompt { left = { async = {} } }", &[("", "config.lua:1: async: a list of strings")], 0),
    (
        "psh.prompt { left = { async = { 'a' } } }",
        &[("", "config.lua:1: render: a function expected")],
        0,
    ),
    ("\npsh.theme { nope = '' }", &[("", "config.lua:2: nope: no such color\r\n$ ")], 0),
    ("psh.theme { error = 'red' }", &[("", "config.lua:1: error: not a color sequence")], 0),
    ("psh.theme { chosen = 'x' }", &[("", "config.lua:1: chosen: not a color sequence")], 0),
    // `PS1` and `PS2` take the zsh escapes; a colour has no width (the input starts at column 2).
    ("", &[("mkdir x; cd x; PS1='%~ %# '\r", "\r\n~/x % ")], 0),
    ("", &[("PS1='%F{red}>%f '\r", "\r\n\x1b[31m>\x1b[39m \r\x1b[2C")], 0),
    (
        "",
        &[("PS1='% ' PS2='%%%B '\r", "\r\n% "), ("(\r", "\r\n%\x1b[1m "), ("echo a)\r", "a\r\n% ")],
        0,
    ),
    ("", &[("exec \"$PSH\" --posix\r", "$ "), ("PS1='%~ %% '\r", "\r\n%~ %% ")], 0),
];

/// The rows of the processes of async segments, as in `LUA_ROWS`.
const PROMPT_COMMAND_ROWS: &[Row] = &[
    // A new prompt ends the group of the old command, with SIGTERM also when the shell started with
    // it blocked.
    (
        "if psh.env.IN then psh.prompt { left = { '> ', { render = tostring, async = { 'sh', '-c',\n\
         'trap \"echo T >>t; exit\" TERM; echo $$ >>p; for i in $(seq 600); do sleep 0.05; done' } } } } end",
        &[
            ("", "$ "),
            ("exec env --block-signal=TERM IN=1 \"$PSH\"\r", "> "),
            ("until test -s p; do :; done; read x <p\r", "\r\n> "),
            ("until test -s t; do :; done; echo go''ne\r", "\r\ngone\r\n"),
        ],
        0,
    ),
    // One that ignores SIGTERM is killed and reaped while the prompt waits for a key.
    (
        "psh.prompt { left = { '> ', { render = tostring, async = { 'sh', '-c',\n\
         'trap \"\" TERM; echo $$ >>p; for i in $(seq 600); do sleep 0.05; done' } } } }",
        &[
            ("", "> "),
            ("until test -s p; do :; done; read x <p\r", "\r\n> "),
            (
                "(while kill -0 $x; do sleep 0.05; done 2>/dev/null; echo de''ad >/dev/tty) &\r",
                "dead\r\n",
            ),
        ],
        0,
    ),
    // The group ends also when its leader ended before, with and without the text shown.
    (
        "psh.prompt { left = { '> ',\n\
         { render = tostring, async = { 'sh', '-c', 'sleep 9 & echo $! >>p' } },\n\
         { render = function() return 'q' end, async = { 'sh', '-c', 'sleep 9 >&- & echo $! >>q' } },\n\
         } }",
        &[
            ("", "> q"),
            (
                "until test -s p && test -s q; do :; done; read x <p; read y <q; echo $((x > 0 && y > 0))\r",
                "\r\n1\r\n> q",
            ),
            (
                "until ! kill -0 $x && ! kill -0 $y; do :; done 2>/dev/null; echo go''ne\r",
                "gone\r\n",
            ),
        ],
        0,
    ),
    // The end of the shell ends the commands: `exit`, Ctrl-D and `os.exit`.
    (
        "if psh.env.IN then psh.prompt { left = { '> ', { render = tostring, async = { 'sh', '-c',\n\
         'trap \"\" TERM; echo $$ >p; for i in $(seq 600); do sleep 0.05; done' } } } } end",
        &[
            ("", "$ "),
            ("IN=1 \"$PSH\"\r", "> "),
            ("until test -s p; do :; done; exit\r", "\r\n$ "),
            (
                "read x <p; until ! kill -0 $x; do :; done 2>/dev/null; rm p; echo a''1\r",
                "a1\r\n$ ",
            ),
            ("IN=1 \"$PSH\"\r", "> "),
            ("until test -s p; do :; done\r", "\r\n> "),
            ("\x04", "\r\n$ "),
            (
                "read x <p; until ! kill -0 $x; do :; done 2>/dev/null; rm p; echo a''2\r",
                "a2\r\n$ ",
            ),
            ("IN=1 \"$PSH\"\r", "> "),
            ("until test -s p; do :; done; lua 'os.exit()'\r", "\r\n$ "),
            (
                "read x <p; until ! kill -0 $x; do :; done 2>/dev/null; rm p; echo a''3\r",
                "a3\r\n$ ",
            ),
        ],
        0,
    ),
    // A command that closes its output and runs on does not hold the keys; its status comes at its end.
    (
        "psh.prompt { left = { { async = { 'sh', '-c', 'exec >&-; sleep 0.4; exit 3' }, \n\
         render = function(out, status) return 'S' .. status end }, '> ' } }",
        &[("", "> "), ("echo a", "\r\x1b[K> echo a"), ("", "S3> echo a"), ("\r", "\r\na\r\n")],
        0,
    ),
    // A script with no `#!` gets the pipe only as its output.
    (
        "local f = io.open('s', 'w'); f:write('o=$(readlink /proc/$$/fd/1)\\n\\\n\
         ls -l /proc/$$/fd | grep -cF \"$o\"\\n'); f:close(); psh.run('chmod +x s')\n\
         psh.prompt { left = { { async = { './s' }, render = function(out) return out:sub(1, 1) end\n\
         }, '> ' } }",
        &[("", "1> ")],
        0,
    ),
    // The output is the one of the command also when the shell has no descriptor 1.
    (
        "local n = 0\n\
         psh.prompt { left = { { async = { 'sh', '-c', 'echo X; echo E >&2' }, render = function(out)\n\
         n = n + 1; return n .. out:gsub('\\n', '') end }, '> ' } }",
        &[("", "1X> "), ("exec >&-\r", "2X> ")],
        0,
    ),
    // A segment that sets `PS1` gives the prompt back, at a new prompt and when its command ends.
    (
        "psh.prompt { left = function() psh.var.PS1 = 'new> ' return 'L> ' end }",
        &[("", "new> "), ("echo hi\r", "\r\nhi\r\nnew> ")],
        0,
    ),
    (
        "psh.prompt { left = { 'L> ', { async = { 'sleep', '0.1' }, render = function()\n\
         psh.var.PS1 = 'new> ' end } } }",
        &[("", "L> "), ("echo a", "new> echo a"), ("\r", "\r\na\r\nnew> ")],
        0,
    ),
    // A script can not name the pipe.
    (
        "psh.prompt { left = { '> ', { async = { 'sleep', '9' }, render = tostring } } }",
        &[("", "> "), (": <&100\r", "100: bad fd number\r\n")],
        2,
    ),
];

/// The rows of completion: the text of `config.lua`, then as in `Row`.
const COMPLETION_ROWS: &[Row] = &[
    // bash-completion 2.16, unmodified, completes through its loader.
    (
        "psh.run([[BASH_COMPLETION_COMPAT_DIR=$PUMICE_BASH_COMPLETION/bash_completion.d\n\
         unset BASH_COMPLETION_USER_DIR BASH_COMPLETION_USER_FILE\n\
         . \"$PUMICE_BASH_COMPLETION/bash_completion\"]])",
        &[("", "$ "), ("ls --col\t", "ls --color"), ("\x15", "\x1b[J")],
        0,
    ),
    // Short, long and old-style flags with descriptions; a typed key closes the menu.
    (
        "psh.complete('echo', { flags = {\n\
           { short = 'v', long = 'verbose', desc = 'Be verbose' }, { old = 'name', desc = 'Old' } } })",
        &[
            ("", "$ "),
            (
                "echo -\t",
                "\r\n\x1b[1;4m-\x1b[22;24mname          \x1b[33m(Old)\x1b[0m         \
                 \x1b[1;4m-\x1b[22;24mv  \x1b[1;4m-\x1b[22;24m-verbose  \x1b[33m(Be verbose)\x1b[0m",
            ),
            ("v\r", "\r\n-v\r\n$ "),
            ("echo --ver\t -n\t\r", "\r\n--verbose -name\r\n"),
            // After `--` a word is not a flag.
            ("echo -- --ver\t\r", "\r\n-- --ver\r\n"),
        ],
        0,
    ),
    // One entry for a flag with two forms, the typed part marked, the description in parentheses; the
    // first form that matches goes in the line.
    (
        "psh.complete('echo', { files = false, flags = {\n\
           { short = 'n', long = 'dry-run', desc = 'Show what would run' }, { short = 'x', long = 'exec' } } })",
        &[
            ("", "$ "),
            (
                "echo -\t",
                "\r\n\x1b[1;4m-\x1b[22;24mn  \x1b[1;4m-\x1b[22;24m-dry-run  \x1b[33m(Show what would run)\x1b[0m  \x1b[1;4m-\x1b[22;24mx  \x1b[1;4m-\x1b[22;24m-exec",
            ),
            ("\t\r", "echo -n"),
            ("\x15", "$ "),
            ("echo --\t", "\r\n\x1b[1;4m--\x1b[22;24mdry-run"),
            ("\x15echo --d\t\r", "\r\n--dry-run\r\n$ "),
        ],
        0,
    ),
    // A theme sets the colors of the description and of the chosen match.
    (
        "psh.complete('echo', { files = false, flags = {\n\
           { short = 'n', long = 'dry-run', desc = 'Show what would run' }, { short = 'x', long = 'exec' } } })\n\
         psh.theme { description = '\\27[35m', chosen = '\\27[4m' }",
        &[
            ("", "$ "),
            ("echo -\t", "\x1b[35m(Show what would run)"),
            ("\t", "\x1b[4m\x1b[1;4m-\x1b[22;24mn"),
            ("\x15", "\x1b[J"),
        ],
        0,
    ),
    // The argument of a flag: the next word, after `=`, or joined to short flags. A file only there.
    (
        "psh.run('>zfile')\n\
         psh.complete('echo', { files = false, flags = { { short = 'q' }, { long = 'in', arg = {} },\n\
           { short = 'c', long = 'color', arg = { 'always', 'never' }, files = false } } })",
        &[
            ("", "$ "),
            ("echo --color al\t --color=ne\t -qcne\t\r", "always --color=never -qcnever\r\n$ "),
            ("echo -c zf\t --in zf\t --in=zf\t zf\t\r", "\r\n-c zf --in zfile --in=zfile zf\r\n"),
        ],
        0,
    ),
    // A subcommand with its flags; none after another operand.
    (
        "psh.complete('echo', { flags = { { short = 'C', arg = {} } }, files = false,\n\
           subcommands = { remote = { desc = 'Manage', flags = { { long = 'prune' } } } } })",
        &[
            ("", "$ "),
            ("echo -C x rem\t --pr\t\r", "\r\n-C x remote --prune\r\n$ "),
            ("echo x rem\t --pr\t\r", "\r\nx rem --pr\r\n"),
        ],
        0,
    ),
    // The menu moves with the arrows (both encodings), Ctrl-N; a letter (also in the kitty
    // encoding) closes the menu and is text, after a chosen match too (the line goes on from it).
    (
        "psh.complete('echo', { files = false, args = { 'aa', 'ab', 'ac' } })",
        &[
            ("", "$ "),
            ("echo a\t\x1b[B\r\r", "\r\naa\r\n$ "),
            ("echo a\t\x1bOB\x1bOB\r\r", "\r\nab\r\n$ "),
            ("echo a\t\x0e\x0e\x10\r\r", "\r\naa\r\n$ "),
            ("echo a\t\tj\r", "\r\naaj\r\n$ "),
            ("echo a\t\t\x1b[106u\r", "\r\naaj\r\n$ "),
            ("echo a\t\x1b[B\x1b[B\r\r", "\r\nab\r\n$ "),
            ("echo a\tj\r", "\r\naj\r\n$ "),
        ],
        0,
    ),
    // A chosen match shows in the line at once and typing goes on from it; Esc puts the typed word back
    // and Enter keeps the match without running the line.
    (
        "psh.complete('echo', { files = false, args = { 'aa', 'ab', 'ac' } })",
        &[
            ("", "$ "),
            ("echo a\t\x1b[B", "$ echo aa"),
            ("j\r", "\r\naaj\r\n$ "),
            ("echo a\t\x1b[B\x1b", "\x1b[J"),
            ("\r", "\r\na\r\n$ "),
            ("echo a\t\x1b[B\x03\r", "\r\na\r\n$ "),
            ("echo a\t\x1b[B\r", "$ echo aa"),
            ("\x15", "\x1b[J"),
        ],
        0,
    ),
    // Ctrl-S: text filters the matches, case does not matter, Backspace widens the filter.
    (
        "psh.complete('echo', { files = false, args = { 'aa', 'ab', 'Ac' } })",
        &[
            ("", "$ "),
            ("echo \t\x13", "search: "),
            ("C", "search: C"),
            ("\r\r", "\r\nAc\r\n$ "),
            ("echo \t\x13c\x7fb\r\r", "\r\nab\r\n$ "),
            ("echo \t\x13b\x1b", "\x1b[J"),
            ("\r", "\r\n\r\n$ "),
        ],
        0,
    ),
    // The package specs: pacman with its operations, paru through `wraps`, apt and flatpak. The fake
    // programs print fixed lists; the specs ask them only for the local database.
    (
        "psh.run([[mkdir bin; cat >bin/pacman <<'EOF'\n#!/bin/sh\ncase $1 in\n\
         -Sl) printf 'core bash 5.2 [installed]\\nextra firefox 130.0-1\\nextra firewalld 2.2-1\\n';;\n\
         -Q) printf 'bash 5.2\\nlibxml2 2.9\\nlinux 6.1\\n';;\nesac\nEOF\n\
         cat >bin/apt-cache <<'EOF'\n#!/bin/sh\nprintf 'firefox\\nfirewalld\\nvim\\n'\nEOF\n\
         cat >bin/flatpak <<'EOF'\n#!/bin/sh\ncase $1 in\nlist) printf 'org.mozilla.firefox\\tFirefox\\n\
         org.gnome.Calc\\tCalculator\\n';;\nesac\nEOF\n\
         chmod +x bin/*; PATH=$PWD/bin:$PATH]])",
        &[
            ("", "$ "),
            ("pacman -S fi\t", "\x1b[33m(extra 130.0-1)"),
            ("\x15pacman -R li\t", "\x1b[33m(6.1)"),
            ("\x15paru -S fi\t", "\x1b[33m(extra 130.0-1)"),
            // The first Tab adds the common part; the menu marks the typed part of each name.
            ("\x15apt install fi\t", "\x1b[22;24mwalld"),
            ("\x15flatpak run org.\t", "\x1b[33m(Firefox)"),
            ("\x15", "$ "),
        ],
        0,
    ),
    // The bridge specs: kubectl and nix ask the tool itself, through its own protocol. The fake tools
    // print fixed output and log their arguments. Directive 4 of kubectl keeps the file `podfile` out.
    (
        r#"psh.run('mkdir bin; touch podfile nofile')
           local function fake(name, body)
               local file = assert(io.open(psh.var.HOME .. '/bin/' .. name, 'w'))
               file:write(body)
               file:close()
           end
           fake('kubectl', [[#!/bin/sh
echo "$*" >>"$HOME/kubectl.log"
case "$*" in *" po") printf 'pod-a\tRunning\npod-b\tDone\n:4\n' ;; *) printf 'node-a\tWorker\n:0\n' ;; esac
]])
           fake('nix', [[#!/bin/sh
echo "$NIX_GET_COMPLETIONS $*" >>"$HOME/nix.log"
case "$*" in *" .") printf 'attrs\n.#\n.#psh\n' ;; *) printf 'normal\nbuild\tBuild a derivation\n' ;; esac
]])
           psh.run('chmod +x bin/kubectl bin/nix')
           psh.env.PATH = psh.var.HOME .. '/bin:' .. psh.env.PATH"#,
        &[
            ("", "$ "),
            ("kubectl get po\t", "(Running)"),
            // The common part of `pod-a` and `pod-b` is `pod-`; a file `podfile` would make it `pod`.
            ("\x15kubectl get po\t", "$ kubectl get pod-\r\n"),
            ("\x15kubectl get n\t", "\x1b[22;24mfile"),
            ("\x15nix bu\t", "nix build"),
            ("\x15nix build .\t", "nix build .#psh"),
            ("\x15cat kubectl.log\r", "__complete get po\r\n"),
            ("cat nix.log\r", "2 --offline bu\r\n"),
        ],
        0,
    ),
    // The runner specs: npm, pnpm and the `package.json` read as text; just, go and rustup ask their fake
    // tools, which print fixed lists. `left-pad` is the dependency; `build` and `test` the scripts.
    (
        r#"local file = assert(io.open('package.json', 'w'))
           file:write('{"scripts":{"build":"tsc -p .","test":"vitest run"},"dependencies":{"left-pad":"^1.3.0"}}')
           file:close()
           psh.run('mkdir bin')
           local function fake(name, body)
               local file = assert(io.open(psh.var.HOME .. '/bin/' .. name, 'w'))
               file:write(body)
               file:close()
           end
           fake('just', [[#!/bin/sh
echo '{"recipes":{"build":{"doc":null},"test":{"doc":"Run the tests"}}}'
]])
           fake('go', [[#!/bin/sh
case "$*" in "env -json") echo '{"GOOS":"linux","GOPATH":"/x"}' ;; esac
]])
           fake('rustup', [[#!/bin/sh
case "$*" in
  "target list --installed") echo x86_64-unknown-linux-gnu ;;
  "target list") printf 'x86_64-unknown-linux-gnu (installed)\naarch64-unknown-linux-gnu\n' ;;
esac
]])
           psh.run('chmod +x bin/just bin/go bin/rustup')
           psh.env.PATH = psh.var.HOME .. '/bin:' .. psh.env.PATH"#,
        &[
            ("", "$ "),
            ("npm run bu\t", "npm run build"),
            ("\x15pnpm bu\t", "pnpm build"),
            ("\x15npm uninstall le\t", "npm uninstall left-pad"),
            ("\x15just te\t", "just test"),
            ("\x15go env GOP\t", "go env GOPATH"),
            ("\x15go mod ti\t", "go mod tidy"),
            ("\x15rustup target add aarch\t", "rustup target add aarch64-unknown-linux-gnu"),
            ("\x15npm run \t", "(tsc -p .)"),
            ("\x15just \t", "(Run the tests)"),
            ("\x15", "$ "),
        ],
        0,
    ),
    // A generated spec comes last: it completes a command with nothing else, and a `complete` spec of
    // bash keeps its words.
    (
        "psh.run([[mkdir -p data/pumice/generated\n\
         for c in fakecmd hascmd; do printf '%s\\n' '-- generated by psh' \
         'return { flags = { { long = \"zebra\", desc = \"Z\" } } }' >data/pumice/generated/$c.lua; done\n\
         complete -W apple hascmd]])",
        &[
            ("", "$ "),
            ("fakecmd -\t", "-zebra"),
            ("\x15hascmd a\t", "hascmd apple"),
            ("\x15", "$ "),
        ],
        0,
    ),
    // `complete --from-help` writes a spec that the next Tab reads.
    (
        "psh.run([[mkdir bin; printf '#!/bin/sh\\necho \"  --helpflag  From help.\"\\n' >bin/helpcmd\n\
         chmod +x bin/helpcmd; PATH=$PWD/bin:$PATH]])",
        &[
            ("", "$ "),
            ("complete --from-help helpcmd\r", "$ "),
            ("helpcmd -\t", "-helpflag"),
            ("\x15", "$ "),
        ],
        0,
    ),
];

/// The rows of the arguments of a spec and of the words and quotes of a match, as in `COMPLETION_ROWS`.
const COMPLETION_WORD_ROWS: &[Row] = &[
    // Tab after Enter took a folder lists what is in it; `cd` has folders only.
    (
        "psh.run('mkdir da db sub; >da/ff; >da/gg; >sua')",
        &[
            ("", "$ "),
            ("echo d\t\t\r\t", "da/\x1b[22;24mgg"),
            ("\x15cd su\t", "cd sub/"),
            ("\x15", "$ "),
        ],
        0,
    ),
    // Arguments: a list with files after it, a command in a subshell, and a function.
    (
        "psh.run('>tfile'); psh.complete('echo', { args = { 'one', { 'two', 'Second' } } })",
        &[("", "$ "), ("echo tw\t tf\t\r", "\r\ntwo tfile\r\n")],
        0,
    ),
    (
        "psh.complete('echo', { args = psh.args.from([[X=1; printf 'alpha\\tFirst\\nally\\n']]) })",
        &[
            ("", "$ "),
            ("echo a\t", "echo al"),
            (
                "",
                "\r\n\x1b[1;4mal\x1b[22;24mly            \x1b[1;4mal\x1b[22;24mpha  \x1b[33m(First)\x1b[0m",
            ),
            ("p\t $X.\r", "\r\nalpha .\r\n"),
        ],
        0,
    ),
    (
        "psh.complete('echo', { args = function(words, current) return { current .. words[2] } end })",
        &[("", "$ "), ("x=$(echo no); >f y=2 echo w q\t 2>f; cat f\r", "\r\nw qw\r\n")],
        0,
    ),
    // `#` starts a comment only at the start of a word (XCU 2.3); the bare `.#` is not offered.
    (
        "psh.complete('echo', { args = { '.#psh', '#x' } })",
        &[("", "$ "), ("echo .\t", "echo .#psh"), ("\x15echo \t\t", "\\#x"), ("\x15", "$ ")],
        0,
    ),
    // The words are those of the command that holds the cursor.
    (
        "psh.complete('echo', { args = function(words) return { 'w' .. table.concat(words, '.') } end })",
        &[
            ("", "$ "),
            ("a=1 echo $(false; echo 'a b' w\t)\r", "\r\na b wecho.a b\r\n$ "),
            ("echo >f $(false) w\t; cat f\r", "wecho.$()\r\n"),
        ],
        0,
    ),
    // A condition of a flag, of a subcommand and of a whole spec.
    (
        "local function on(words) return words[2] == 'on' end\n\
         psh.complete('echo', { flags = { { long = 'yes', condition = on } } })\n\
         psh.complete('printf', { condition = on, args = { '%sarg' } })",
        &[
            ("", "$ "),
            ("echo --y\t\r", "\r\n--y\r\n$ "),
            ("echo on --y\t\r", "\r\non --yes\r\n$ "),
            ("printf %sa\t\r", "\r\na$ "),
        ],
        0,
    ),
    // `files = false`, and files with no spec.
    (
        "psh.run('>zfile'); psh.complete('echo', { files = false })",
        &[("", "$ "), ("echo zf\t\r", "\r\nzf\r\n$ "), ("ls zf\t\r", "\r\nzfile\r\n")],
        0,
    ),
    // `wraps` uses the spec of another command too, also in a ring.
    (
        "psh.complete('other', { wraps = 'echo', flags = { { long = 'theirs' } } })\n\
         psh.complete('echo', { wraps = 'other', flags = { { long = 'ours' } } })",
        &[("", "$ "), ("echo --o\t --t\t\r", "\r\n--ours --theirs\r\n")],
        0,
    ),
    // The menu: Tab and Shift-Tab move and wrap around, Enter takes one, Esc and Ctrl-U close it, and
    // Enter with nothing chosen runs the line.
    (
        "psh.complete('echo', { files = false, args = { '30', '10', '20' } })",
        &[
            ("", "$ "),
            ("echo \t", "\r\n10  20  30"),
            ("\t", "\x1b[7m10\x1b[0m  20  30"),
            ("\x1b[Z", "10  20  \x1b[7m30\x1b[0m"),
            ("\t\t", "10  \x1b[7m20\x1b[0m  30"),
            ("\r", "\x1b[J"),
            ("\r", "\r\n20\r\n$ "),
            ("echo \t", "30"),
            ("\t", "\x1b[7m10"),
            ("\x1b", "\x1b[J"),
            ("x\r", "\r\nx\r\n$ "),
            ("echo y \t", "30"),
            ("\x15echo \t", "30"),
            ("\r", "\x1b[J"),
            ("", "\r\n\r\n$ "),
            // A late answer of the terminal to the kitty query is not a key: the menu stays open.
            ("echo \t", "\r\n10  20  30"),
            ("\t", "\x1b[7m10\x1b[0m"),
            ("\x1b[?0u\r", "\x1b[J"),
            ("\r", "\r\n10\r\n"),
        ],
        0,
    ),
    // A completed word is quoted; a control character of a description does not reach the terminal.
    (
        "psh.complete('echo', { files = false, args = { 'a b', 'c;d', { 'e1', '\\27[31m' }, 'e2' } })",
        &[
            ("", "$ "),
            ("echo a\t c\t\r", "\r\na b c;d\r\n$ "),
            (
                "echo e\t",
                "\r\n\x1b[1;4me\x1b[22;24m1  \x1b[33m([31m)\x1b[0m  \x1b[1;4me\x1b[22;24m2",
            ),
            ("\x15", "\x1b[J"),
        ],
        0,
    ),
    // A newline of a match, from a spec or a file, never ends the command: in a quote, in a quote that
    // a line before opened, in a comment, in backquotes and in a here-document.
    (
        "psh.run('pwn() { echo ran; }')\n\
         psh.complete('echo', { files = false, args = { 'a b\\npwn', 'b\\npwn' } })",
        &[
            ("", "$ "),
            ("echo 'a b\t'\r", "\r\na b\r\npwn\r\n$ "),
            ("echo \"a b\t\"\r", "\r\na b\r\npwn\r\n$ "),
            ("echo a\\ b\t\r", "\r\na b\r\npwn\r\n$ "),
        ],
        0,
    ),
    (
        "psh.run([[pwn() { echo ran; }; >'a b\npwn'; >'b\npwn']])",
        &[("", "$ "), ("echo 'a b\t'\r", "\r\na b\r\npwn\r\n$ ")],
        0,
    ),
    (
        "psh.run([[pwn() { echo ran; }; >'k\npwn\nk']])",
        &[("", "$ "), ("echo 'q\r", "> "), ("x k\t'\r", "\r\nq\r\nx k\r\n$ ")],
        0,
    ),
    (
        "psh.run([[pwn() { echo ran; }; >'k\npwn\nk']])",
        &[("", "$ "), (": # k\t\r", "# k\r\x1b[7C\r\x1b[7C\r\n$ ")],
        0,
    ),
    (
        "psh.run([[pwn() { echo ran; }; >'k\\;pwn'; >lmn]])",
        &[("", "$ "), ("echo `echo k\t`\r", "\r\nk\r\n$ "), ("echo `echo l\t`\r", "\r\nlmn\r\n")],
        0,
    ),
    ("psh.run('>kfile')", &[("", "$ "), ("cat <<E\r", "> "), ("k\t\rE\r", "\r\nk\r\n$ ")], 0),
    // The words before the cursor in a command of two lines.
    (
        "psh.complete('echo', { args = function(words) return { 'w' .. words[2] } end })",
        &[("", "$ "), ("echo a\\\r", "> "), ("b w\t\r", "\r\nab wab\r\n")],
        0,
    ),
    // The common prefix does not end in the middle of an escape.
    (
        "psh.complete('echo', { files = false, args = { 'a b', 'a;c' } })",
        &[
            ("", "$ "),
            ("echo a\t", "\x1b[1;4ma\x1b[22;24m\\ b  \x1b[1;4ma\x1b[22;24m\\;c"),
            ("\r", "\r\na\r\n$ "),
        ],
        0,
    ),
    // A line continuation does not split the word at the cursor.
    (
        "psh.complete('echo', { files = false, args = { 'wabc' } })",
        &[
            ("", "$ "),
            ("echo w\\\r", "> "),
            ("ab\r", "\r\nwab\r\n$ "),
            ("\x1b[A\t\r", "\r\nwabc\r\n$ "),
        ],
        0,
    ),
    // More matches than rows of the terminal: a page, and the place in the list.
    (
        "local all = {}; for n = 100, 160 do all[#all + 1] = n .. ('x'):rep(60) end\n\
         psh.complete('echo', { files = false, args = all })",
        &[
            ("", "$ "),
            ("echo \t", "\x1b[1;4m1\x1b[22;24m00x"),
            ("", "\r\n\x1b[33mrows 1-22 of 61\x1b[0m"),
            ("\x1b[Z", "\x1b[7m\x1b[1;4m1\x1b[22;24m60x"),
            ("", "\x1b[33mrows 45-61 of 61\x1b[0m"),
            ("\x15", "\x1b[J"),
        ],
        0,
    ),
];

/// The rows of errors and Ctrl-C in functions, `complete` of bash and the specs that ship in psh, as
/// in `COMPLETION_ROWS`.
const COMPLETION_FUNCTION_ROWS: &[Row] = &[
    // An error shows below the line with its place. `$?` stays, and `os.exit` ends the shell.
    (
        "psh.complete('x')",
        &[("", "config.lua:1: psh.complete: a command and a spec expected\r\n$ ")],
        0,
    ),
    (
        "psh.complete('echo', { args = function() psh.run('false'); return { 'kk' } end })\n\
         psh.complete('ls', { args = function() error('boom') end })\n\
         psh.complete('cat', { args = function() os.exit(4) end })",
        &[
            ("", "$ "),
            ("(exit 3)\r", "$ "),
            ("echo k\t $?\r", "\r\nkk 3\r\n$ "),
            ("ls \t", "\r\npsh: "),
            ("", "config.lua:2: boom\r\n$ ls "),
            ("\x15cat \t", "\r\n"),
        ],
        4,
    ),
    // Ctrl-C stops a function that loops and discards the line.
    (
        "psh.complete('echo', { args = function() io.stderr:write('go') while true do end end })",
        &[("", "$ "), ("echo \t", "go"), ("\x03", "config.lua:1: interrupted\r\n"), ("", "$ ")],
        130,
    ),
    // Ctrl-C ends the command of `psh.args.from` that ignores it, and one that its shell left behind.
    (
        "psh.complete('echo', { args = psh.args.from([[trap '' INT; echo $$ >pid; echo go >/dev/tty\n\
           sleep 30]]) })",
        &[("", "$ "), ("echo \t", "go"), ("\x03", "\r\n$ "), ("echo o''k\r", "\r\nok\r\n")],
        0,
    ),
    (
        "psh.complete('echo', { args = psh.args.from([[sleep 30 & echo $! >pid; echo go >/dev/tty]]) })",
        &[
            ("", "$ "),
            ("echo \t", "go"),
            ("\x03", "\r\n$ "),
            ("while kill -0 $(cat pid) 2>/dev/null; do :; done; echo go''ne\r", "\r\ngone\r\n"),
        ],
        0,
    ),
    // `complete` of bash for a command with no Lua spec: its words, and files only as `-o` says.
    (
        "psh.run('mkdir adir; >azfile'); psh.complete('ls', { files = false, args = { 'lua' } })",
        &[
            ("", "$ "),
            ("complete -W 'apple avocado' echo ls\r", "\r\n$ "),
            ("echo ap\t az\t\r", "\r\napple az\r\n$ "),
            ("ls l\t", "ls lua"),
            ("\x15complete -o default -W never echo\r", "\r\n$ "),
            ("echo az\t ad\t --x=ne\t a:b:ne\t\r", "azfile adir/ --x=never a:b:never\r\n$ "),
            ("complete -o dirnames echo\r", "\r\n$ "),
            ("echo az\t c=ad\t\r", "\r\naz c=adir/\r\n$ "),
            ("complete -o plusdirs -W adz echo\r", "\r\n$ "),
            ("echo ad\t", "\r\n\x1b[1;4mad\x1b[22;24mir/  \x1b[1;4mad\x1b[22;24mz"),
            ("\x15set -o posix\r", "\r\n$ "),
            ("echo ad\t\r", "\r\nadir/\r\n$ "),
        ],
        0,
    ),
    // A function gets the line and the words, split at `=` and `:`; `$?` stays, no output is shown.
    (
        "psh.run([[f() { echo noise; echo noise >&2; read x\n\
           COMPREPLY=(\"$x$1,$2,$3,$COMP_CWORD,$COMP_LINE,$COMP_POINT,${COMP_WORDS[*]}\"); return 3; }\n\
           complete -F f echo]])",
        &[
            ("", "$ "),
            ("./echo \t", "./echo ./echo,,./echo,1,./echo\\ ,7,./echo\\ "),
            ("\x15false; echo $? \t\r", "\r\n1 echo,,$?,2,echo $? ,8,echo $? \r\n$ "),
            ("X=1 echo  a=b:\t\r", "\r\na=b:echo,,b,4,echo  a=b:,10,echo a = b :\r\n$ "),
        ],
        0,
    ),
    // Matches with special characters are quoted; one that does not start with the word is out.
    (
        "psh.run([[f() { IFS=x; unset COMP_WORDS; COMPREPLY=(\"it's a;b\" $'q\\nr' -n '' zz); }\n\
           complete -F f echo]])",
        &[("", "$ "), ("echo i\t q\t -\t no\t\r", "\r\nit's a;b q\r\nr -n no\r\n$ ")],
        0,
    ),
    // `compopt` in a function, which can not close the copies of the shell. One `/` for a folder.
    (
        "psh.run([[mkdir ad be; f() { compopt -o filenames -o nosort +o default; COMPREPLY=(zz ad be/ zz)\n\
           exec 0<&- 1>&- 2>&-; for n in 0 1 2 3 4 5; do command eval \"command exec 10$n<&-\"; done; }\n\
           complete -o default -F f echo]])",
        &[
            ("", "$ "),
            ("echo \t", "\r\nzz   ad/  be/"),
            ("\x15echo a\t b\t no\t\r", "\r\nad/ be/ no\r\n$ "),
        ],
        0,
    ),
    // `-D` after the `*` spec of Lua; its function can load the spec (124), once for each Tab. `-C`
    // runs a command. An error, a loop and `set -e` do not end the shell, `exit` does.
    (
        "psh.run([[load() { complete -W loaded \"$1\"; return 124; }; complete -D -F load\n\
           again() { N=$N+; return 124; }; complete -F again cd\n\
           c() { echo \"e$COMP_LINE$COMP_POINT$2\"; echo no; }; complete -C c type\n\
           f() { COMPREPLY=(ab); : $((1/0)); }; g() { echo go >/dev/tty; while :; do :; done; }\n\
           k() { false; COMPREPLY=(k); }; h() { k; false; exit 7; }\n\
           complete -F f fg; complete -F g pwd; complete -F h true]])\n\
         psh.complete('*', function(w) return w[1] == 'ls' and { files = false, args = { 'star' } } or nil end)",
        &[
            ("", "$ "),
            ("echo lo\t\r", "\r\nloaded\r\n$ "),
            ("ls st\t", "ls star"),
            ("\x15cd lo\t", "cd lo"),
            ("\x15type e\t", "type etype\\ e6e"),
            ("\x15fg a\t", "fg a"),
            ("\x15pwd \t", "go"),
            ("\x03", "$ "),
            ("set -e; compgen -F k || :; echo $N.\r", "\r\nk\r\n++.\r\n$ "),
            ("true \t", "true "),
        ],
        7,
    ),
    // A completion that recurses without end gives no match, and the line stays.
    (
        "psh.run([[r() { n=$((n+1)); compgen -F r; compgen -F r; }; complete -F r echo]])",
        &[("", "$ "), ("echo a\tb\r", "\r\nab\r\n$ ")],
        0,
    ),
    // A quoted separator does not split. A job does not give back the mode of the editor.
    (
        "psh.run([[f() { sh -c :; COMPREPLY=(\"$2=$COMP_CWORD\"); }; complete -F f echo]])\n\
         psh.complete('ls', { args = function() psh.run('sh -c :') end })",
        &[
            ("", "$ "),
            ("echo 'a:b\t' a\\=b\t a:b\t\r", "\r\na:b=1 a=b=2 a:b=9\r\n$ "),
            ("ls q\t\x15sh -c 'echo go; exec sleep 30'\r", "\r\ngo\r\n"),
            ("\x03stty -a\r", " icanon"),
        ],
        0,
    ),
    // The specs that ship in psh; one of the user replaces it.
    (
        "psh.run([[printf 'all: x\\n\\nclean: ## Remove output\\nX := 1\\n\\techo a: b\\n' >Makefile\n\
         mkdir .ssh; printf 'Host box \"qbox\" \"my host\" *.x # note\\n  HostName a\\n' >.ssh/config\n\
         printf 'zed:\\n' >Other.mk; printf 'Host other\\n' >other.conf]])",
        &[
            ("", "$ "),
            ("make \t", "\r\nall    "),
            ("", "clean  \x1b[33m(Remove output)\x1b[0m"),
            ("\x15ssh \t", "\r\nbox   qbox\x1b"),
            // A flag that names the file or the folder moves the list there.
            ("\x15make -f Other.mk \t", "make -f Other.mk zed"),
            ("\x15ssh -F other.conf \t", "ssh -F other.conf other"),
            ("\x15cargo clip\t", "cargo clippy"),
            ("\x15git sta\tg", "git stag"),
            ("\x15", "$ "),
        ],
        0,
    ),
    // ssh also completes the hosts of `known_hosts` and the targets of the history; a hashed line, a
    // marker line, a comment and the argument of an option are not hosts.
    (
        "psh.run([[mkdir .ssh; printf 'a.example,10.0.0.1 ssh-ed25519 AAAA\\n[b.example]:2222 ssh-rsa AAAA\\n\
         |1|hashed= ssh-rsa AAAA\\n@revoked c.example ssh-rsa AAAA\\n# d.example\\n' >.ssh/known_hosts]])",
        &[
            ("", "$ "),
            // The history is not loaded yet when `config.lua` runs, so the rows add the lines.
            (
                "lua 'psh.history.add(\"ssh -p 2222 root@10.0.0.9\") psh.history.add(\"ssh dev\")'\r",
                "$ ",
            ),
            ("ssh a.e\t", "ssh a.example"),
            ("\x15ssh b.e\t", "ssh b.example"),
            ("\x15ssh -J 10.0.0.1\t", "ssh -J 10.0.0.1"),
            ("\x15ssh de\t", "ssh dev"),
            ("\x15ssh roo\t", "ssh root@10.0.0.9"),
            ("\x15ssh c.\t", "ssh c."),
            ("\x15ssh d.\t", "ssh d."),
            ("\x15ssh |\t", "ssh |"),
            ("\x15ssh 22\t", "ssh 22"),
            ("\x15", "$ "),
        ],
        0,
    ),
    // systemctl, journalctl, sv, nmcli and bluetoothctl read their values from the system. Fake tools
    // first on `PATH` print fixed lists; `SVDIR` is a folder with two services.
    (
        r#"psh.run([[mkdir -p fake svc/sshd svc/agetty
cat >fake/systemctl <<'EOF'
#!/bin/sh
case "$1" in
list-units) printf 'sshd.service loaded active running OpenSSH daemon\nssh-agent.service loaded active running SSH key agent\n' ;;
list-unit-files) printf 'sshd.service enabled enabled\n' ;;
esac
EOF
cat >fake/nmcli <<'EOF'
#!/bin/sh
case "$*" in
"-t -f NAME,TYPE connection show") printf 'home:802-11-wireless\nlab\\:net:802-3-ethernet\n' ;;
esac
EOF
cat >fake/bluetoothctl <<'EOF'
#!/bin/sh
printf 'Device AA:BB:CC:DD:EE:01 Headphones\nDevice AA:BB:CC:DD:EE:02 Speaker\n'
EOF
chmod +x fake/*
export PATH=$PWD/fake:$PATH SVDIR=$PWD/svc]])"#,
        &[
            ("", "$ "),
            // The menu underlines the common `ssh`, so the rest of a name comes after an escape.
            ("systemctl restart ss\t", "-agent.service"),
            ("", "(SSH key agent)"),
            ("", "(OpenSSH daemon)"),
            ("\x15journalctl -u ss\t", "-agent.service"),
            ("\x15sv up ag\t", "sv up agetty"),
            ("\x15nmcli c up ho\t", "nmcli c up home"),
            ("\x15nmcli c up \t", "lab:net"),
            ("", "802-3-ethernet"),
            ("\x15bluetoothctl connect AA\t", "Headphones"),
            ("\x15", "$ "),
        ],
        0,
    ),
    // No `~/.ssh` and no history: no error and no host.
    ("", &[("", "$ "), ("ssh \t", "ssh "), ("x", "ssh x"), ("\x15", "$ ")], 0),
    (
        "psh.complete('git', { files = false, subcommands = { zap = {} } })",
        &[("", "$ "), ("git z\t", "git zap"), (" \x15git sw\t", "git sw"), ("\x15", "$ ")],
        0,
    ),
];

#[test]
fn lua_rows() {
    for &row in LUA_ROWS {
        run_lua_row(row, &[], TOOLS);
    }
}

#[test]
fn bind_hook_rows() {
    for &row in BIND_HOOK_ROWS {
        run_lua_row(row, &[], TOOLS);
    }
}

#[test]
fn history_command_rows() {
    for &row in HISTORY_COMMAND_ROWS {
        run_lua_row(row, &[], TOOLS);
    }
}

#[test]
fn completion_rows() {
    run_lua_rows(COMPLETION_ROWS);
}

#[test]
fn completion_word_rows() {
    run_lua_rows(COMPLETION_WORD_ROWS);
}

#[test]
fn completion_function_rows() {
    run_lua_rows(COMPLETION_FUNCTION_ROWS);
}

/// The branches of a scratch repository. The sandbox of the nix build has no git.
#[test]
fn git_checkout_completes_the_branches() {
    if Command::new("git").arg("--version").output().is_err() {
        eprintln!("skipped: no git");
        return;
    }
    run_lua_rows(&[(
        "psh.run([[git init -q -b main && git -c user.name=t -c user.email=t@example.invalid \
         commit -q --allow-empty -m t && git branch feature\n\
         git init -q -b main sub && git -C sub -c user.name=t -c user.email=t@example.invalid \
         commit -q --allow-empty -m t && git -C sub branch other]])",
        &[
            ("", "$ "),
            ("git checkout fe\t", "git checkout feature"),
            ("\x15git switch \t", "\r\nfeature"),
            ("", "main"),
            ("\x15", "\x1b[J"),
            ("git -C sub checkout \t", "other    "),
            ("\x15", "\x1b[J"),
        ],
        0,
    )]);
}

/// The completion of nvm v0.40.1, unmodified, with a fake `nvm`.
#[test]
fn nvm_completes_its_commands_versions_and_aliases() {
    if std::env::var_os("PUMICE_NVM").is_none() {
        eprintln!("skipped: PUMICE_NVM is not set");
        return;
    }
    run_lua_rows(&[(
        "psh.run([[nvm() { :; }; nvm_ls() { echo v18.2.0 v20.1.0; }; NVM_DIR=$HOME/.nvm\n\
         mkdir -p .nvm/alias/lts; >.nvm/alias/default; >.nvm/alias/lts/argon\n\
         . \"$PUMICE_NVM/bash_completion\"]])",
        &[
            ("", "$ "),
            ("nvm unin\t", "nvm uninstall"),
            ("\x15nvm use v2\t", "nvm use v20.1.0"),
            ("\x15nvm alias d\t", "nvm alias default"),
            ("\x15nvm alias default v1\t\r", "default v18.2.0\r\x1b[27C\r\n$ "),
        ],
        0,
    )]);
}

/// Makes the plugin folder `d` with the manifest `$1` and the code `$2`, for the rows below.
macro_rules! plugin {
    ($manifest:literal, $code:literal, $rest:literal) => {
        concat!(
            "psh.run([[mkdir -p d/lua/d d/completions\ncat >d/plugin.lua <<'EOF'\n",
            $manifest,
            "\nEOF\ncat >d/lua/d/init.lua <<'EOF'\n",
            $code,
            "\nEOF\n]])\n",
            $rest
        )
    };
}

/// Prints the Lua values `$values` of the object `t` of `timings --json`.
macro_rules! timings {
    ($values:literal) => {
        concat!(
            "timings --json >j; lua 't = psh.json(io.open(\"j\"):read(\"a\")); print(",
            $values,
            ")'\r"
        )
    };
}

/// A prompt hook, at line 2, that takes 80 ms while `S` is set.
macro_rules! slow_hook {
    ($first:literal) => {
        concat!(
            $first,
            "\npsh.hook('prompt', function() if psh.var.S then os.execute('sleep 0.08') end end)"
        )
    };
}

const TIMINGS_ROWS: &[Row] = &[
    // A slow hook warns once and is the first of its part; the JSON form has the same parts.
    (
        slow_hook!("psh.hook('prompt', function() end)"),
        &[
            ("", "$ "),
            ("S=1\r", "[5C\r\npsh: hook prompt from "),
            ("", "config.lua:2 took "),
            ("", " ms (timings)\r\n$ "),
            ("echo a\r", "\r\na\r\n$ "),
            ("unset S; timings\r", "\r\nstart\r\n"),
            ("", "first prompt\r\n"),
            ("", "\r\nhooks\r\n"),
            ("", "config.lua:2\r\n"),
            ("", "config.lua:1\r\n"),
            (
                timings!(
                    "t.hooks[1].ms >= 80, t.hooks[1].event, #t.start, t.start[1].percent, #t.plugins, #t.segments, #t.runs > 3"
                ),
                "\r\ntrue\tprompt\t4\t100.0\t0\t0\ttrue\r\n",
            ),
            (
                concat!("timings --reset; ", timings!("#t.hooks, #t.runs, #t.start")),
                "\r\n0\t0\t4\r\n",
            ),
            ("timings --json x; echo s$?\r", "timings: usage"),
            ("", "s2\r\n$ "),
        ],
        0,
    ),
    (
        slow_hook!("psh.opt.timings_warn = false"),
        &[
            ("", "$ "),
            ("S=1\r", "[5C\r\n$ "),
            ("lua 'print(psh.opt.timings_warn)'\r", "\r\nfalse\r\n"),
        ],
        0,
    ),
    // A slow sync segment warns; an async one is timed to its reply.
    (
        "psh.prompt { left = { function() if psh.var.S then os.execute('sleep 0.08') end end, { async = { 'true' }, render = function() end }, '$ ' } }",
        &[
            ("", "$ "),
            ("S=1\r", "psh: segment left 1 from "),
            ("", "config.lua:1 took "),
            ("unset S\r", "$ "),
            (
                timings!("t.segments[1].segment, t.segments[2].segment, t.segments[2].from"),
                "\r\nleft 1\tasync\ttrue\r\n",
            ),
        ],
        0,
    ),
    // Two files whose long paths end the same are two hooks.
    (
        "for _, d in ipairs { 'a', 'b' } do\n\
         local dir = psh.var.HOME .. '/' .. d .. ('x'):rep(80)\n\
         psh.run('mkdir ' .. dir .. ' && echo \"psh.hook([[cd]], print)\" >' .. dir .. '/h.lua')\n\
         dofile(dir .. '/h.lua') end",
        &[
            ("", "$ "),
            (
                concat!("cd .; ", timings!("#t.hooks, t.hooks[1].from:match([[x/h.lua:1$]])")),
                "\r\n2\tx/h.lua:1\r\n",
            ),
        ],
        0,
    ),
    // A segment that fails is timed too.
    (
        "psh.prompt { left = function() os.execute('sleep 0.08') error('broken') end }",
        &[
            ("", "config.lua:1: broken\r\n"),
            ("", "psh: segment left 1 from "),
            (timings!("t.segments[1].segment, t.segments[1].count"), "\r\nleft 1\t1\r\n"),
        ],
        0,
    ),
    // A lazy plugin appears after its trigger, and its hook has its name.
    (
        plugin!(
            "return { name = 'd', lazy = { commands = { 'hi' } } }",
            "psh.command('hi', function() end)\npsh.hook('prompt', function() end)",
            "psh.plugin('~/d')"
        ),
        &[
            ("", "$ "),
            (timings!("#t.plugins, #t.hooks"), "\r\n0\t0\r\n"),
            ("hi\r", "$ "),
            (
                timings!(
                    "t.plugins[1].plugin, t.plugins[1].trigger, t.plugins[1].at_ms > 0, t.hooks[1].from"
                ),
                "\r\nd\tcommand hi\ttrue\tplugin d:2\r\n",
            ),
        ],
        0,
    ),
];

#[test]
fn timings_rows() {
    WARN_SLOW.set(true);
    run_lua_rows(TIMINGS_ROWS);
    let script = "timings; echo $?";
    check_rows(&[], &[(script, "1\n", 0, "timings: only in an interactive shell")]);
}

/// A `cd` hook that gives `argv` to `psh.async`, with a function that runs `body`.
macro_rules! on_cd {
    ($argv:literal, $body:literal) => {
        concat!(
            "psh.hook('cd', function() psh.async({'sh', '-c', [[",
            $argv,
            "]]}, function(out, code, err) ",
            $body,
            " end) end)"
        )
    };
}

/// A `cd` hook that does not end by itself, after `$before`.
macro_rules! stuck {
    ($before:literal, $body:literal) => {
        concat!($before, "\npsh.hook('cd', function() ", $body, " psh.var.R = 'no' end)")
    };
}

/// A `cd` hook whose command ignores SIGTERM and writes its process ID to `p`.
macro_rules! ignores_term {
    () => {
        on_cd!("trap '' TERM; echo $$ >p; exec sleep 30", "psh.var.R = 'no'")
    };
}

/// The command of `ignores_term` is gone after `$wait`, in the same line.
macro_rules! outlives {
    ($before:literal, $wait:literal) => {
        [
            ("", "$ "),
            (concat!($before, "cd .\r"), "$ "),
            (
                concat!($wait, "; kill -s 0 $(cat p) 2>/dev/null || echo $((1+1))gone\r"),
                "took over 1 s: ended",
            ),
            ("", "2gone"),
        ]
    };
}

/// A stopped hook says so, and the line goes on.
const STOPPED: &[(&str, &str)] = &[
    ("", "$ "),
    ("cd .; echo r$R.\r", "the cd hook of "),
    ("", "took over 1 s: stopped"),
    ("", "r.\r\n"),
];

/// The rows of `psh.async` and of the time limit of hooks.
const ASYNC_ROWS: &[Row] = &[
    // The prompt comes at once; the function runs later, with no key.
    (
        on_cd!("sleep 0.3; echo x; echo E >&2; exit 3", "psh.var.R = out io.write('D', code, err)"),
        &[("", "$ "), ("cd .\r", "$ "), ("", "D3E"), ("echo $R.\r", "\r\nx .\r\n")],
        0,
    ),
    // A command waits for it; two fast calls of one place run one command.
    (
        on_cd!("sleep 0.3; echo . >>ran; echo x", "N = (N or 0) + 1 psh.var.R = N .. out"),
        &[
            ("", "$ "),
            ("cd .; cd .\r", "$ "),
            ("echo $R; wc -l <ran\r", "\r\n1x\r\n1\r\n"),
            ("timings | grep -c 'async .*config.lua:1'\r", "\r\n1\r\n"),
        ],
        0,
    ),
    (
        on_cd!("exec sleep 5", "psh.var.R = 'no'"),
        &[
            ("", "$ "),
            ("cd .\r", "$ "),
            ("echo r$R.\r", "config.lua:1 took over 1 s: ended"),
            ("", "r.\r\n"),
        ],
        0,
    ),
    // The prompt of `psh.prompt` stays.
    (
        concat!(
            "psh.prompt { left = 'P> ' }\n",
            on_cd!("head -c 70000 /dev/zero", "psh.var.R = 'no'")
        ),
        &[
            ("", "P> "),
            ("cd .\r", "P> "),
            ("", "config.lua:2: more than 64 KiB of output"),
            ("", "P> "),
        ],
        0,
    ),
    // Output that does not stop does not hold a command past the limit.
    (
        on_cd!("while :; do echo; sleep 0.01; done", "psh.var.R = 'no'"),
        &[("", "$ "), ("cd .\r", "$ "), ("echo r$R.\r", "took over 1 s: ended"), ("", "r.\r\n")],
        0,
    ),
    // A function that sets a variable starts the async segments again.
    (
        "psh.env.R = 'a'\n\
         psh.prompt { left = { { async = { 'sh', '-c', 'echo $R' },\n\
         render = function(out) return '[' .. out:sub(1, 1) .. ']' end }, '> ' } }\n\
         psh.hook('cd', function() psh.async({'sleep', '0.1'}, function() psh.env.R = 'b' end) end)",
        &[("", "[a]> "), ("cd .\r", "[a]> "), ("", "[b]> ")],
        0,
    ),
    // Only an interactive shell, a list of strings, and a function.
    (
        "",
        &[
            ("(lua \"psh.async({'true'}, print)\")\r", "only in an interactive shell"),
            ("lua 'psh.async({}, print)'\r", "a list of strings expected"),
            ("lua 'psh.async({\"true\"})'\r", "a function expected"),
        ],
        1,
    ),
    // A slow direnv does not block the prompt; its variables are set before the next command.
    (
        "os.execute('mkdir bin; printf \"#!/bin/sh\\nsleep 0.3; echo LOADED >&2; cat d.json\\n\" >bin/direnv; chmod +x bin/direnv')\n\
         io.open('d.json', 'w'):write('{\"FOO\":\"bar\"}'):close()\n\
         psh.env.PATH = psh.var.HOME .. '/bin:' .. psh.env.PATH psh.use('direnv')",
        &[("", "$ "), ("", "LOADED"), ("echo $FOO.\r", "\r\nbar.\r\n")],
        0,
    ),
];

/// The process whose ID is in `p` is gone.
const GONE: (&str, &str) =
    ("x=$(cat p); until ! kill -s 0 $x; do :; done 2>/dev/null; echo $((1+1))gone\r", "2gone");

/// The rows of the time limit of hooks; each takes 1 s or more.
const LIMIT_ROWS: &[Row] = &[
    // The limit stops Lua code, and shell code and programs of `psh.run`. A trap of INT does not run.
    (stuck!("", "while true do end"), STOPPED, 0),
    (stuck!("psh.run('trap \"echo TRAP\" INT')", "psh.run('sleep 5')"), STOPPED, 0),
    (stuck!("", "psh.run('while :; do :; done')"), STOPPED, 0),
    (stuck!("", "psh.run('x=$(sleep 5; echo)')"), STOPPED, 0),
    (stuck!("psh.run('set +m')", "psh.run('sleep 5 | cat')"), STOPPED, 0),
    // 3 stops turn the hook off.
    (
        stuck!("", "while true do end"),
        &[
            ("", "$ "),
            ("cd .\r", "stopped"),
            ("cd .\r", "stopped"),
            ("cd .\r", "the cd hook failed 3 times: turned off"),
        ],
        0,
    ),
    // A trap of ALRM that a hook sets works, also one that ignores it for a program of the hook.
    (
        "psh.hook('cd', function() psh.run(\"trap 'echo RANG' ALRM\") end)",
        &[("", "$ "), ("cd .\r", "$ "), ("kill -s ALRM $$\r", "\r\nRANG\r\n")],
        0,
    ),
    (
        "psh.hook('cd', function() psh.run([[trap '' ALRM; sh -c 'kill -s ALRM $$; echo lived' >/dev/tty]]) end)",
        &[("", "$ "), ("cd .\r", "lived")],
        0,
    ),
    // The stop reaches what a command substitution starts, and a program that stopped itself.
    (
        stuck!("", "psh.run([[x=$(sh -c 'echo $$ >p; exec sleep 30'; :)]])"),
        &[("", "$ "), ("cd .; echo r$R.\r", "took over 1 s: stopped"), ("", "r.\r\n"), GONE],
        0,
    ),
    (stuck!("psh.run('set +m')", "psh.run([[sh -c 'kill -s STOP $$; sleep 30']])"), STOPPED, 0),
    // The built-ins that wait, a call of a helper and the output of a completion.
    (stuck!("", "psh.run('read x </dev/tty')"), STOPPED, 0),
    (stuck!("", "psh.run('sleep 30 & wait')"), STOPPED, 0),
    (stuck!("", "psh.spawn({'sleep', '30'}):call('m')"), STOPPED, 0),
    ("psh.hook('cd', function() psh.args.from('sleep 30')() end)", STOPPED, 0),
    // A process outside the group holds the pipe: the read ends 1 s after the time of the hook. The
    // time that psh gives, 2000 to 2999 ms, shows it: what that process writes can come late.
    (
        "psh.opt.timings_warn = true psh.hook('cd', function() psh.run([[x=$($PSH -c 'set -m; sleep 5 & :')]]) end)",
        &[("", "$ "), ("cd .\r", "took over 1 s: stopped"), ("", " took 2")],
        0,
    ),
    // With no job control, Ctrl-C still reaches the program of a hook.
    (
        stuck!("psh.run('set +m')", "psh.run([[sh -c 'echo up >/dev/tty; exec sleep 30']])"),
        &[("", "$ "), ("cd .\r", "up"), ("\x03", "interrupted"), ("echo r$R.\r", "r.\r\n")],
        0,
    ),
    // The whole group gets `SIGINT` at the end of the time, and a moment before `SIGKILL`.
    (
        "io.open('t', 'w'):write(\"trap 'sleep 0.05; echo cleaned >/dev/tty; exit' INT; sleep 30\"):close()\n\
         psh.hook('cd', function() psh.run([[sh -c 'sh t; :']]) end)",
        &[("", "$ "), ("cd .\r", "cleaned")],
        0,
    ),
    // `SIGKILL` reaches the whole group.
    (
        "io.open('k', 'w'):write('echo $$ >p; exec sleep 30'):close()\n\
         psh.hook('cd', function() psh.run([[sh -c \"trap '' INT; sh k; :\"]]) end)",
        &[("", "$ "), ("cd .\r", "took over 1 s: stopped"), GONE],
        0,
    ),
    // Also when the leader ends on `SIGINT` and a process of the group ignores it.
    (
        stuck!("", "psh.run([[sh -c 'sleep 30 & echo $! >p; wait']])"),
        &[("", "$ "), ("cd .\r", "took over 1 s: stopped"), GONE],
        0,
    ),
    (
        stuck!("psh.run('set +m')", "psh.run([[sh -c 'sleep 30 & echo $! >p; wait']])"),
        &[("", "$ "), ("cd .\r", "took over 1 s: stopped"), GONE],
        0,
    ),
    // That process has the same moment before `SIGKILL`.
    (
        stuck!("", "psh.run([[sh -c '(sleep 1.05; echo cleaned >/dev/tty) & wait']])"),
        &[("", "$ "), ("cd .\r", "cleaned")],
        0,
    ),
    // The trap of `CHLD` of the shell stays after a wait in a hook.
    (
        "psh.run([[trap 'echo $((1+1))chld >/dev/tty' CHLD]]) psh.hook('cd', function() psh.run('sleep 0.1') end)",
        &[("", "$ "), ("cd .\r", "$ "), ("sleep 0.01\r", "2chld")],
        0,
    ),
    // A script with no `#!` that replaces the shell has no limit.
    (
        "io.open('s', 'w'):write('sleep 1.3; echo alive >/dev/tty\\n'):close() os.execute('chmod +x s')\n\
         psh.hook('cd', function() psh.run('exec ./s') end)",
        &[("", "$ "), ("cd .\r", "alive")],
        0,
    ),
    // A command of `psh.async` that ignores SIGTERM gets SIGKILL while a command runs.
    (ignores_term!(), &outlives!("", "sleep 1"), 0),
    (ignores_term!(), &outlives!("set +m; ", "sleep 1"), 0),
    (ignores_term!(), &outlives!("", "x=$(sleep 1)"), 0),
];

#[test]
fn async_rows() {
    at_once(ASYNC_ROWS, run_lua_rows);
}

/// Races: the place where psh pauses so that one happens, the config and the steps.
const PAUSE_ROWS: &[(&str, &str, Steps)] = &[
    // A command ended as it starts, before it has its own signal actions, ends, also with a trap.
    // Each empties the file first: one that wrote before the next call came does not count.
    (
        "fork",
        "psh.hook('cd', function() for _ = 1, 3 do\n\
         psh.async({'sh', '-c', '>ran; sleep 0.2; echo . >>ran'}, function() end) psh.run('trap : TERM') end end)",
        &[("", "$ "), ("cd .\r", "$ "), ("sleep 0.3; echo $(wc -l <ran)x\r", "\r\n1x\r\n")],
    ),
    // A program that ends just before the wait for it sleeps ends that sleep.
    (
        "wait",
        "psh.hook('cd', function() psh.run('sleep 0.05; echo $((1+1))ran >/dev/tty') end)",
        &[("", "$ "), ("cd .\r", "2ran")],
    ),
];

/// At the prompt a failed fork ends the line only, and so does a Ctrl-C in the wait for a process.
#[test]
fn a_failed_fork_at_the_prompt() {
    // The second command joins the group of the first one, which ended.
    const JOINS: &str =
        "env true | { read -r _ _ _ _ g _ </proc/self/stat; [ $g = $$ ]; echo g$?; }\r";
    const LINE: (&str, &str) = ("echo n$((1+1))\r", "\nn2\r\n");
    let steps: Steps = &[
        ("", "$ "),
        (
            "env true; echo n$((1+1))\r",
            "\r\npsh: line 1: fork: Resource temporarily unavailable\r\n$ ",
        ),
        ("echo $?\r", "\r\n254\r\n"),
    ];
    run_lua_row(("", steps, 0), &[("PSH_TEST_FORK_FAILS", "1-11")], &[]);
    // The first fork is the substitution, whose signal is there when the second one fails.
    let interrupted: Steps = &[
        ("", "$ "),
        ("env true $(kill -s INT $$); echo n$((1+1))\r", "C\r\n$ "),
        ("echo $?\r", "\r\n130\r\n"),
    ];
    run_lua_row(("", interrupted, 0), &[("PSH_TEST_FORK_FAILS", "2-9")], &[]);
    // With no process at all the shell lives, and each prompt waits once.
    let hook = "psh.hook('prompt', function() psh.run('echo a | cat') end)";
    let segment = "psh.prompt { left = { { render = tostring, async = { 'true' } }, '$ ' } }";
    let complete = "psh.run(\"complete -C 'echo aaa' foo\")";
    let rows: [(_, Steps, _); 4] = [
        ("", &[("", "$ "), (JOINS, "\ng1\r\n")], "2-7"),
        (hook, &[("", "over 1 s: stopped\r\n"), LINE], "1-999"),
        (segment, &[("", "unavailable\r\n"), LINE], "1-999"),
        (complete, &[("foo \t", "foo "), ("\x15:\r", "$ "), LINE], "1-999"),
    ];
    for (config, keys, fails) in rows {
        run_lua_row((config, keys, 0), &[("PSH_TEST_FORK_FAILS", fails)], &[]);
    }
}

/// A shell that has no memory while its editor reads puts the mode of the terminal back.
#[test]
fn no_memory_at_the_prompt() {
    let grow = "psh.complete('echo', { args = function() return { ('x'):rep(2^30) } end })";
    let steps: Steps = &[
        ("", "$ "),
        (
            "sh -c '\"$PSH\" --rlimit as=300000000; echo $?; stty -a | tr \" \" \"\\n\" | grep -x -e .*icanon -e .*echo'\r",
            "$ ",
        ),
        ("echo \t", "psh: out of memory\r\n2\r\nicanon\r\necho\r\n"),
    ];
    run_lua_row((grow, steps, 0), &[], &[]);
}

/// The rows run at the same time: one after the other, they pass the time limit of a test.
#[test]
fn hook_limit_rows() {
    std::thread::scope(|scope| {
        for row in LIMIT_ROWS {
            scope.spawn(|| run_lua_rows(std::slice::from_ref(row)));
        }
        for &(place, config, steps) in PAUSE_ROWS {
            scope.spawn(move || run_lua_row((config, steps, 0), &[("PSH_TEST_PAUSE", place)], &[]));
        }
    });
}

/// Ctrl-C ends a command also in the moments in which it starts: before the fork, before the child has its own signal
/// actions, before its group has the terminal, and between the stages of a pipeline (the second pause). The shell stands
/// still there for 200 ms.
#[test]
fn ctrl_c_while_a_command_starts() {
    let stopped = "sh -c 'echo $((1+1))go; exec sleep 30'\r";
    let commands = [
        "sleep 30",
        "sleep 30 | sleep 30",
        "(sleep 30; :)",
        "x=$(sleep 30)",
        "x=$(sleep 30; :)",
        "set +m; sleep 30",
        "trap : INT; sleep 30",
        "fg",
    ];
    let places = [("spawn", 100), ("spawn", 300), ("fork", 100), ("terminal", 100)];
    std::thread::scope(|scope| {
        for ((place, moment), command) in places.iter().flat_map(|p| commands.map(|c| (p, c))) {
            scope.spawn(move || {
                eprintln!("row: {place} {moment} {command}");
                let dir = TempDir::new();
                let mut pty = Pty::start_as(&dir, PSH, &[("PSH_TEST_PAUSE", place)]);
                pty.expect("$ ");
                if command == "fg" {
                    type_(&mut pty, stopped, "2go");
                    type_(&mut pty, "\x1a", "$ ");
                }
                type_(&mut pty, &format!("echo $((1+1))up; {command}\r"), "2up");
                std::thread::sleep(std::time::Duration::from_millis(*moment));
                type_(&mut pty, "\x03", "$ ");
                type_(&mut pty, "echo n$((1+1))\r", "\r\nn2\r\n$ ");
            });
        }
    });
}

/// The unchanged output of `zoxide init` and `direnv hook` for the shell `$shell`, with fake programs that they run.
macro_rules! hook_tools {
    ($shell:literal) => {
        concat!(
            "psh.run([[mkdir proj bin; >proj/.envrc; cat >bin/zoxide <<'E'\n#!/bin/sh\n",
            "case $1 in add) echo \"$3\" >>~/db ;; query) grep \"$5\" ~/db ;; esac\nE\n",
            "cat >bin/direnv <<'E'\n#!/bin/sh\n",
            "[ -e .envrc ] && echo 'export FOO=bar;' || echo 'unset FOO;'\nE\n",
            "chmod +x bin/*; PATH=$HOME/bin:$PATH]])\n",
            "io.open('z', 'w'):write([==[",
            include_str!(concat!("../../../tests/compat/fixtures/hooks/zoxide.", $shell)),
            "]==]):close() io.open('d', 'w'):write([==[",
            include_str!(concat!("../../../tests/compat/fixtures/hooks/direnv.", $shell)),
            "]==]):close() psh.run('eval \"$(cat z)\"; eval \"$(cat d)\"')"
        )
    };
}

/// direnv loads and unloads the variable of a folder; zoxide records the folders and `z` goes to one.
const TOOL_STEPS: Steps = &[
    ("", "$ "),
    ("cd proj\r", "$ "),
    ("echo v$FOO; cd ..\r", "\r\nvbar\r\n$ "),
    ("echo v$FOO; z proj; pwd; cat ~/db\r", "\r\nv\r\n"),
    ("", "/proj\r\n"),
    ("", "/proj\r\n"),
];

/// The rows of the hooks of bash and zsh: `PROMPT_COMMAND`, `precmd`, `preexec` and `chpwd`.
const SHELL_HOOK_ROWS: &[Row] = &[
    // The items in order, then the function, then the array; a name with no function is passed over. Each
    // hook sees the `$?` of the user, and so does the next command. `PS2` runs none. No history.
    (
        "psh.hook('prompt', function() print('lua') end)\n\
         psh.run([[p() { echo \"p$?\"; return 5; }; precmd() { echo \"c$?\"; false; }; f() { echo \"f$?\"; }\n\
         PROMPT_COMMAND=(p 'echo \"q$?\"'); precmd_functions=(nosuch f)]])",
        &[
            ("", "lua\r\np0\r\nq0\r\nc0\r\nf0\r\n$ "),
            ("(exit 3)\r", "\r\nlua\r\np3\r\nq3\r\nc3\r\nf3\r\n$ "),
            ("echo s$?\r", "\r\ns3\r\nlua\r\np0\r\nq0\r\nc0\r\nf0\r\n$ "),
            ("if true\r", "\r\n> "),
            ("then PROMPT_COMMAND='echo one'; fi\r", "lua\r\none\r\nq0\r\nc0\r\nf0\r\n$ "),
            ("fc -ln | grep -c -e echo.*q -e nosuch\r", "\r\n0\r\n"),
        ],
        1,
    ),
    // `preexec` gets the line as typed, not at an empty one, and sees the `$?` of the last command.
    (
        "psh.run([[alias hi='echo HI'; preexec() { echo \"[$1]$?\"; false; }; g() { echo \"g:$1\"; }\n\
         preexec_functions=(g)]]) psh.hook('pre_exec', function() print('lua') end)",
        &[
            ("", "$ "),
            ("(exit 4)\r", "\r\nlua\r\n[(exit 4)]0\r\ng:(exit 4)\r\n$ "),
            ("\r", "\r\n$ "),
            ("hi $?;  :\r", "\r\nlua\r\n[hi $?;  :]4\r\ng:hi $?;  :\r\nHI 4\r\n$ "),
        ],
        0,
    ),
    // `chpwd` runs for each way to change the folder, also in a function; not for `cd -q`, and a `cd` in it runs
    // none.
    (
        "psh.run([[mkdir a b; setopt autocd; cd a; cd ..; chpwd() { echo \"w${PWD##*/}$?\"; cd .; cd ../b; }\n\
         k() { echo \"k${OLDPWD##*/}\"; false; }; chpwd_functions=(k)]])\n\
         psh.hook('cd', function() print('lua') end)",
        &[
            ("", "$ "),
            ("cd a && echo ok$?\r", "\r\nlua\r\nwa0\r\nlua\r\nlua\r\nka\r\nok0\r\n$ "),
            ("cd -q ../a; echo $((1+1))q\r", "\r\nlua\r\n2q\r\n$ "),
            (
                "chpwd() { echo \"w${PWD##*/}\"; }; f() { cd ..; }; f; pushd b >&2; popd >&2; ./a\r",
                "wpsh-test",
            ),
            ("", "\r\nwb\r\n"),
            ("", "\r\nwpsh-test"),
            ("", "\r\nwa\r\n"),
        ],
        0,
    ),
    // As in zsh, also for the same folder.
    (
        "psh.run([[chpwd() { echo \"w$PWD$?\"; }]])",
        &[("", "$ "), ("cd /; cd /; cd .\r", "\r\nw/0\r\nw/0\r\nw/0\r\n$ ")],
        0,
    ),
    // As in zsh, also in a subshell and in a command substitution; the other hooks do not.
    (
        "psh.run([[chpwd() { echo \"w$PWD$?\"; }; precmd() { echo \"p$PWD\"; }; cd /]])",
        &[
            ("", "p/\r\n$ "),
            ("(cd /dev); x=$(cd /dev); echo \"x$x\"\r", "\r\nw/dev0\r\nxw/dev0\r\np/\r\n$ "),
        ],
        0,
    ),
    // No error of a hook ends the shell or stops the next hook: a syntax error (one line for each prompt), `set -u`,
    // `set -e`, `return`, recursion.
    (
        "psh.run([[r() { r; }; precmd() { echo $NOPE; }; k() { false; echo \"k$?\"; }; precmd_functions=(r k)\n\
         PROMPT_COMMAND=('echo (' 'return 3'); set -eu]])",
        &[
            ("", "psh: PROMPT_COMMAND: line 1: syntax error: "),
            ("", "\r\npsh: line 1: NOPE: parameter not set\r\n"),
            ("", "psh: line 1: r: recursion too deep\r\nk1\r\n$ "),
            ("echo s$?\r", "\r\ns0\r\npsh: PROMPT_COMMAND: line 1: syntax error: "),
            ("", "\r\nk1\r\n$ "),
        ],
        0,
    ),
    // Posix mode runs none. `history` is the only option that is on for being at the prompt.
    (
        "psh.run([[precmd() { echo up; }]])",
        &[
            ("[[ -o noglob ]] || echo n$((1+1))\r", "\r\nn2\r\nup\r\n$ "),
            ("set -o posix; echo n$((1+2))\r", "\r\nn3\r\n$ "),
        ],
        0,
    ),
    // `exit` in a hook ends the shell.
    ("", &[("", "$ "), ("PROMPT_COMMAND='exit 7'\r", "\r\n")], 7),
    ("", &[("", "$ "), ("chpwd() { exit 8; }; cd /; echo no\r", "\r\n")], 8),
    // Ctrl-C ends the hook, and the prompt comes; before a command, the command does not run.
    (
        "",
        &[
            ("", "$ "),
            (
                "precmd() { echo $((1+1))up; sleep 30; echo no; }; k() { echo no; }; precmd_functions=(k)\r",
                "2up",
            ),
            ("\x03", "\r\n$ "),
            ("unset -f precmd k; preexec() { echo $((1+1))pre; while :; do :; done; }\r", "\r\n$ "),
            ("echo n$((1+1))o\r", "2pre"),
            ("\x03", "^C$ "),
        ],
        130,
    ),
    // No limit of 1 s, and a row in `timings` for each hook.
    (
        "psh.run([[k() { sleep 1.2; echo \"k$((1+1))\"; }; precmd_functions=(k); PROMPT_COMMAND=(: :)]])",
        &[
            ("", "k2\r\n$ "),
            (
                "unset precmd_functions; timings | grep -e PROMPT_C -e ' k$' | cut -c 21-\r",
                "1  precmd        k\r\n",
            ),
            ("", "1  PROMPT_COMMAND  item 1\r\n"),
        ],
        0,
    ),
    // The init text of the tools, as they print it, with small fake programs.
    (hook_tools!("bash"), TOOL_STEPS, 0),
    (hook_tools!("zsh"), TOOL_STEPS, 0),
];

#[test]
fn shell_hook_rows() {
    at_once(SHELL_HOOK_ROWS, run_lua_rows);
    // The environment starts no code at the prompt; a script keeps its variables and runs no hook.
    let envs = [("PROMPT_COMMAND", "echo BAD"), ("precmd_functions", "k")];
    let config = "psh.run('k() { echo BAD; }')";
    let steps: Steps =
        &[("", "$ "), ("echo \"<$PROMPT_COMMAND$precmd_functions>\"\r", "\r\n<>\r\n$ ")];
    run_lua_row((config, steps, 0), &envs, &[]);
    let script = "chpwd() { echo BAD; }; precmd() { echo BAD; }; preexec() { echo BAD; }; PROMPT_COMMAND=precmd
        cd /; (cd /dev); echo $PROMPT_COMMAND";
    check_rows(&[], &[(script, "precmd\n", 0, "")]);
    check_rows(&["-i"], &[(script, "precmd\n", 0, "")]);
}

/// The rows of `psh.plugin` with a folder path.
const PLUGIN_ROWS: &[Row] = &[
    // It loads once, after `config.lua`, also with an error in that; `require` finds its modules.
    (
        plugin!(
            "return { name = 'd' }",
            "N = (N or 0) + 1; psh.var.R = N .. LATE .. require('d.m').x return { y = 7 }",
            "psh.run([[echo 'return { x = 41 }' >d/lua/d/m.lua]])\n\
             psh.plugin('~/d'); psh.plugin(psh.var.HOME .. '/d'); LATE = 'late'; error('boom')"
        ),
        &[
            ("", ": boom\r\n$ "),
            ("echo $R; lua 'print(N, require(\"d\").y)'\r", "\r\n1late41\r\n1\t7\r\n"),
            ("plugin list\r", "\r\nd local ~/d\r\n"),
        ],
        0,
    ),
    // `./` is the folder of `config.lua`.
    (
        "psh.run([[cd config/pumice && mkdir -p e/lua/e && echo 'return { name = \"e\" }' >e/plugin.lua\n\
         echo 'psh.var.R = \"rel\"' >e/lua/e/init.lua; cd]])\n\
         psh.plugin('./e')",
        &[("", "$ "), ("echo $R\r", "\r\nrel\r\n")],
        0,
    ),
    // A command of `lazy` loads the plugin and gets the operands; nothing loads before.
    (
        plugin!(
            "return { name = 'd', lazy = { commands = { 'hi', 'no' } } }",
            "psh.var.R = 'loaded'; psh.command('hi', function(a) print('hi', #a, a[2]) return 3 end)",
            "psh.plugin('~/d')"
        ),
        &[
            ("", "$ "),
            ("echo r$R.; hi a 'b c'; echo $?$R; hi\r", "\r\nr.\r\nhi\t2\tb c\r\n3loaded\r\nhi\t0"),
            ("no; echo s$?\r", "psh: no: plugin d has no command no\r\ns1\r\n"),
        ],
        0,
    ),
    // A command of the user stays.
    (
        plugin!(
            "return { name = 'd', lazy = { commands = { 'hi' } } }",
            "error('no')",
            "psh.command('hi', function() print('mine') end); psh.plugin('~/d')"
        ),
        &[("", "$ "), ("hi\r", "\r\nmine\r\n")],
        0,
    ),
    // A completion of `lazy` loads it, and then its spec is there, also after a first lookup.
    (
        plugin!(
            "return { name = 'd', lazy = { completions = { 'make' } } }",
            "psh.var.R = 'loaded'",
            "psh.run([[echo 'return { files = false, args = { \"zap\" } }' >d/completions/echo.lua\n\
             cp d/completions/echo.lua d/completions/make.lua]])\n\
             psh.plugin('~/d')"
        ),
        &[
            ("", "$ "),
            ("echo z\t$R.\r", "\r\nz.\r\n"),
            ("make z\t", "make zap"),
            ("\x15echo z\t $R.\r", "\r\nzap loaded.\r\n"),
        ],
        0,
    ),
    // `psh.complete` of the user wins; a spec with an error shows its place.
    (
        plugin!(
            "return { name = 'd' }",
            "",
            "psh.run([[echo 'return { files = false, args = { \"zap\" } }' >d/completions/echo.lua\n\
             echo 'return = 1' >d/completions/ls.lua]])\n\
             psh.complete('echo', { files = false, args = { 'zoo' } }); psh.plugin('~/d')"
        ),
        &[
            ("", "$ "),
            ("echo z\t", "echo zoo"),
            ("\x15ls \t", "ls.lua:1: unexpected symbol"),
            ("\x15", "$ "),
        ],
        0,
    ),
    // An event of `lazy` loads it before the hooks of that event, which then see the event too.
    (
        plugin!(
            "return { name = 'd', lazy = { events = { 'cd' } } }",
            "io.write('L') psh.hook('cd', function() io.write('D\\n') end)",
            "psh.hook('cd', function() io.write('U') end); psh.plugin('~/d')"
        ),
        &[
            ("", "$ "),
            ("echo no\r", "\r\nno\r\n$ "),
            ("cd /\r", "LUD\r\n$ "),
            ("cd /\r", "C\r\nUD\r\n"),
        ],
        0,
    ),
    // An error names the plugin and the file, and the shell goes on; a missing program is a warning.
    (
        plugin!(
            "return { name = 'd', requires = { 'cat', 'nope-x', 'nope-y' } }",
            "\nerror('boom')",
            "psh.plugin('~/d')"
        ),
        &[
            ("", "psh: plugin d: not found: nope-x nope-y\r\npsh: plugin d: "),
            ("", "d/lua/d/init.lua:2: boom\r\n$ "),
            ("echo o''k\r", "\r\nok\r\n"),
        ],
        0,
    ),
    (
        plugin!("return { name = 'd' }", "error({})", "psh.plugin('~/d')"),
        &[("", "psh: plugin d: "), ("", "/d/lua/d/init.lua: table: "), ("", "$ ")],
        0,
    ),
    (
        "psh.run('mkdir d; echo \"return { name = [[d]] }\" >d/plugin.lua'); psh.plugin('~/d')",
        &[("", "psh: plugin d: "), ("", "cannot open "), ("", "\r\n$ ")],
        0,
    ),
    // A manifest has no access to `psh` or to a library, and is text.
    (
        plugin!(
            "return { name = psh and 'a' or os and 'b' or 'd' }",
            "psh.var.R = 'ok'",
            "psh.plugin('~/d')"
        ),
        &[("", "$ "), ("echo r$R\r", "\r\nrok\r\n")],
        0,
    ),
    (
        plugin!("return { name = 'd', lazy = { events = { 'nope' } } }", "", "psh.plugin('~/d')"),
        &[("", "psh: plugin d: nope: no such event\r\n$ ")],
        0,
    ),
    (
        plugin!("return { name = 'd', psh = '99.0' }", "", "psh.plugin('~/d')"),
        &[("", "psh: plugin ~/d: "), ("", "plugin.lua: d needs psh 99.0\r\n$ ")],
        0,
    ),
    (
        plugin!("return { name = 'd', psh = '0.1' }", "psh.var.R = 'ok'", "psh.plugin('~/d')"),
        &[("", "$ "), ("echo r$R\r", "\r\nrok\r\n")],
        0,
    ),
    // A plugin that fails leaves nothing behind: no command, no module folder, no spec. It has no command
    // when Ctrl-C ends it, too.
    (
        plugin!(
            "return { name = 'd', lazy = { commands = { 'hi' } } }",
            "for _, n in ipairs { 'hi', 'part' } do psh.command(n, function() print('half') end) end\nerror('boom')",
            "psh.run([[echo 'return { files = false, args = { \"zap\" } }' >d/completions/echo.lua]])\n\
             psh.plugin('~/d')"
        ),
        &[
            ("", "$ "),
            ("hi; echo s$?\r", "d/init.lua:2: boom\r\ns1\r\n$ "),
            ("hi; echo s$?\r", "\r\npsh: plugin d did not load\r\ns1\r\n$ "),
            ("part 2>f; echo s$?; lua 'print(package.path)'\r", "\r\ns127\r\n\r\n$ "),
            ("echo z\t.\r", "\r\nz.\r\n"),
        ],
        0,
    ),
    (
        plugin!(
            "return { name = 'd', lazy = { commands = { 'hi' } } }",
            "psh.command('hi', function() print('half') end)\nio.write('go')\nwhile true do end",
            "psh.plugin('~/d')"
        ),
        &[
            ("", "$ "),
            ("hi\r", "go"),
            ("\x03", "interrupted\r\n$ "),
            ("lua 'psh.command(\"x\", function() print(2 + 3) end)'; x\r", "\r\n5\r\n$ "),
            ("hi; echo s$?\r", "\r\npsh: plugin d did not load\r\ns1\r\n$ "),
        ],
        0,
    ),
    // Its code runs once, also with a `require` of its own name in it.
    (
        plugin!(
            "return { name = 'd' }",
            "N = (N or 0) + 1; if N < 9 then require('d') end; psh.var.R = N; return { y = 7 }",
            "psh.plugin('~/d')"
        ),
        &[("", "$ "), ("echo r$R; lua 'print(require(\"d\").y)'\r", "\r\nr1\r\n7\r\n")],
        0,
    ),
    // A lazy command can not be a built-in, which comes first.
    (
        plugin!(
            "return { name = 'd', lazy = { commands = { 'ok', 'cd' } } }",
            "",
            "psh.plugin('~/d')"
        ),
        &[
            ("", "psh: plugin ~/d: plugin.lua: cd is a built-in\r\n$ "),
            ("ok 2>f; echo s$?\r", "\r\ns127\r\n"),
        ],
        0,
    ),
    // `require` never reads the current folder, `LUA_PATH` or a C module.
    (
        "psh.run([[echo 'return 1' >evil.lua]])\n\
         psh.var.R = tostring(pcall(require, 'evil')) .. '[' .. package.path .. package.cpath .. ']'",
        &[
            ("", "$ "),
            (
                "echo $R; LUA_PATH=$PWD/?.lua $PSH -ic 'lua \"print(pcall(require, [[evil]]))\"'\r",
                "\r\nfalse[]\r\nfalse\t",
            ),
        ],
        0,
    ),
    // A plugin that is not installed, and a call that is not in `config.lua` or has a bad operand.
    (
        "psh.plugin('github.com/o/nope', { tag = 'v1' })",
        &[
            ("", "psh: plugin nope is not installed: plugin add github.com/o/nope v1\r\n$ "),
            ("lua 'psh.plugin(\"x\")'\r", "psh: lua:1: psh.plugin: only in config.lua\r\n"),
        ],
        1,
    ),
    ("psh.plugin {}", &[("", "config.lua:1: psh.plugin: a source and options expected\r\n$ ")], 0),
];

#[test]
fn plugin_rows() {
    run_lua_rows(PLUGIN_ROWS);
}

/// Plugins from local git repositories. The sandbox of the nix build has no git.
#[test]
fn plugin_git_rows() {
    if Command::new("git").arg("--version").output().is_err() {
        eprintln!("skipped: no git");
        return;
    }
    run_lua_rows(PLUGIN_GIT_ROWS);
}

/// As `plugin_git_rows`.
#[test]
fn plugin_git_update_rows() {
    if Command::new("git").arg("--version").output().is_err() {
        eprintln!("skipped: no git");
        return;
    }
    run_lua_rows(PLUGIN_GIT_UPDATE_ROWS);
}

/// `config.lua` makes the repository `up` (`$U`) of the plugin `d`, with the tag `v1` before the last
/// commit.
macro_rules! repository {
    ($rest:literal) => {
        concat!(
            "psh.run([[U=file://$HOME/up; P=data/pumice/plugins\n\
             cat >.gitconfig <<'EOF'\n[user]\nname = t\nemail = t@example.invalid\n\
             [init]\ndefaultBranch = main\n[advice]\ndetachedHead = false\nEOF\n\
             commit() { echo \"$1\" >up/plugin.lua; echo \"print('v$2')\" >up/lua/d/init.lua; \
             git -C up add .; git -C up commit -qm \"$2\"; }\n\
             same() { [ \"$(plugin list)\" = \"d $(git -C up rev-parse --short=7 \"$1\") $U\" ] && echo same $1; }\n\
             mkdir -p up/lua/d; git init -q up\n\
             commit 'return { name = \"d\" }' 1; git -C up tag -a -m t v1\n\
             commit 'return { name = \"d\" }' 2]])\n",
            $rest
        )
    };
}

const PLUGIN_GIT_ROWS: &[Row] = &[
    // `timings` lists a plugin of a git folder, loaded at the start.
    (
        repository!("psh.run('plugin add $U'); psh.plugin('file://' .. psh.var.HOME .. '/up')"),
        &[("", "v2\r\n$ "), ("timings\r", "\r\nplugins\r\n"), ("", "  d "), ("", "start\r\n")],
        0,
    ),
    // add, list, update and remove, with the lock file. The variables of git do not change the
    // repository.
    (
        repository!(""),
        &[
            ("", "$ "),
            ("plugin add $U; echo s$?\r", "s0\r\n$ "),
            ("cat $P/d/lua/d/init.lua; same main\r", "print('v2')\r\nsame main\r\n$ "),
            (
                "printf '{\\n  \"plugins\": {\\n    \"d\": {\\n      \"commit\": \"%s\",\\n      \"url\": \"%s\"\\n    }\\n  },\\n  \"version\": 1\\n}\\n' $(git -C up rev-parse HEAD) $U | cmp - config/pumice/plugins.lock; echo l$?\r",
                "\r\nl0\r\n$ ",
            ),
            ("plugin add $U; echo s$?\r", "plugin add: d: already installed\r\ns1\r\n$ "),
            (
                "commit 'return { name = \"d\" }' 3; same main; same main~1\r",
                "\r\nsame main~1\r\n$ ",
            ),
            ("GIT_DIR=/x GIT_WORK_TREE=/x plugin update; echo s$?\r", "s0\r\n$ "),
            ("cat $P/d/lua/d/init.lua; same main\r", "print('v3')\r\nsame main\r\n$ "),
            ("plugin update d nope; echo s$?\r", "plugin update: nope: not installed\r\ns1\r\n$ "),
            ("plugin remove d; echo s$?; ls -A $P; plugin list\r", "\r\ns0\r\n$ "),
            ("grep -c commit config/pumice/plugins.lock\r", "\r\n0\r\n$ "),
            // The lock keeps the tag, so an update keeps it too.
            ("plugin add $U v1; same v1^0\r", "\r\nsame v1^0\r\n$ "),
            (
                "plugin update; same v1^0; grep tag config/pumice/plugins.lock\r",
                "same v1^0\r\n      \"tag\": \"v1\",\r\n$ ",
            ),
        ],
        0,
    ),
];

/// The rows of a bad clone, filter, lock file or new version, and the load after an update.
const PLUGIN_GIT_UPDATE_ROWS: &[Row] = &[
    // A filter of the user's git does not run on the files of a clone, nor a helper of `ext::`.
    (
        repository!(
            "psh.run([[git config --global filter.f.smudge 'touch $HOME/ran; cat'\n\
             git config --global filter.f.clean cat; git config --global filter.f.required true; echo '* filter=f' >up/.gitattributes\n\
             commit 'return { name = \"d\" }' 3; rm -f ran; git config --global protocol.ext.allow always]])"
        ),
        &[
            ("", "$ "),
            (
                "plugin add $U; test -e ran; echo r$?; commit 'return { name = \"d\" }' 4; rm -f ran; plugin update; test -e ran; echo r$?; same main\r",
                "r1\r\n",
            ),
            ("", "r1\r\nsame main\r\n$ "),
            ("plugin add 'ext::touch ext'; echo s$?; test -e ext; echo e$?\r", "s1\r\ne1\r\n$ "),
        ],
        0,
    ),
    // With a lock file that can not be written, an update goes back to the old commit.
    (
        repository!(""),
        &[
            ("", "$ "),
            (
                "plugin add $U; commit 'return { name = \"d\" }' 3; ln -s /nope config/pumice/plugins.lock.$$\r",
                "$ ",
            ),
            (
                "plugin update; echo s$?; cat $P/d/lua/d/init.lua; same main~1\r",
                "s1\r\nprint('v2')\r\nsame main~1\r\n$ ",
            ),
        ],
        0,
    ),
    // A new version with a bad manifest or another name is not taken; a bad clone is removed.
    (
        repository!(""),
        &[
            ("", "$ "),
            (
                "plugin add $U; commit 'return { name = \"e\" }' 4; plugin update; echo s$?\r",
                "plugin update: d: the name is now e\r\ns1\r\n$ ",
            ),
            ("commit 'return {}' 5; plugin update; echo s$?\r", "plugin update: d: plugin.lua: "),
            ("", "s1\r\n$ "),
            ("same main~2; cat $P/d/lua/d/init.lua\r", "same main~2\r\nprint('v2')\r\n$ "),
            ("plugin remove d; plugin add $U; echo s$?; ls -A $P\r", "plugin add: plugin.lua: "),
            ("", "s1\r\n$ "),
            ("plugin add $U nope; echo s$?; plugin add $HOME/none; echo t$?; ls -A $P\r", "s1\r\n"),
            ("", "t1\r\n$ "),
        ],
        0,
    ),
    // A lock file that is not one is never written over.
    (
        repository!(
            "psh.run([[echo '{' >config/pumice/plugins.lock]]); psh.plugin('github.com/o/r')"
        ),
        &[
            ("", "pumice/plugins.lock: not a lock file of version 1\r\n$ "),
            (
                "plugin add $U; echo s$?; cat config/pumice/plugins.lock; ls -A $P\r",
                "plugins.lock: not a lock file of version 1\r\ns1\r\n{\r\n",
            ),
        ],
        2,
    ),
    // An installed plugin loads, at its tag after an update; `psh -c` does not load it.
    (
        repository!("psh.run('plugin add $U || :'); psh.plugin(psh.var.U, { tag = 'v1' })"),
        &[
            ("", "v2\r\n$ "),
            ("$PSH -c 'plugin list; echo do''ne' | wc -l\r", "\r\n2\r\n$ "),
            ("plugin update; same v1^0; $PSH -i\r", "same v1^0\r\n"),
            ("", "v1\r\n"),
        ],
        0,
    ),
    // A clone at another commit than the lock does not load, and the line names the fix.
    (
        repository!("psh.run('plugin add $U || :'); psh.plugin(psh.var.U)"),
        &[
            ("", "v2\r\n$ "),
            ("git -C $P/d checkout -q HEAD~1; $PSH -i\r", "\r\npsh: plugin d is at "),
            ("", ", the lock says "),
            ("", ": plugin update d, or git -C "),
            ("", "/plugins/d checkout "),
            ("plugin update d; $PSH -i\r", "v2\r\n"),
        ],
        0,
    ),
    // The home-manager module writes the commit `nix` and a folder with no `.git`, which loads.
    (
        repository!(
            "psh.run([[mkdir -p $P; cp -r up $P/d; rm -rf $P/d/.git\n\
             echo '{\"plugins\":{\"d\":{\"commit\":\"nix\",\"url\":\"nix/d\"}},\"version\":1}' >config/pumice/plugins.lock]])\n\
             psh.plugin('nix/d')"
        ),
        &[("", "v2\r\n$ ")],
        0,
    ),
];

#[test]
fn prompt_rows() {
    run_lua_rows(PROMPT_ROWS);
}

#[test]
fn prompt_command_rows() {
    at_once(PROMPT_COMMAND_ROWS, run_lua_rows);
}

/// A folder with the helper programs of the `psh.spawn` rows. `echo` answers each line with noise and
/// its `params`; `plug` is in the plugin folder. A shell started with `spawn_pty` finds them first.
fn spawn_dir(config: &str) -> TempDir {
    let dir = TempDir::new();
    // `$i` is the id of the line `$l`, `$p` its `params`.
    let scripts = [
        (
            "bin/echo",
            r#"while read l; do i=${l#*\"id\":}; i=${i%%,*}; p=${l#*\"params\":}; p=${p%\}}
               echo '{"id":99,"result":0}'; echo noise; echo "{\"id\":$i,\"result\":$p}"; done"#,
        ),
        (
            "bin/fail",
            r#"while read l; do i=${l#*\"id\":}; i=${i%%,*}
               echo "{\"id\":$i,\"error\":\"boom\"}"; done"#,
        ),
        (
            "bin/big",
            r#"read l; i=${l#*\"id\":}; i=${i%%,*}
               echo "{\"id\":$i,\"result\":18446744073709551615}""#,
        ),
        (
            "bin/sigign",
            // Read with the built-in: a command substitution makes the shell ignore signals for a while.
            r#"read l; i=${l#*\"id\":}; i=${i%%,*}
               while read k v; do test "$k" = SigIgn: && s=$v; done </proc/$$/status
               echo "{\"id\":$i,\"result\":\"$s\"}""#,
        ),
        ("bin/flood", "read l; head -c 17000000 /dev/zero | tr '\\0' x"),
        ("bin/deaf", "echo >>d; exec sleep 30"),
        ("bin/quiet", "echo >>q; cat >/dev/null"),
        ("bin/gone", "exit 0"),
        ("bin/pidgone", "echo $$ >p"),
        ("bin/tree", "sleep 600 & echo $! >child"),
        ("bin/stubborn", "trap '' TERM; echo $$ >>p; for i in $(seq 600); do sleep 0.05; done"),
        ("data/pumice/plugins/plug", "cat >/dev/null"),
    ];
    for (name, body) in scripts {
        fs::create_dir_all(dir.0.join(name).parent().expect("folder")).expect("folder");
        let _path = dir.file(name, format!("#!/bin/sh\n{body}\n").as_bytes(), 0o755);
    }
    config_lua(&dir, "config", config);
    dir
}

fn spawn_pty(dir: &TempDir) -> Pty {
    spawn_pty_on(dir, &std::env::var("PATH").expect("PATH"))
}

/// Like `spawn_pty`, with `rest` after the folders of the test on `PATH`.
fn spawn_pty_on(dir: &TempDir, rest: &str) -> Pty {
    let home = dir.0.display();
    let path = format!("{home}/bin:{home}/data/pumice/plugins:{rest}");
    Pty::start_as(dir, PSH, &[("PATH", &path)])
}

/// The rows of `psh.spawn`: each puts the outcome in `R`, which the step prints.
const SPAWN_ROWS: &[&str] = &[
    // A call gives the result, nested; a line with another id and a line that is no JSON are skipped.
    "local h = psh.spawn { 'echo' }\n\
     local r = h:call('m', { 1, 'a', { b = true, c = 1.5 } }); h:close()\n\
     psh.var.R = r[1] .. r[2] .. tostring(r[3].b) .. r[3].c",
    // An `error` reply is a Lua error with its text.
    "local h = psh.spawn { 'fail' }\n\
     psh.var.R = select(2, pcall(h.call, h, 'm')); h:close()",
    // A helper that ended, a call on a closed handle, a name with `/`, a program of a plugin and a
    // value that is no JSON are errors.
    "local h = psh.spawn { 'gone' }\n\
     local _, ended = pcall(h.call, h, 'm')\n\
     local _, closed = pcall(h.call, h, 'm')\n\
     local _, slash = pcall(psh.spawn, { 'bin/echo' })\n\
     local _, plugin = pcall(psh.spawn, { 'plug' })\n\
     local e = psh.spawn { 'echo' }\n\
     local _, value = pcall(e.call, e, 'm', { f = print }); e:close()\n\
     psh.var.R = table.concat({ ended, closed, slash, plugin, value }, '|')",
    // A sequence goes in the order of its indexes, whatever the order of its keys in the table.
    "local h = psh.spawn { 'echo' }\n\
     local r = h:call('m', { [3] = 'c', [2] = 'b', [1] = 'a' }); h:close()\n\
     psh.var.R = r[1] .. r[2] .. r[3]",
    // A table with integer keys that are not 1..n is no array, and an object needs string keys.
    "local h = psh.spawn { 'echo' }\n\
     psh.var.R = select(2, pcall(h.call, h, 'm', { [0] = 1, [1] = 2, [3] = 3 })); h:close()",
    // A line without an end that is longer than the cap is an error, and so is a whole number that
    // Lua can not hold.
    "local f, b = psh.spawn { 'flood' }, psh.spawn { 'big' }\n\
     local _, long = pcall(f.call, f, 'm')\n\
     local _, big = pcall(b.call, b, 'm')\n\
     psh.var.R = long .. '|' .. big",
    // A script can not name the descriptors of a helper.
    "local h = psh.spawn { 'quiet' }\n\
     psh.var.R = psh.run('for n in 100 101 102 103 104 105 106 107; do echo x >&$n && exit 9; done 2>/dev/null')\n\
     h:close()",
    // A helper has the default signals, also when the shell ignores SIGHUP with `trap` (bit 0).
    "psh.run(\"trap '' HUP\")\n\
     local h = psh.spawn { 'sigign' }\n\
     psh.var.R = (tonumber(h:call('m'), 16) >> 0) & 1; h:close()",
    // A call puts back the action of SIGPIPE that the shell had, here the handler of a `trap` (bit 12).
    "psh.run('trap : PIPE')\n\
     local h = psh.spawn { 'echo' }\n\
     h:call('m'); h:close()\n\
     local out = select(2, psh.run('grep SigCgt /proc/$$/status'))\n\
     psh.var.R = (tonumber(out:match('%x+%s*$'), 16) >> 12) & 1",
    // A helper that ended while its handle is kept is reaped by the next command, not a zombie.
    "local h = psh.spawn { 'pidgone' }\n\
     psh.run('sleep 0.3')\n\
     psh.var.R = select(2, psh.run('read p <p; test -e /proc/$p && printf zombie || printf reaped'))",
    // `close` of a helper that the shell reaped ends the rest of its group.
    "local h = psh.spawn { 'tree' }\n\
     psh.run('sleep 0.3'); h:close()\n\
     psh.var.R = select(2, psh.run('read c <child; sleep 0.2; s=$(cut -d\" \" -f3 /proc/$c/stat 2>/dev/null); case $s in S|R|D) printf alive;; *) printf dead;; esac'))",
];

#[test]
fn spawn_rows() {
    let wants = [
        "1atrue1.5",
        "boom",
        "helper ended|helper closed|no / in the name of the program|plug: from a plugin|a function can not be JSON",
        "abc",
        "a key that is no string can not be JSON",
        "reply too long|18446744073709551615: a number that Lua can not hold",
        "2",
        "0",
        "1",
        "reaped",
        "dead",
    ];
    for (config, want) in SPAWN_ROWS.iter().zip(wants) {
        eprintln!("row: {config:?}");
        let dir = spawn_dir(config);
        let mut pty = spawn_pty(&dir);
        type_(&mut pty, "", "$ ");
        type_(&mut pty, "echo \"$R\"\r", &format!("\r\n{want}\r\n$ "));
        assert_eq!(pty.finish(), 0, "status of {config:?}");
    }
}

/// Fake programs of the integrations: each logs its arguments in `$HOME/<name>.log`.
fn integration_dir(config: &str) -> TempDir {
    let dir = TempDir::new();
    fs::create_dir_all(dir.0.join("zdir")).expect("folder");
    let scripts = [
        (
            "bin/starship",
            r#"echo "$STARSHIP_SHELL" >"$HOME/shell.$$" && mv "$HOME/shell.$$" "$HOME/shell.log"; case "$*" in *--right*) echo "$*" >"$HOME/right.$$" && mv "$HOME/right.$$" "$HOME/right.log"; echo R;; *) echo "S[$*]";; esac"#,
        ),
        (
            "bin/zoxide",
            r#"echo "$*" >>"$HOME/zoxide.log"; test "$1" = query && echo "$HOME/zdir"; exit 0"#,
        ),
        (
            "bin/fzf",
            r#"test -n "$FZF_FAKE_CANCEL" && exit 130
               if test -t 0; then echo "file one"; else head -n 1; fi"#,
        ),
        (
            "bin/direnv",
            r#"if test -f "$HOME/direnv.json"; then echo "direnv: loading" >&2; cat "$HOME/direnv.json"; fi; exit 0"#,
        ),
        (
            "bin/atuin",
            r#"echo "$*" >>"$HOME/atuin.log"
               case "$1" in history) test "$2" = start && echo ID7;; search) echo "echo from-atuin" >&2;; esac; exit 0"#,
        ),
        (
            "bin/mise",
            r#"echo "$*" >>"$HOME/mise.log"; test "$1 $2" = "env --json" && test -f "$HOME/mise.json" && cat "$HOME/mise.json"; exit 0"#,
        ),
        (
            "bin/carapace",
            r#"echo "$*" >>"$HOME/carapace.log"; test -f "$HOME/carapace.json" && cat "$HOME/carapace.json"; exit 0"#,
        ),
        (
            "bin/oh-my-posh",
            r#"echo "$*" >>"$HOME/oh-my-posh.log"; case "$2" in primary) echo O;; esac; exit 0"#,
        ),
        (
            "bin/fnm",
            r#"echo "$*" >>"$HOME/fnm.log"; case "$*" in "env --json") echo "{\"FNM_MULTISHELL_PATH\":\"$HOME/multi\"}";; esac; exit 0"#,
        ),
        ("bin/sudo", r#"echo "sudo $*""#),
        ("bin/ssh", r#"echo "ssh TERM=$TERM $*""#),
        ("bin/pkgfile", r#"case "$3" in pkgthing) echo extra/foo-pkg;; esac; exit 0"#),
        ("bin/nix-locate", r#"case "$*" in *nixy*) echo hello.out;; esac; exit 0"#),
        (
            "bin/mcfly",
            r#"echo "$*" >>"$HOME/mcfly.log"; test "$1" = search && printf 'mode display\ncommand echo from-mcfly\n' >"$3"; exit 0"#,
        ),
        ("bin/tv", r#"echo "$*" >>"$HOME/tv.log"; echo "file one""#),
        ("bin/navi", r#"echo "$*" >>"$HOME/navi.log"; echo "echo from-navi""#),
        (
            "bin/yazi",
            r#"echo "$*" >>"$HOME/yazi.log"; printf '%s' "$HOME/zdir" >"${*##*--cwd-file=}""#,
        ),
        (
            "bin/broot",
            r#"echo "$*" >>"$HOME/broot.log"; test "$1" = --outcmd && printf 'cd %s\n' "$HOME/zdir" >"$2""#,
        ),
    ];
    for (name, body) in scripts {
        fs::create_dir_all(dir.0.join("bin")).expect("folder");
        let _path = dir.file(name, format!("#!/bin/sh\n{body}\n").as_bytes(), 0o755);
    }
    config_lua(&dir, "config", config);
    dir
}

/// The rows of `psh.use`: the config, then the keys to type and the text that the terminal shows.
const INTEGRATION_ROWS: &[(&str, &[(&str, &str)])] = &[
    // starship: the prompt gets the status, the duration in ms, the jobs and the width; the right
    // prompt is the same call with `--right`.
    (
        "psh.use('starship')",
        &[
            ("", "S[prompt --status=0 --cmd-duration=0 --jobs=0 --terminal-width=80]"),
            ("false\r", "S[prompt --status=1 --cmd-duration="),
            ("sleep 1\r", "--status=0 --cmd-duration=1"),
            ("sleep 9 &\r", "--jobs=1"),
            // Custom modules run with this program: `psh` may not be on the PATH.
            ("cat shell.log\r", "\r\nsh\r\n"),
        ],
    ),
    (
        "psh.use('starship')",
        &[
            ("", "R"),
            (
                "cat right.log\r",
                "prompt --right --status=0 --cmd-duration=0 --jobs=0 --terminal-width=80\r\n",
            ),
        ],
    ),
    // zoxide: `cd` adds the folder; `z` goes to the answer of `query`, a folder, or home.
    (
        "psh.use('zoxide')",
        &[
            ("", "$ "),
            ("cd /\r", "$ "),
            ("cat $HOME/zoxide.log\r", "add -- /\r\n"),
            ("z foo\r", "$ "),
            ("pwd; cat $HOME/zoxide.log\r", "/zdir\r\n"),
            ("z /\r", "$ "),
            ("pwd\r", "\r\n/\r\n"),
            ("z\r", "$ "),
            ("test \"$PWD\" = \"$HOME\" && echo home\r", "\r\nhome\r\n"),
            ("zi a b\r", "$ "),
            ("grep -c 'query -i -- a b' $HOME/zoxide.log\r", "\r\n1\r\n"),
        ],
    ),
    // fzf: Ctrl-R takes the newest command, Ctrl-T a quoted name, Alt-C goes to a folder.
    (
        "psh.use('fzf'); psh.env.FZF_ALT_C_COMMAND = 'echo zdir'",
        &[
            ("echo one\r", "\r\none\r\n$ "),
            ("echo two\r", "\r\ntwo\r\n$ "),
            ("\x12", "$ echo two"),
            ("\r", "\r\ntwo\r\n$ "),
            ("echo \x14", "$ echo 'file one'"),
            ("\r", "\r\nfile one\r\n$ "),
            ("\x1bc", "$ "),
            ("pwd\r", "/zdir\r\n"),
        ],
    ),
    // fzf ends with no choice (Esc): the line stays.
    (
        "psh.use('fzf'); psh.env.FZF_FAKE_CANCEL = '1'",
        &[("echo ab", "echo ab"), ("\x14", "$ echo ab"), ("\r", "\r\nab\r\n")],
    ),
    // direnv: the variables of the output are set, a null one is unset, its messages go to stderr.
    (
        "psh.use('direnv')",
        &[
            ("echo '{\"FOO\":\"bar\"}' >direnv.json\r", "direnv: loading"),
            ("echo \"[$FOO]\"\r", "\r\n[bar]\r\n"),
            ("echo '{\"FOO\":null}' >direnv.json\r", "$ "),
            ("echo \"[$FOO]\"\r", "\r\n[]\r\n"),
        ],
    ),
    // atuin: `start` and `end` get the command, the status and the id; Ctrl-R gives the choice.
    (
        "psh.use('atuin')",
        &[
            ("false\r", "$ "),
            (
                "until grep -q 'history end' atuin.log; do :; done; cat atuin.log\r",
                "history start -- false\r\n",
            ),
            ("", "history end --exit 1 --duration "),
            ("", "$ "),
            ("\x12", "$ echo from-atuin"),
            ("\r", "\r\nfrom-atuin\r\n"),
        ],
    ),
    // The last `psh.use` owns Ctrl-R.
    (
        "psh.use('atuin'); psh.use('fzf')",
        &[("echo one\r", "\r\none\r\n$ "), ("\x12", "$ echo one"), ("\r", "\r\none\r\n")],
    ),
    // mise: its variables are set at load, after `cd` and after a `mise` command, not at each prompt:
    // a variable that a later result drops gets its old value back, or is unset.
    (
        r#"psh.env.OLD = 'before'
           io.open('mise.json', 'w'):write('{"FOO":"1","OLD":"mise"}'):close()
           psh.use('mise')"#,
        &[
            ("", "$ "),
            ("echo \"[$FOO $OLD]\"\r", "\r\n[1 mise]\r\n"),
            ("echo '{\"FOO\":\"2\"}' >$HOME/mise.json; cd zdir\r", "$ "),
            ("echo \"[$FOO $OLD]\"\r", "\r\n[2 before]\r\n"),
            ("echo '{\"FOO\":\"3\"}' >$HOME/mise.json\r", "$ "),
            ("echo $FOO\r", "\r\n2\r\n"),
            ("mise x\r", "$ "),
            ("echo $FOO\r", "\r\n3\r\n"),
            ("echo '{}' >$HOME/mise.json\r", "$ "),
            ("mise x\r", "$ "),
            ("echo \"[$FOO]\"; env | grep -c ^FOO=; :\r", "\r\n[]\r\n0\r\n"),
        ],
    ),
    // The prompt and env integrations. `oh-my-posh print primary` gets the status, the width and the jobs.
    // fnm's Node comes first on `PATH`, and `cd` into a folder with `.nvmrc` runs `fnm use`.
    (
        "psh.use('oh-my-posh'); psh.use('fnm'); io.open('zdir/.nvmrc', 'w'):close()",
        &[
            ("", "O"),
            ("false\r", "O"),
            (
                "grep -c 'primary --shell=generic --status=1 .*--terminal-width=80' oh-my-posh.log\r",
                "\r\n1\r\nO",
            ),
            ("sleep 9 &\r", "O"),
            ("grep -c 'primary .*--job-count=1' oh-my-posh.log\r", "\r\n1\r\nO"),
            ("test \"${PATH%%:*}\" = \"$HOME/multi/bin\" && echo first\r", "\r\nfirst\r\nO"),
            ("cd zdir\r", "O"),
            ("grep -c 'use --silent-if-unchanged' $HOME/fnm.log\r", "\r\n1\r\nO"),
        ],
    ),
    // The picker integrations: mcfly (its search line is the query, the choice goes in the buffer),
    // television (`tv` for the word before the cursor), navi (the snippet replaces the line), yazi
    // (`y` goes to the folder of its cwd file) and broot (`br` runs its command).
    (
        "psh.use('mcfly')",
        &[
            ("false\r", "$ "),
            ("grep -c 'add --exit 1' $HOME/mcfly.log\r", "\r\n1\r\n$ "),
            ("\x12", "$ echo from-mcfly"),
            ("\r", "\r\nfrom-mcfly\r\n"),
        ],
    ),
    (
        "psh.use('television')",
        &[
            ("echo zz\x14", "$ echo 'file one'"),
            ("\r", "\r\nfile one\r\n$ "),
            ("\x15grep -c -- 'input zz' $HOME/tv.log\r", "\r\n1\r\n"),
        ],
    ),
    (
        "psh.use('navi')",
        &[
            ("echo ab", "echo ab"),
            ("\x07", "$ echo from-navi"),
            ("\x15grep -c -- 'query echo ab' $HOME/navi.log\r", "\r\n1\r\n"),
        ],
    ),
    ("psh.use('yazi')", &[("", "$ "), ("y\r", "$ "), ("pwd\r", "/zdir\r\n")]),
    ("psh.use('broot')", &[("", "$ "), ("br\r", "$ "), ("pwd\r", "/zdir\r\n")]),
];

/// The rows of carapace, ghostty, command-not-found and the rules of all integrations.
const INTEGRATION_TOOL_ROWS: &[(&str, &[(&str, &str)])] = &[
    // carapace: a command with no spec gets its matches and their descriptions from it, one run for
    // each Tab; a command with a spec does not ask it; with no match the file fallback stays.
    (
        r#"io.open('carapace.json', 'w'):write('{"values":[{"value":"alpha","display":"alpha",'
               .. '"description":"First"},{"value":"ally","display":"ally","description":""}]}'):close()
           psh.run('foo() { echo "$@"; }; bar() { echo "$@"; }; >tfile')
           psh.complete('bar', { files = false })
           psh.use('carapace')"#,
        &[
            ("", "$ "),
            ("foo a\t", "foo al"),
            (
                "",
                "\r\n\x1b[1;4mal\x1b[22;24mly            \x1b[1;4mal\x1b[22;24mpha  \x1b[33m(First)\x1b[0m",
            ),
            ("p\t\r", "\r\nalpha\r\n"),
            ("cat $HOME/carapace.log\r", "foo export foo a\r\nfoo export foo alp\r\n"),
            ("bar a\t\r", "\r\na\r\n"),
            ("foo tf\t\r", "\r\ntfile\r\n"),
            ("grep -c bar $HOME/carapace.log; :\r", "\r\n0\r\n"),
        ],
    ),
    // ghostty: in Ghostty a bar cursor at the prompt and the default one before a command; `sudo` keeps
    // TERMINFO but not for `-e`; `ssh` sets the options and TERM. The hooks write the mark of the cursor.
    (
        "psh.env.TERM_PROGRAM = 'ghostty'; psh.env.TERMINFO = '/ti'; psh.use('ghostty')",
        &[
            ("", "\x1b[5 q"),
            ("sudo ls\r", "\x1b[0 q"),
            ("", "sudo --preserve-env=TERMINFO ls\r\n"),
            ("sudo -e f\r", "sudo -e f\r\n"),
            (
                "ssh host\r",
                "ssh TERM=xterm-256color -o SetEnv COLORTERM=truecolor -o SendEnv TERM_PROGRAM TERM_PROGRAM_VERSION host\r\n",
            ),
        ],
    ),
    // Outside Ghostty the integration does nothing: `sudo` is the program and the cursor stays.
    (
        "psh.env.TERM_PROGRAM = 'other'; psh.use('ghostty')",
        &[("sudo ls\r", "\r\nsudo ls\r\n$ "), ("echo \"$TERM_PROGRAM\"\r", "\r\nother\r\n$ ")],
    ),
    // command-not-found: the packages of `pkgfile`, else the attribute of `nix-locate`, else nothing.
    (
        "psh.use('command-not-found')",
        &[
            ("", "$ "),
            ("pkgthing\r", "not found\r\npkgthing is in extra/foo-pkg\r\n$ "),
            ("nixy\r", "not found\r\nnixy: nix shell nixpkgs#hello\r\n$ "),
            ("zzzz\r", "zzzz: not found\r\n$ "),
            ("true\r", "\r\n$ "),
        ],
    ),
    // A `cd` alias of the user does not change what the integrations run.
    ("psh.use('zoxide')", &[("alias cd=z\r", "$ "), ("z zdir\r", "$ "), ("pwd\r", "/zdir\r\n")]),
    // `z -` is `cd -`, and `z` leaves the current folder out of the query.
    (
        "psh.use('zoxide')",
        &[
            ("cd zdir\r", "$ "),
            ("z -\r", "$ "),
            ("test \"$PWD\" = \"$HOME\" && echo home\r", "\r\nhome\r\n"),
            ("z foo\r", "$ "),
            ("grep -c 'query --exclude' $HOME/zoxide.log\r", "\r\n1\r\n"),
        ],
    ),
    // The hooks get the line as typed, not after the expansion of its aliases.
    (
        "psh.hook('pre_exec', function(c) io.open('pre.log', 'a'):write(c, '\\n'):close() end)",
        &[("alias ll='echo hi'\r", "$ "), ("ll a\r", "hi a\r\n"), ("cat pre.log\r", "ll a\r\n")],
    ),
    // A program that `.pshrc` puts on `PATH` is found by `psh.use` of `config.lua`.
    (
        "os.execute('mkdir late && mv bin/starship late')
         io.open('.pshrc', 'w'):write('PATH=$HOME/late:$PATH\\n'):close()
         psh.use('starship')",
        &[("", "S[prompt --status=0")],
    ),
    ("psh.use('nope')", &[("", "config.lua:1: nope: no such integration\r\n$ ")]),
    // The first integration of a shell can come after its start.
    (
        "",
        &[
            ("lua \"psh.use('command-not-found')\"\r", "$ "),
            ("pkgthing\r", "not found\r\npkgthing is in extra/foo-pkg\r\n$ "),
            ("true\r", "\r\n$ "),
        ],
    ),
];

#[test]
fn integration_rows() {
    run_integration_rows(INTEGRATION_ROWS);
}

#[test]
fn integration_tool_rows() {
    run_integration_rows(INTEGRATION_TOOL_ROWS);
}

fn run_integration_rows(rows: &[(&str, &[(&str, &str)])]) {
    for &(config, steps) in rows {
        eprintln!("row: {config:?}");
        let dir = integration_dir(config);
        let home = dir.0.display();
        let path = format!("{home}/bin:{home}/data/pumice/plugins:{}", tools_path(&dir, TOOLS));
        // The hooks run fake programs: under load they start late, and the 1 s limit stops the hook.
        let mut pty =
            Pty::start_as(&dir, PSH, &[("PATH", &path), ("PSH_TEST_HOOK_LIMIT_MS", "10000")]);
        for &(keys, want) in steps {
            type_(&mut pty, keys, want);
        }
        assert_eq!(pty.finish(), 0, "status of {config:?}");
    }
}

/// With none of the programs on `PATH`, `psh.use` gives no message and the prompt stays.
#[test]
fn integrations_do_nothing_without_their_program() {
    let names = [
        "starship",
        "zoxide",
        "fzf",
        "direnv",
        "atuin",
        "mise",
        "carapace",
        "mcfly",
        "television",
        "navi",
        "yazi",
        "broot",
        "oh-my-posh",
        "fnm",
    ];
    let dir = TempDir::new();
    config_lua(&dir, "config", &names.map(|name| format!("psh.use('{name}')\n")).concat());
    let mut pty = Pty::start_as(&dir, PSH, &[("PATH", "/nonexistent")]);
    assert_eq!(pty.expect("$ "), "");
    type_(&mut pty, "echo ok\r", "\r\nok\r\n$ ");
    assert_eq!(pty.finish(), 0);
}

/// An async segment that answers within 30 ms does not show its placeholder; a slower one shows it first.
#[test]
fn a_fast_async_segment_skips_the_placeholder() {
    let start = |delay: &str| {
        let dir = TempDir::new();
        config_lua(
            &dir,
            "config",
            &format!(
                "psh.prompt {{ left = {{ {{ async = {{ 'sh', '-c', 'sleep {delay}; echo X' }},\n\
                 placeholder = 'PH', render = function(out) return (out:gsub('\\n', '')) end }}, '> ' }} }}"
            ),
        );
        (Pty::start(&dir), dir)
    };
    let finish = |mut pty: Pty| {
        type_(&mut pty, "echo ok\r", "\r\nok\r\n");
        assert_eq!(pty.finish(), 0);
    };
    // A busy machine can need more than 30 ms to start `sh`, so one of 100 starts must be fast.
    let fast = (0..100).any(|_| {
        let (mut pty, _dir) = start("0.005");
        let before = pty.expect("X> ");
        finish(pty);
        !before.contains("PH")
    });
    assert!(fast, "the placeholder shows in each of 100 starts");
    let (mut pty, _dir) = start("0.3");
    assert_eq!(pty.expect("PH> "), "");
    let before = pty.expect("X> ");
    assert!(!before.contains("PH"), "{before:?}");
    finish(pty);
}

/// Waits until the helper has made the file `name`: then its call waits, and Ctrl-C ends the call.
fn ready(dir: &TempDir, name: &str) {
    let found = (0..500).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(10));
        dir.0.join(name).exists()
    });
    assert!(found, "no helper made {name}");
}

/// Ctrl-C ends a call that waits, also for a request that a helper does not read; `close` ends a
/// helper that ignores SIGTERM and the end of its input.
#[test]
fn spawn_ends_the_helpers() {
    let dir = spawn_dir("");
    let mut pty = spawn_pty(&dir);
    type_(&mut pty, "", "$ ");
    type_(&mut pty, "lua 'psh.spawn({\"quiet\"}):call(\"m\")'\r", "\r\n");
    ready(&dir, "q");
    type_(&mut pty, "\x03", "interrupted");
    type_(&mut pty, "lua 'psh.spawn({\"deaf\"}):call(\"m\", (\"x\"):rep(1 << 20))'\r", "\r\n");
    ready(&dir, "d");
    type_(&mut pty, "\x03", "interrupted");
    type_(&mut pty, "lua 'h = psh.spawn { \"stubborn\" }'\r", "\r\n$ ");
    type_(&mut pty, "until test -s p; do :; done; read x <p; lua 'h:close()'\r", "\r\n$ ");
    type_(&mut pty, "kill -0 $x 2>/dev/null || echo de''ad\r", "dead\r\n$ ");
    assert_eq!(pty.finish(), 0);
}

/// A helper that is open when the shell ends, by Ctrl-D or by `exec`, ends with it.
#[test]
fn spawn_helpers_end_with_the_shell() {
    for leave in ["", "exec true\r"] {
        let dir = spawn_dir("");
        let mut pty = spawn_pty(&dir);
        type_(&mut pty, "", "$ ");
        type_(&mut pty, "lua 'g = psh.spawn { \"stubborn\" }'\r", "\r\n$ ");
        type_(&mut pty, "until test -s p; do :; done; echo ok\r", "ok\r\n$ ");
        pty.send(leave);
        let pid = fs::read_to_string(dir.0.join("p")).expect("pid");
        let pid = nix::unistd::Pid::from_raw(pid.trim().parse().expect("a pid"));
        assert_eq!(pty.finish(), 0);
        // A killed process is gone when its parent, or init, has reaped it.
        let gone = (0..200).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(10));
            nix::sys::signal::kill(pid, None).is_err()
        });
        assert!(gone, "the helper {pid} outlived the shell ({leave:?})");
    }
}

/// The programs that the rows of `config.lua` run.
const TOOLS: &[&str] = &[
    "cat", "head", "mv", "sleep", "sed", "env", "printf", "test", "true", "false", "ls", "mkdir",
    "rm", "sh", "grep", "tr", "wc", "sort", "cut", "date",
];

fn run_lua_rows(rows: &[Row]) {
    for &row in rows {
        run_lua_row(row, &[], &[]);
    }
}

/// A `PATH` of the folder `tools` of `dir` only, with links to the host's `programs`. No host
/// program is near the name of a command that a row means not to find, so no row gets a "did you
/// mean" line.
fn tools_path(dir: &TempDir, programs: &[&str]) -> String {
    let tools = dir.0.join("tools");
    fs::create_dir_all(&tools).expect("folder");
    let host = std::env::var("PATH").expect("PATH");
    for program in programs {
        let found =
            host.split(':').map(|d| std::path::Path::new(d).join(program)).find(|p| p.exists());
        if let Some(found) = found {
            std::os::unix::fs::symlink(found, tools.join(program)).expect("link");
        }
    }
    tools.display().to_string()
}

/// Runs a row; with `tools`, `PATH` holds only those programs of the host.
fn run_lua_row((config, steps, want_status): Row, envs: &[(&str, &str)], tools: &[&str]) {
    eprintln!("row: {config:?} {steps:?}");
    let dir = TempDir::new();
    if !config.is_empty() {
        config_lua(&dir, "config", config);
    }
    let path = tools_path(&dir, tools);
    let mut envs = envs.to_vec();
    if !tools.is_empty() {
        envs.push(("PATH", &path));
    }
    let mut pty = Pty::start_as(&dir, PSH, &envs);
    for &(keys, want) in steps {
        type_(&mut pty, keys, want);
    }
    assert_eq!(pty.finish(), want_status, "status of {config:?} {steps:?}");
}

/// Only an interactive shell loads `config.lua`, after `~/.profile` and before the rest.
#[test]
fn config_lua_loads_only_in_an_interactive_shell() {
    let dir = TempDir::new();
    config_lua(&dir, ".config", "io.open(psh.var.HOME .. '/ran', 'w'):close()");
    let script = dir.file("script", b":", 0o644);
    let script = script.to_str().expect("path");
    let rows: &[(&[&str], bool)] = &[
        (&["-c", ":"], false),
        (&[script], false),
        (&["-s"], false),
        (&["--pure", "-i", "-c", ":"], false),
        (&["-i", "-c", ":"], true),
    ];
    for &(args, loads) in rows {
        let mut psh = Command::new(PSH);
        let _out = run_with(psh.args(args).env("HOME", &dir.0).env_remove("XDG_CONFIG_HOME"));
        assert_eq!(dir.0.join("ran").exists(), loads, "{args:?}");
    }
    let out = run_in(&dir, &[], "lua 'x'");
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("lua: only in an interactive shell"), "{}", stderr(&out));

    config_lua(&dir, "config", "psh.var.O = psh.var.O .. 'c'");
    for (name, text) in [(".profile", "O=p"), ("env", "O=${O}e"), (".pshrc", "O=${O}r")] {
        let _path = dir.file(name, text.as_bytes(), 0o644);
    }
    let mut login = Pty::start_as(&dir, "-psh", &[]);
    type_(&mut login, "", "$ ");
    type_(&mut login, "echo $O\r", "\r\npcer\r\n");
    login.finish();
}

/// Types `keys` and waits for `want`.
fn type_(pty: &mut Pty, keys: &str, want: &str) {
    pty.send(keys);
    pty.expect(want);
}

/// A key that the kitty protocol gives as `CSI code ; mods u` and the legacy encoding as a control
/// byte (Ctrl-I) reaches the function that `psh.bind` set.
#[test]
fn a_kitty_key_reaches_a_bind() {
    let dir = TempDir::new();
    config_lua(&dir, "config", "psh.bind('ctrl-i', function(l) return l .. 'T' end)");
    let mut pty = Pty::start_as(&dir, PSH, &[("TERM", "xterm-kitty")]);
    for (keys, want) in [
        ("", "\x1b[?u"),
        ("\x1b[?1u", "$ "),
        ("echo a\x1b[105;5u\r", "\r\n\x1b[<u"),
        ("", "aT\r\n"),
    ] {
        type_(&mut pty, keys, want);
    }
    assert_eq!(pty.finish(), 0);
}

/// The kitty protocol: the shell asks, the terminal answers, the flags are pushed at the prompt
/// and popped before the command runs. Ctrl-A, Ctrl-E, Alt-B and Esc come as `CSI code;mods u`.
/// Ctrl-I has its own key, not the one of Tab, and Shift-Tab too.
#[test]
fn kitty_keys_decode_to_the_keys_of_the_tables() {
    const ROWS: &[&[(&str, &str)]] = &[
        &[
            ("", "\x1b[?u"),
            ("\x1b[?0u", "\x1b[>1u$ "),
            ("rintf\x1b[97;5up\x1b[101;5u x\r", "\r\n\x1b[<u"),
            ("", "x\x1b]133;D;0\x07"),
            ("", "\x1b[>1u$ "),
            ("echo a\x1b[105;5ub\r", "\r\n\x1b[<u"),
            ("", "ab\r\n"),
            // Shift-Tab takes the last one of the menu.
            ("PSHQA=1; PSHQB=2\r", "\x1b[>1u$ "),
            // While a completion runs, the keys have no encoding, so Ctrl-C is a signal.
            ("echo $PSHQ\t", "\x1b[>0u\x1b[<u"),
            ("", "\x1b[1;4m$PSHQ\x1b[22;24mA  \x1b[1;4m$PSHQ\x1b[22;24mB"),
            ("\x1b[9;2u", "\x1b[7m\x1b[1;4m$PSHQ\x1b[22;24mB"),
            ("\r\r", "\r\n\x1b[<u"),
            ("", "2\r\n"),
        ],
        &[
            ("", "\x1b[?u"),
            ("\x1b[?1u", "$ "),
            ("echo foo bar\x1b[98;3u\x1b[98;3uX\r", "\r\n\x1b[<u"),
            ("", "Xfoo bar\r\n"),
            ("set -o vi\recho k\x1b[27u0wiX\r", "\r\n\x1b[<u"),
            ("", "Xk\r\n"),
        ],
        // An answer after the wait (a slow link) still turns the protocol on, at the next prompt.
        &[("", "\x1b[?u"), ("", "$ "), ("\x1b[?1uecho a\r", "a\r\n"), ("", "\x1b[>1u$ ")],
    ];
    for steps in ROWS {
        eprintln!("row: {steps:?}");
        let dir = TempDir::new();
        let mut pty = Pty::start_as(&dir, PSH, &[("TERM", "xterm-kitty")]);
        for &(keys, want) in *steps {
            type_(&mut pty, keys, want);
        }
        assert_eq!(pty.finish(), 0);
    }
}

/// A terminal that has no kitty protocol answers `CSI c` only. That ends the wait; a key typed in the
/// wait is the first key of the line; an answer after the wait is not a key.
#[test]
fn a_terminal_that_answers_only_device_attributes_is_not_waited_for() {
    let dir = TempDir::new();
    let mut pty = Pty::start_as(&dir, PSH, &[("TERM", "xterm")]);
    type_(&mut pty, "", "\x1b[?u\x1b[c");
    type_(&mut pty, "echo a\x1b[?62;4cb\r", "ab\r\n");
    type_(&mut pty, "\x1b[?62;4cecho c\r", "\x1b]133;C\x07c\r\n");
    assert_eq!(pty.finish(), 0);
    // Keys typed in the wait are the first keys of the next lines too; an answer that is not complete
    // does not hold the prompt.
    let rows = [
        ("echo ONE\recho TWO\r\x1b[?62;4c", "\x1b]133;C\x07TWO\r\n"),
        ("\x03echo TWO\r\x1b[?62;4c", "\x1b]133;C\x07TWO\r\n"),
        ("\x1b[?62", "$ "),
    ];
    for (keys, want) in rows {
        let mut fresh = Pty::start_as(&dir, PSH, &[("TERM", "xterm")]);
        type_(&mut fresh, "", "\x1b[?u\x1b[c");
        type_(&mut fresh, keys, want);
        assert_eq!(fresh.finish(), 0);
    }
}

/// The history file of the session in `dir`.
fn history_file(dir: &TempDir) -> std::path::PathBuf {
    dir.0.join("data/pumice/history")
}

#[test]
fn history_is_shared_and_private() {
    let dir = TempDir::new();
    let (mut a, mut b) = (Pty::start(&dir), Pty::start(&dir));
    for pty in [&mut a, &mut b] {
        pty.expect("$ ");
    }
    type_(&mut a, "echo from-a\r", "from-a\r\n$ ");
    // The empty line of `b` gives a new prompt, which reads what `a` wrote.
    type_(&mut b, "\r\x1b[A", "$ echo from-a");
    let file = history_file(&dir);
    let text = fs::read_to_string(&file).expect("history file");
    assert!(text.contains(r#""cmd":"echo from-a""#), "{text}");
    assert_eq!(fs::metadata(&file).expect("stat").permissions().mode() & 0o777, 0o600);
    // Ctrl-D ends a shell only on an empty line.
    type_(&mut b, "\x03", "^C");
    assert_eq!((a.finish(), b.finish()), (0, 130));
}

#[test]
fn history_skips_bad_lines_and_keeps_the_newest() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.0.join("data/pumice")).expect("folder");
    let line = |n: u32| {
        format!(
            "{{\"t\":{n},\"cmd\":\"echo {n}\",\"cwd\":\"/\",\"exit\":0,\"dur_ms\":1,\"sid\":\"x\"}}\n"
        )
    };
    let lines: String = (1..=5).map(line).collect();
    fs::write(history_file(&dir), format!("not json\n{lines}{{\"cmd\":1}}\n")).expect("seed");
    let mut pty = Pty::start_as(&dir, PSH, &[("HISTSIZE", "3")]);
    type_(&mut pty, "", "$ ");
    type_(&mut pty, "\x1b[A\x1b[A\x1b[A\x1b[A", "$ echo 3");
    type_(&mut pty, "\x03", "^C");
    pty.finish();
    let text = fs::read_to_string(history_file(&dir)).expect("history file");
    assert!(text.contains("echo 5") && !text.contains("echo 2"), "{text}");
}

#[test]
fn history_does_not_follow_a_symlink() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.0.join("data/pumice")).expect("folder");
    let victim = dir.0.join("victim");
    std::os::unix::fs::symlink(&victim, history_file(&dir)).expect("link");
    let mut pty = Pty::start(&dir);
    type_(&mut pty, "echo x\r", "x\r\n$ ");
    pty.finish();
    assert!(!victim.exists());
}

/// A `.pshrc` that sets `A`, then stops in a script, then sets `B`.
const PSHRC: &str = "A=1; export A\nis-interactive || return\nB=2; export B\n";

#[test]
fn pshrc_stops_at_the_guard_in_a_script_and_loads_whole_when_interactive() {
    let dir = TempDir::new();
    let _rc = dir.file(".pshrc", PSHRC.as_bytes(), 0o644);
    let _profile = dir.file(".profile", b"P=1\n", 0o644);
    let script = |flags: &[&str]| {
        let mut command = Command::new(PSH);
        command.env("HOME", &dir.0).env_remove("ENV").args(flags).args(["-c", "echo $A$B$P"]);
        stdout(&run_with(&mut command))
    };
    assert_eq!(script(&[]), "1\n");
    assert_eq!(script(&["--pure"]), "\n");
    let mut pty = Pty::start(&dir);
    type_(&mut pty, "", "$ ");
    type_(&mut pty, "echo $A$B$P\r", "\r\n12\r\n");
    pty.finish();
    // A login shell reads `.profile` first.
    let mut login = Pty::start_as(&dir, "-psh", &[]);
    type_(&mut login, "", "$ ");
    type_(&mut login, "echo $A$B$P\r", "\r\n121\r\n");
    login.finish();
}

/// A file that `.pshrc` sources and that has a syntax error fails alone: the rest of `.pshrc` runs. A
/// script keeps the rule of XCU 2.8.1: the error ends it.
#[test]
fn a_syntax_error_in_a_sourced_file_does_not_end_pshrc() {
    let dir = TempDir::new();
    let _bad = dir.file("bad", b"echo before\nif then\n", 0o644);
    let rc = format!(". {0}/bad\necho s=$?\nsource {0}/bad\nf() {{ echo f; }}\n", dir.0.display());
    let _rc = dir.file(".pshrc", rc.as_bytes(), 0o644);
    let mut pty = Pty::start(&dir);
    type_(&mut pty, "", "$ ");
    type_(&mut pty, "f\r", "\r\nf\r\n");
    pty.finish();
    let script = dir.0.join("bad");
    let mut command = Command::new(PSH);
    command.args(["--pure", "-c", &format!(". {}; echo after", script.display())]);
    let out = run_with(&mut command);
    assert_eq!((out.status.code(), stdout(&out).as_str()), (Some(2), "before\n"));
}

/// A bracketed paste goes into the line and runs only at Enter, as one script; in a search it is one
/// line of typed text; the editor turns the mode on at the prompt and off before a command runs.
#[test]
fn a_paste_waits_for_enter() {
    const ROWS: &[&[(&str, &str)]] = &[
        // Nothing ran between the lines: the output of both comes after Enter, with no prompt between.
        &[
            ("", "\x1b[?2004h"),
            ("\x1b[200~echo one\r\necho two\n\x1b[201~", "echo two"),
            ("\r", "\x1b[?2004lone\r\ntwo\r\n"),
        ],
        &[
            ("", "$ "),
            ("\x1b[200~at org.gradle.Foo(Bar.java:12)\n\x1b[201~", "Bar.java:12)"),
            ("\x03echo ok\r", "\x1b[?2004l"),
        ],
        &[
            // Wait for each prompt: keys sent before it meet a tty in canonical mode, which echoes
            // them, and the echo of "echo a\r\n" plus the first prompt would match the next wait.
            ("", "$ "),
            ("echo a\r", "a\r\n$ "),
            ("echo b c\r", "b c\r\n$ "),
            ("\x12\x1b[200~b\nc\x1b[201~", "`b c'"),
        ],
        &[("", "$ "), ("echo hi\r", "\x1b[?2004l")],
    ];
    for steps in ROWS {
        eprintln!("row: {steps:?}");
        let dir = TempDir::new();
        let mut pty = Pty::start(&dir);
        for &(keys, want) in *steps {
            type_(&mut pty, keys, want);
        }
        pty.send("\x03\x04");
        pty.finish();
    }
}

#[test]
fn zle_needs_a_prompt_and_knows_only_u() {
    check_rows(
        &["--pure"],
        &[
            ("zle -U x", "", 1, "zle: not interactive"),
            ("zle -N widget", "", 2, "zle: usage: zle -U text"),
            ("set -o posix; zle -U x", "", 127, "not found"),
        ],
    );
}

#[test]
fn a_lone_escape_does_not_take_the_next_key() {
    let dir = TempDir::new();
    let mut pty = Pty::start(&dir);
    type_(&mut pty, "", "$ ");
    type_(&mut pty, "echo k\x1b", "echo k");
    std::thread::sleep(std::time::Duration::from_millis(150));
    type_(&mut pty, "\x01\x0becho ok\r", "\r\nok\r\n");
    pty.finish();
}

/// Starts psh as the terminal `term` and answers its query (`CSI ? u`, `CSI c`) with `answer`.
fn at_prompt(term: &str, answer: &str) -> (TempDir, Pty) {
    let dir = TempDir::new();
    let mut pty = Pty::start_as(&dir, PSH, &[("TERM", term)]);
    type_(&mut pty, "", "\x1b[?u");
    type_(&mut pty, answer, "$ ");
    (dir, pty)
}

/// Types `pieces` with `pause` ms between them, then waits for the output `want` of the line and the
/// next prompt (keys sent while the command runs would meet a tty in canonical mode). Gives the
/// output of the editor before the newline of Enter.
fn run_line(pty: &mut Pty, pieces: &[&[u8]], pause: u64, want: &str) -> String {
    for (at, piece) in pieces.iter().enumerate() {
        if at > 0 {
            std::thread::sleep(std::time::Duration::from_millis(pause));
        }
        pty.send(piece);
    }
    let drawn = pty.expect("\r\n");
    pty.expect(&format!("{want}\r\n"));
    pty.expect("$ ");
    drawn
}

/// Keys in the legacy xterm encoding. A terminal lists the keys that it sends in another way.
const XTERM_KEYS: &[(&str, &str)] = &[
    ("<Up>", "\x1b[A"),
    ("<Right>", "\x1b[C"),
    ("<Home>", "\x1b[H"),
    ("<End>", "\x1b[F"),
    ("<Del>", "\x1b[3~"),
    ("<CRight>", "\x1b[1;5C"),
    ("<AltB>", "\x1bb"),
    ("<A>", "a"),
    ("<Enter>", "\r"),
];

/// Keys of the kitty protocol: `{m}` is the modifiers with the lock bits, `{c}` with Ctrl, `{a}` with Alt.
const KITTY_KEYS: &[(&str, &str)] = &[
    ("<Up>", "\x1b[1;{m}A"),
    ("<Right>", "\x1b[1;{m}C"),
    ("<Home>", "\x1b[1;{m}H"),
    ("<End>", "\x1b[1;{m}F"),
    ("<Del>", "\x1b[3;{m}~"),
    ("<CRight>", "\x1b[1;{c}C"),
    ("<AltB>", "\x1b[98;{a}u"),
    ("<A>", "\x1b[97;{m}u"),
    ("<Enter>", "\x1b[13;{m}u"),
];

/// A terminal: `TERM`, the lock bits of its modifiers, its answer to the query, its keys that
/// differ from `XTERM_KEYS`.
type Terminal = (&'static str, u32, &'static str, &'static [(&'static str, &'static str)]);

const KITTY_ANSWER: &str = "\x1b[?1u";
const XTERM_ANSWER: &str = "\x1b[?62;4c";

/// Num Lock is 128, Caps Lock 64.
const TERMINALS: &[Terminal] = &[
    ("xterm-kitty", 0, KITTY_ANSWER, KITTY_KEYS),
    ("xterm-kitty", 128, KITTY_ANSWER, KITTY_KEYS),
    ("xterm-kitty", 64, KITTY_ANSWER, KITTY_KEYS),
    ("xterm-kitty", 192, KITTY_ANSWER, KITTY_KEYS),
    ("xterm", 0, XTERM_ANSWER, &[]),
    (
        "xterm",
        0,
        XTERM_ANSWER,
        &[("<Up>", "\x1bOA"), ("<Right>", "\x1bOC"), ("<Home>", "\x1bOH"), ("<End>", "\x1bOF")],
    ),
    ("linux", 0, XTERM_ANSWER, &[("<Home>", "\x1b[1~"), ("<End>", "\x1b[4~")]),
    (
        "rxvt-unicode",
        0,
        XTERM_ANSWER,
        &[("<Home>", "\x1b[7~"), ("<End>", "\x1b[8~"), ("<CRight>", "\x1bOc")],
    ),
];

/// The same actions in the encoding of each terminal. One session for each terminal: each step
/// waits for its prompt. The history has `echo HIST` before Up and `echo SUGG` before Right.
const KEY_STEPS: Steps = &[
    ("echo HIST\r", "HIST"),
    ("<Up><Enter>", "HIST"),
    ("echo SUGG\r", "SUGG"),
    ("echo S<Right><Enter>", "SUGG"),
    ("ho b<Home>ec<Enter>", "b"),
    ("echo <Home><End>b<Enter>", "b"),
    ("echo xb\x02\x02<Del><Enter>", "b"),
    ("echo b<Home><CRight>;echo c<Enter>", "c b"),
    ("echo foo bar<AltB>X<Enter>", "foo Xbar"),
    ("echo <A><Enter>", "a"),
    ("\x1b[200~echo P\x1b[201~<Enter>", "P"),
    // xterm `modifyOtherKeys` for Ctrl-A: no key of psh, and no stray character in the line.
    ("echo m\x1b[27;5;97~<Enter>", "m"),
];

#[test]
fn every_terminal_encoding_gives_the_same_keys() {
    for &(term, lock, answer, own) in TERMINALS {
        eprintln!("terminal: {term} lock {lock} {own:?}");
        let (_dir, mut pty) = at_prompt(term, answer);
        for &(typed, want) in KEY_STEPS {
            let mut keys = typed.to_owned();
            for (token, bytes) in own.iter().chain(XTERM_KEYS) {
                keys = keys.replace(token, bytes);
            }
            let keys = keys
                .replace("{m}", &(1 + lock).to_string())
                .replace("{c}", &(5 + lock).to_string())
                .replace("{a}", &(3 + lock).to_string());
            eprintln!("step: {typed:?} {keys:?}");
            run_line(&mut pty, &[keys.as_bytes()], 0, want);
        }
        assert_eq!(pty.finish(), 0);
    }
}

/// A key sequence, a character or a paste that comes in two writes is one key. After more than the
/// Esc wait, Esc is a key and `b` is a letter.
#[test]
fn a_key_in_two_writes_is_one_key() {
    const SPLITS: &[(u64, &[&[u8]], &str)] = &[
        (10, &[b"\x1b[", b"A\r"], "HIST"),
        (10, &[b"\x1b", b"[A\r"], "HIST"),
        (10, &[b"echo \xc3", b"\xa9\r"], "\u{e9}"),
        (10, &[b"\x1b[200~echo P\x1b[2", b"01~\r"], "P"),
        (120, &[b"echo foo bar\x1b", b"b\r"], "foo barb"),
    ];
    let (_dir, mut pty) = at_prompt("xterm", XTERM_ANSWER);
    run_line(&mut pty, &[b"echo HIST\r"], 0, "HIST");
    for &(pause, pieces, want) in SPLITS {
        eprintln!("split: {pieces:?}");
        run_line(&mut pty, pieces, pause, want);
    }
    assert_eq!(pty.finish(), 0);
}

/// A terminal that answers the query late, in part or not at all gives a prompt that works.
#[test]
fn a_missing_or_late_answer_leaves_a_working_prompt() {
    for (answer, line) in [("", "echo a\r"), ("\x1b[?1", "echo a\r"), ("", "ec\x1b[?1uho a\r")] {
        eprintln!("answer: {answer:?} {line:?}");
        let (_dir, mut pty) = at_prompt("xterm-kitty", answer);
        run_line(&mut pty, &[line.as_bytes()], 0, "a");
        assert_eq!(pty.finish(), 0);
    }
}

/// `dumb` and `NO_COLOR` keep the keys, `NO_COLOR` draws no colour, and a narrow window wraps a
/// line that Up still recalls. A resize draws the line again.
#[test]
fn the_environment_changes_the_output_not_the_keys() {
    let wide = "a".repeat(30);
    for (term, env, cols) in [("dumb", "", 80), ("xterm", "NO_COLOR", 80), ("dumb", "", 20)] {
        eprintln!("TERM={term:?} {env} {cols} columns");
        let dir = TempDir::new();
        let lit =
            if env.is_empty() { vec![("TERM", term)] } else { vec![("TERM", term), (env, "1")] };
        let mut pty = Pty::start_as(&dir, PSH, &lit);
        if term == "xterm" {
            // A resize while the shell waits for the answer of the terminal ends neither.
            type_(&mut pty, "", "\x1b[?u");
            pty.resize(cols);
            std::thread::sleep(std::time::Duration::from_millis(5));
            type_(&mut pty, XTERM_ANSWER, "$ ");
        } else {
            type_(&mut pty, "", "$ ");
            pty.resize(cols);
        }
        let line = format!("echo {wide}\r");
        let drawn = run_line(&mut pty, &[line.as_bytes()], 0, &wide);
        let recalled = run_line(&mut pty, &[b"\x1b[A\r"], 0, &wide);
        if env == "NO_COLOR" {
            let colour = |out: &str| {
                out.split("\x1b[").skip(1).any(|s| {
                    s.trim_start_matches(|c: char| c.is_ascii_digit() || c == ';').starts_with('m')
                })
            };
            assert!(!colour(&drawn) && !colour(&recalled), "{drawn:?} {recalled:?}");
        }
        // A resize clears down (`CSI J`); typing clears the line (`CSI K`).
        pty.send("echo abc");
        pty.resize(cols + 10);
        pty.expect("\x1b[J");
        run_line(&mut pty, &[b"\r"], 0, "abc");
        assert_eq!(pty.finish(), 0);
    }
}

#[test]
fn a_long_line_wraps_and_a_resize_draws_it_again() {
    let dir = TempDir::new();
    let mut pty = Pty::start(&dir);
    type_(&mut pty, "", "$ ");
    pty.resize(10);
    // The prompt and 8 characters fill the first row.
    pty.send("echo abcdefghijkl");
    pty.expect("abc\r\n");
    pty.expect("defghijkl");
    pty.resize(20);
    pty.expect("\r\x1b[J$ echo abcdefghijkl");
    type_(&mut pty, "\r", "\r\nabcdefghijkl\r\n");
    pty.finish();
}

#[test]
fn a_menu_fits_a_narrow_terminal() {
    let dir = TempDir::new();
    config_lua(
        &dir,
        "config",
        "psh.complete('e', { files = false, args = { 'ab', 'cd' } }); psh.run('e() { echo run $1; }')\n\
         local all = {}; for n = 100, 160 do all[#all + 1] = n .. 'xxxxx' end\n\
         psh.complete('f', { files = false, args = all })",
    );
    let mut pty = Pty::start(&dir);
    type_(&mut pty, "", "$ ");
    pty.resize(1);
    pty.expect("\r\x1b[J");
    pty.send("e \t\t\r\r");
    pty.expect("run ab\r\n");
    pty.resize(10);
    type_(&mut pty, "\x15f \t", "\x1b[33mrows 1-22\x1b[0m");
    type_(&mut pty, "\x15", "\x1b[J");
    assert_eq!(pty.finish(), 0);
}

/// Highlighting, the suggestion and Tab (I5), on a terminal that is not `dumb`. Each row is the keys
/// to type and a text that the terminal then shows. Ctrl-U clears the line between the rows.
const ASSIST_ROWS: &[(&str, &str)] = &[
    // Colors: an unknown command, a known one, a keyword, a quote, a variable.
    ("zzqq", "\x1b[31mzzqq"),
    ("\x15echo", "\x1b[32mecho"),
    ("\x15if", "\x1b[34mif"),
    ("\x15echo 'a b'", "\x1b[33m'a b'"),
    ("\x15echo $HOME", "\x1b[36m$HOME"),
    ("\x15[[ a || zzqq", "\x1b[0m zzqq"),
    // The suggestion is the newest line that starts with the buffer; Right takes it.
    ("\x15echo suggested\r", "suggested\r\n"),
    ("echo sug", "\x1b[2mgested"),
    ("\x1b[C\r", "\x1b]133;C\x07suggested\r\n"),
    // Alt-F takes one word of the suggestion.
    ("echo suggested\r", "suggested\r\n"),
    ("echo s\x1bf\r", "\x1b]133;C\x07suggested\r\n"),
    // Enter and Ctrl-C redraw the line without the suggestion, so the scrollback keeps what ran.
    ("echo sug\r", "sug\r\x1b[10C\r\n\x1b]133;C\x07sug\r\n"),
    ("echo sug", "\x1b[2mgested"),
    ("\x03", "sug\r\x1b[10C^C\r\n"),
    // Tab: a command, a folder, a file in a folder, a variable.
    ("is-inter\t", "is-interactive"),
    ("\x15ls do\t", "\x1b[0m docs/"),
    ("\x15ls docs/rea\t", "docs/readme.txt"),
    ("\x15echo $PSHZ\t", "$PSHZVAR"),
    // Many matches: the common prefix, and the menu.
    ("\x15ls docs/x\t", "docs/xa"),
    ("", "\r\n\x1b[1;4mdocs/xa\x1b[22;24m1  \x1b[1;4mdocs/xa\x1b[22;24m2"),
    // A completed name is quoted for its word: `;`, a blank and a quote are not syntax. The row that
    // runs the line shows that `x;id` is one file name.
    ("\x15ls odd/x\t", "odd/x\\;id"),
    ("\r", "odd/x;id"),
    ("ls odd/a\t", "odd/a\\ b"),
    ("\x15ls 'odd/a\t", "'odd/a b"),
    ("\x15ls 'odd/q\t", "'odd/q'\x1b[0m\\'\x1b[33m'r"),
    ("\x15ls \"odd/d\t", "\x1b[0m\\$\x1b[33mx"),
    // A theme: of `config.lua`, and one set later.
    ("\x15: | :", "\x1b[1m\x1b[45m|\x1b[0m"),
    ("\x15lua 'psh.theme { command = \"\", suggestion = \"\\27[7m\" }'\r", "$ "),
    ("echo sug", "\x1b[7mgested"),
    ("\x15: x", "\x1b]133;B\x07: x"),
];

#[test]
fn highlight_suggestion_and_completion() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.0.join("docs")).expect("folder");
    for name in ["readme.txt", "xa1", "xa2"] {
        fs::write(dir.0.join("docs").join(name), "").expect("file");
    }
    fs::create_dir_all(dir.0.join("odd")).expect("folder");
    for name in ["x;id", "a b", "q'r", "d$x"] {
        fs::write(dir.0.join("odd").join(name), "").expect("file");
    }
    config_lua(&dir, "config", "psh.theme { operator = '\\27[1m\\27[45m' }");
    let mut pty = Pty::start_as(&dir, PSH, &[("TERM", "xterm"), ("PSHZVAR", "1")]);
    type_(&mut pty, "", "$ ");
    for &(keys, want) in ASSIST_ROWS {
        eprintln!("row: {keys:?} {want:?}");
        type_(&mut pty, keys, want);
    }
    type_(&mut pty, "\x15", "$ ");
    assert_eq!(pty.finish(), 0);
}

/// A name with a title sequence, a DEL and a C1 control (as a character and as a byte), and what psh
/// draws for it: the wide character and the combining mark stay.
const EVIL: &[u8] = b"e\x1b]0;P\x07\x7f\xc2\x9b1m\x9b\xe6\x97\xa5e\xcc\x81";
const DRAWN: &str = "e\\u{1b}]0;P\\u{7}\\u{7f}\\u{9b}1m\\x9b\u{65e5}e\u{301}";

/// The text of `config.lua`, then the steps, in the folder `EVIL`. In a text to wait for, `@` is
/// `DRAWN`, and `^` its part before the byte, which a message shows as U+FFFD.
const NAME_ROWS: &[(&str, Steps)] = &[
    // The escapes of `PS1`, `PS2` and `print -P`. The input starts after the 42 columns of the prompt.
    ("", &[("PS1='%~ > '\r", "\r\n~/@ > \x1b[0m\r\x1b[42C"), ("print -P '%c'\r", "\r\n@\r\n")]),
    ("", &[("print -P '%/|%d'\r", "/@|/"), ("", "/@\r\n")]),
    ("", &[("PS2='%c+ '\r", "$ "), ("(\r", "\r\n@+ "), (":)\r", "$ ")]),
    // The finished text, whatever way the name came: a variable, a slice, a program, a hook, a link.
    ("", &[("PS1='${PWD##*/}$(basename \"$PWD\") > '\r", "\r\n@@ > ")]),
    ("", &[("PS1='$(pwd | sed s,.*/,,) > '\r", "\r\n@ > ")]),
    ("", &[("d=${PWD%/*}; PS1='${PWD:${#d}+2:5} > '\r", "\r\n\\u{1b}]0;P > ")]),
    (
        "psh.hook('prompt', function() psh.var.D = psh.var.PWD:match('[^/]*$') end)",
        &[("PS1='$D > '\r", "\r\n@ > ")],
    ),
    ("", &[("ln -s \"$PWD\" ../l; cd ../l; cd .; PS1='$(pwd -P | sed s,.*/,,) > '\r", "\r\n@ > ")]),
    // A title is text while a folder or the one before has such a name; colors stay, and the marks of
    // readline take no column. In another folder, all is as the user wrote it.
    (
        "",
        &[
            (
                "PS1=$'\\001\\e[31m\\002%c\\001\\e[0m\\002 > '\r",
                "\r\n\x1b[31m@\x1b[0m > \x1b[0m\r\x1b[40C",
            ),
            (
                "cd ../m; PS1=$'\\e]0;mine\\a\\e[31m%c\\e[0m > '\r",
                "\r\n\\u{1b}]0;mine\\u{7}\x1b[31mm\x1b[0m > ",
            ),
            ("cd .\r", "\r\n\x1b]0;mine\x07\x1b[31mm\x1b[0m > \r\x1b[4C"),
        ],
    ),
    // A prompt changes no variable: its commands find their files, and `cd -` goes back.
    ("", &[("PS1='$(cd .. && cat \"$OLDPWD/marker\") > '\r", "\r\nmark > ")]),
    (
        "",
        &[(
            "cd; cd My%20Folder; PS1='$(cat \"$PWD/marker\"; cd sub && echo ok) > '\r",
            "\r\nmarkok > ",
        )],
    ),
    (
        "",
        &[(
            "cd; cd 100%Fun; PS1='$(cat \"$PWD/marker\"; cd sub && echo ok) > '\r",
            "\r\nmarkok > ",
        )],
    ),
    (
        "psh.prompt { left = function()\n\
         if psh.var.GO then psh.var.GO = nil; psh.run('cd ..') end return '> ' end }",
        &[
            ("GO=1\r", "\r\n> "),
            ("cd -\r", "/@\r\n"),
            ("[ \"${PWD%/*}\" = \"$HOME\" ]; echo =$?\r", "\r\n=0\r\n"),
        ],
    ),
    // The prompt of Lua: left, right and transient. Its text has U+FFFD for the byte.
    (
        "local function dir() return '\\27[34m' .. psh.var.PWD:match('[^/]*$') .. '\\27[0m' end\n\
         psh.prompt { left = { dir, ' > ' }, right = { 'R', dir }, transient = { 'T', dir, ' ' } }",
        &[
            ("true\r", "R\x1b[34m^\u{fffd}\u{65e5}e\u{301}\x1b[0m"),
            ("", "T\x1b[34m^\u{fffd}\u{65e5}e\u{301}\x1b[0m \x1b[0mtrue"),
            ("", "\r\n\x1b[34m^\u{fffd}\u{65e5}e\u{301}\x1b[0m > "),
        ],
    ),
    (
        "psh.prompt { left = { function() return (select(2, psh.run('pwd')):gsub('.*/', ''):gsub('\\n', '')) end, '> ' } }",
        &[("\r", "\r\n^")],
    ),
    (
        "psh.prompt { left = '> ', right = { async = { 'printf', 'b\\194\\1552m' },\n\
         render = function(out) return out end } }",
        &[("\r", " b\\u{9b}2m"), ("cd; cd m\r", " b2m")],
    ),
    // The text that an async segment keeps until its next command ends.
    (
        "psh.prompt { left = { { async = { 'sh', '-c', 'sleep 0.2; pwd | sed s,.*/,,' },\n\
         render = function(out) return (out:gsub('\\n', '')) end }, '> ' } }",
        &[("", "^"), ("cd ..; cd m\r", "m> ")],
    ),
    // A folder of the stack.
    ("", &[("pushd ../m; pushd ../My%20Folder; PS1='$(dirs | sed s,.*/,,) > '\r", "\r\n@ > ")]),
    // The colors of a name end with the prompt.
    ("", &[("cd ..; mkdir $'c\\e[8m'; cd c*; PS1='${PWD##*/}> '\r", "\r\nc\x1b[8m> \x1b[0m")]),
    // An error while the editor has the terminal.
    (
        "local once; psh.hook('prompt', function() if once then return end; once = true\n\
         psh.async({ 'sleep', '0.4' }, function() error(psh.var.PWD:match('e\\27[^\\127]*')) end) end)",
        &[("", "config.lua:2: e\\u{1b}]0;P\\u{7}\r\n")],
    ),
    // The messages of `cd`, the stack, the jobs, an unknown command and the trace; a pipe gets the bytes.
    ("", &[("cd ..; cd -\r", "/@\r\n"), ("cd $PWD/no\r", "can't cd to /"), ("", "/^")]),
    ("", &[("pushd ..\r", "~ ~/@\r\n"), ("dirs -v\r", " 1  ~/@\r\n"), ("popd; pwd\r", "/@\r\n")]),
    ("", &[("pwd | grep -c $'\\e]0;P\\a'\r", "\r\n1\r\n")]),
    ("", &[(". ../job\r", "up"), ("jobs\r", "Running"), ("", "^"), ("fg\r", "^"), ("\x03", "$ ")]),
    ("", &[("${PWD##*/}\r", "line 1: ^"), ("set -x; : ${PWD##*/}\r", "+ \x1b[0m: @\r\n")]),
    (
        "",
        &[
            ("PS4=$'\\e[31m+$PWD\\e[0m '; set -x; :\r", "\r\n\x1b[31m+/"),
            ("", "/@\x1b[0m \x1b[0m:\r\n"),
        ],
    ),
    ("", &[("PS4='$PWD '; (set -x; :) 2>../t; grep -c $'\\e]0;P\\a' ../t\r", "\r\n1\r\n")]),
    ("", &[("\"$PSH\" $'--bad\\e]0;P\\a'\r", "--bad\\u{1b}]0;P\\u{7}")]),
    // The line that `v` of vi mode edited.
    (
        "",
        &[
            ("cd ..; VISUAL=true; set -o vi\r", "\r\n$ "),
            (": m/\t\t", ": m/x\\]0\\;P1"),
            ("\r\x1bv", "\r\n: m/x\\u{1b}\\]0\\;P\\u{7}1\r\n"),
        ],
    ),
    // The editor leaves the controls out of the menu, the line and the suggestion. OSC 7 encodes them.
    (
        "",
        &[
            ("cd ..\r", "\r\n$ "),
            (": m/\t\t", ": m/x\\]0\\;P1"),
            ("\r\r", "\r\n$ "),
            ("TERM=xterm exec \"$PSH\"\r", "/e%1B%5D0%3BP%07%7F%C2%9B1m%9B%E6"),
            (": m", "\x1b[2m/x\\]0\\;P1"),
            ("\x15", "$ "),
        ],
    ),
];

/// No name can send a control sequence to the terminal when psh draws it.
#[test]
fn a_name_can_not_send_control_codes() {
    at_once(NAME_ROWS, run_name_rows);
}

fn run_name_rows(rows: &[(&str, Steps)]) {
    use std::os::unix::ffi::OsStrExt;

    let name = std::ffi::OsStr::from_bytes(EVIL);
    let (head, _) = DRAWN.split_once("\\x9b").expect("the byte");
    for &(config, steps) in rows {
        eprintln!("row: {config:?} {steps:?}");
        let dir = TempDir::new();
        fs::create_dir(dir.0.join("m")).expect("folder");
        for file in ["m/x\x1b]0;P\x071", "m/x\x1b]0;P\x072"] {
            fs::write(dir.0.join(file), "").expect("file");
        }
        for place in [name, "My%20Folder".as_ref(), "100%Fun".as_ref()] {
            fs::create_dir_all(dir.0.join(place).join("sub")).expect("folder");
            fs::write(dir.0.join(place).join("marker"), "mark").expect("file");
        }
        let _env = dir.file("env", b"cd e*", 0o644);
        let _job =
            dir.file("job", &[b"{ echo up; sleep 60; : '", EVIL, b"'; } &\n"].concat(), 0o644);
        config_lua(&dir, "config", config);
        let mut pty = Pty::start(&dir);
        for &(keys, want) in steps {
            pty.send(keys);
            let before = pty.expect(&want.replace('@', DRAWN).replace('^', head));
            assert!(!before.contains("\x1b]0;P"), "{keys:?}: {before:?}");
            assert!(!before.contains(['\u{7f}', '\u{9b}']), "{keys:?}: {before:?}");
        }
        pty.finish();
    }
}

/// Keys typed before the first prompt (during the terminal query and the startup) are drawn, with
/// the menu of a Tab.
#[test]
fn keys_typed_at_startup_are_drawn() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.0.join("docs")).expect("folder");
    for name in ["xa1", "xa2"] {
        fs::write(dir.0.join("docs").join(name), "").expect("file");
    }
    let mut pty = Pty::start_as(&dir, PSH, &[("TERM", "xterm")]);
    pty.send("ls docs/x\t\t");
    pty.expect("\r\n\x1b[1;4mdocs/xa\x1b[22;24m1  \x1b[1;4mdocs/xa\x1b[22;24m2");
    type_(&mut pty, "\x15", "\x1b[J");
    assert_eq!(pty.finish(), 0);
}

/// How many times the kernel put psh to sleep and woke it for a reason of its own (a timer, a
/// signal, a key): a shell that polls with a time limit counts up while it waits.
fn wakeups(pty: &Pty) -> u64 {
    let status = fs::read_to_string(format!("/proc/{}/status", pty.pid())).expect("process status");
    let line = status.lines().find_map(|l| l.strip_prefix("voluntary_ctxt_switches:"));
    line.expect("a switches line").trim().parse().expect("a number")
}

/// The editor waits on one `poll` for keys and signals, so an idle prompt never wakes up.
#[test]
fn an_idle_prompt_does_not_wake_up() {
    let dir = TempDir::new();
    let mut pty = Pty::start(&dir);
    type_(&mut pty, "", "$ ");
    std::thread::sleep(std::time::Duration::from_millis(100));
    let before = wakeups(&pty);
    std::thread::sleep(std::time::Duration::from_millis(900));
    assert_eq!(wakeups(&pty), before);
    pty.finish();
}

/// OSC 133 marks the prompt (A), where the input starts (B), the output (C) and its end with
/// the status (D); OSC 7 gives the folder, percent-encoded, at each prompt. A `dumb` terminal gets
/// none of them.
#[test]
fn the_terminal_gets_semantic_marks_and_the_folder() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.0.join("a b")).expect("folder");
    let host = nix::unistd::gethostname().expect("host name");
    let here = format!(
        "file://{}{}",
        host.to_string_lossy(),
        dir.0.canonicalize().expect("path").display()
    );
    let mut pty = Pty::start_as(&dir, PSH, &[("TERM", "xterm")]);
    type_(&mut pty, "", &format!("\x1b]7;{here}\x07\x1b]133;A\x07"));
    type_(&mut pty, "", "$ \x1b]133;B\x07");
    let prompt = format!("\x1b]7;{here}\x07\x1b]133;A\x07$ \x1b]133;B\x07");
    type_(&mut pty, "echo hi\r", &format!("\r\n\x1b]133;C\x07hi\r\n\x1b]133;D;0\x07{prompt}"));
    let moved = format!("\x1b]133;D;1\x07\x1b]7;{here}/a%20b\x07\x1b]133;A\x07$ ");
    type_(&mut pty, "cd 'a b'; false\r", &format!("\x1b]133;C\x07{moved}"));
    assert_eq!(pty.finish(), 1);

    let mut dumb = Pty::start(&dir);
    dumb.expect("$ ");
    dumb.send("echo hi\r");
    assert!(!dumb.expect("hi\r\n$ ").contains("\x1b]"));
    dumb.finish();
}

/// The time from the start of psh to its first prompt, the median of 21 starts, with a
/// `config.lua` of 50 lines: 20 variables, 25 aliases and 5 runs of shell code with no fork. It is a
/// timing, so `make test` skips it; `make bench` runs it in release.
#[test]
#[ignore = "a timing that depends on the load; `make bench` runs it"]
fn start_to_the_first_prompt() {
    let config = (0..50).map(|n| match n {
        0..20 => format!("psh.env.VAR{n} = 'value {n}'\n"),
        20..45 => format!("psh.alias('alias{n}', 'ls -l {n}')\n"),
        _ => format!("psh.run('run{n}=1; echo $run{n}')\n"),
    });
    let config: String = config.collect();
    let mut times = Vec::new();
    for _ in 0..21 {
        let dir = TempDir::new();
        config_lua(&dir, "config", &config);
        let start = std::time::Instant::now();
        let mut pty = Pty::start_as(&dir, PSH, &[("TERM", "xterm")]);
        // The answers of a terminal that has the kitty keyboard protocol: the flags, then the device
        // attributes that end the query, so that psh does not wait for them.
        pty.send("\x1b[?0u\x1b[?62;c");
        pty.expect("$ \x1b]133;B\x07");
        times.push(start.elapsed());
        pty.finish();
    }
    times.sort();
    eprintln!(
        "start to the first prompt: {:?}",
        times.get(times.len() / 2).copied().unwrap_or_default()
    );
}

/// An asynchronous list in an interactive shell with job control writes `[number] pid` (XCU 2.9.3.1);
/// with `set +m` or in a script it writes nothing.
#[test]
fn async_list_reports_its_job() {
    let dir = TempDir::new();
    let mut pty = Pty::start(&dir);
    pty.expect("$ ");
    let reports = |text: &str| {
        text.split("\r\n").any(|l| {
            l.strip_prefix("[1] ")
                .is_some_and(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
        })
    };
    pty.send("sleep 1 &\r");
    let line = pty.expect("\r\n$ ");
    assert!(reports(&line), "{line:?}");
    pty.send("set +m; sleep 0 &\r");
    let quiet = pty.expect("\r\n$ ");
    assert!(!quiet.contains("[1]"), "{quiet:?}");
    pty.finish();
}
