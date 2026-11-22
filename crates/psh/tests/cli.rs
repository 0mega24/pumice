//! Tests of the psh binary: options, standard input and the invocation errors.

#![cfg(test)]

#[expect(dead_code, reason = "each test file uses a part of the helpers")]
mod common;

use common::{psh_stdin, stderr, stdout};
use std::process::{Command, Stdio};

const VERSION: &str = concat!("psh (pumice) ", env!("CARGO_PKG_VERSION"), "\n");

/// Arguments, standard input, exact standard output, exit status, text in standard error.
type Case = (&'static [&'static str], &'static [u8], &'static str, i32, &'static str);

#[test]
fn invocation() {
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
        (&["-i"], b"echo a\n", "", 2, "psh: interactive mode is not available yet\n"),
        (&["-"], b"echo x\n", "x\n", 0, ""),
        (&["--"], b"echo y\n", "y\n", 0, ""),
        (&["-c", "--", "echo hi"], b"", "hi\n", 0, ""),
        (&["--", "-c"], b"", "", 127, ""),
        (&["-c", "echo hi", "name", "a", "b"], b"", "hi\n", 0, ""),
        (&["-Cc", "echo hi"], b"", "hi\n", 0, ""),
        (&["-C", "+C", "-c", "echo hi"], b"", "hi\n", 0, ""),
        (&["-sC"], b"echo hi\n", "hi\n", 0, ""),
        (&[], b"echo 123\\\n456\n", "123456\n", 0, ""),
        (&[], b"echo a \\\n\\\nb\n", "a b\n", 0, ""),
        (&[], b"case a i\\\nn a) echo y;; esac\n", "y\n", 0, ""),
        (&[], b"echo $LINENO\n\necho $LINENO\n", "1\n3\n", 0, ""),
        (&["-c", "echo $LINENO\necho ${LINENO}"], b"", "1\n2\n", 0, ""),
        (&[], b"command exec 3<<E\nhere\nE\ncat <&3\n", "here\n", 0, ""),
        (&[], b"command exec 3</no/such; echo $?\n", "2\n", 0, "No such file"),
        (&[], b"a=$(echo hi >&3) 3>&1 true; echo ${a-unset}\n", "hi\nunset\n", 0, ""),
        (&["-Z", "echo hi"], b"", "", 2, "psh: -Z: option not supported yet\n"),
        (&["+Z", "echo hi"], b"", "", 2, "psh: +Z: option not supported yet\n"),
        (&["-ec", "echo hi"], b"", "hi\n", 0, ""),
        (&["+u", "-c", "echo hi"], b"", "hi\n", 0, ""),
        (&["-o", "echo hi"], b"", "", 2, "psh: -o: bad option name\n"),
        (&["+o"], b"", "", 2, "psh: +o: bad option name\n"),
        (&["-o", "errexit", "-o", "pipefail", "-c", "echo $-"], b"", "e\n", 0, ""),
        (&["+o", "monitor", "+m", "+i", "-c", "echo $-"], b"", "\n", 0, ""),
        (&["-m", "-o", "ignoreeof", "-c", "echo $-"], b"", "m\n", 0, ""),
        (&["-s", "+o", "vi"], b"set -o | grep -c ' off'\n", "18\n", 0, ""),
        (&["-cZ", "echo hi"], b"", "", 2, "psh: -Z: option not supported yet\n"),
        (&["-c"], b"", "", 2, "psh: -c: option requires an argument\n"),
        (&["/nonexistent/psh-script"], b"", "", 127, ""),
    ];
    for &(args, input, want_out, want_status, want_err) in cases {
        let out = psh_stdin(args, input);
        let what = format!("{args:?} with {:?}", String::from_utf8_lossy(input));
        assert_eq!(stdout(&out), want_out, "stdout of {what}");
        assert_eq!(out.status.code(), Some(want_status), "status of {what}");
        assert!(stderr(&out).contains(want_err), "stderr of {what}: {}", stderr(&out));
    }
}

#[test]
fn terminal_on_stdin_is_an_error() {
    let Ok(out) = Command::new("script")
        .args(["-qec", common::PSH, "/dev/null"])
        .stdin(Stdio::null())
        .output()
    else {
        return; // `script` is not installed
    };
    assert!(stdout(&out).contains("interactive mode is not available yet"), "{}", stdout(&out));
    assert_eq!(out.status.code(), Some(2), "status");
}

#[test]
fn startup_variables() {
    let ppid = psh_stdin(&["-c", "echo $PPID"], b"");
    assert_eq!(stdout(&ppid), format!("{}\n", std::process::id()), "PPID");

    let dir = common::TempDir::new();
    let link = dir.0.join("link");
    std::os::unix::fs::symlink(&dir.0, &link).expect("symlink");
    let physical = dir.0.canonicalize().expect("canonical path");
    let link = link.to_str().expect("UTF-8 path");
    let physical = physical.to_str().expect("UTF-8 path");
    let cases = [
        (link.to_owned(), link),
        ("/".to_owned(), physical),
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
}
