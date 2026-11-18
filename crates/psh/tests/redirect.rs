//! Tests of redirections and here documents through the psh binary, for what a suite case of
//! tests/posix can not show: noclobber, file modes, descriptors above 9, limits and messages.

#![cfg(test)]

#[expect(dead_code, reason = "each test file uses a part of the helpers")]
mod common;

use common::{PSH, Row, TempDir, check_rows, run_in, run_limited, run_with, stderr, stdout};
use std::fs;
use std::process::Command;

#[test]
fn errors_of_redirections() {
    let rows: &[Row] = &[
        ("echo a >&7; echo after", "after\n", 0, "psh: line 1:"),
        ("echo a >&7", "", 2, ""),
        ("echo a >&x; echo after", "after\n", 0, "x: bad fd number"),
        ("echo a >&1x", "", 2, ""),
        ("echo a >&4294967295", "", 2, ""),
        ("echo a 4294967295>f", "", 2, "bad fd number"),
        ("echo a >&-; echo after", "after\n", 0, ""),
        ("echo a >/dev/null; echo ok", "ok\n", 0, ""),
        ("cat <nope; echo after", "after\n", 0, "psh: line 1: nope: No such file or directory"),
        ("cat <nope", "", 2, ""),
        ("{ echo no; } >/nonexistent/x; echo after", "after\n", 0, ""),
        ("{ echo no; } >/nonexistent/x", "", 2, ""),
        ("<nope; echo after", "after\n", 0, ""),
        (": <nope; echo after", "", 2, ""),
        ("exec <nope; echo after", "", 2, ""),
        ("exit 3 <nope; echo after", "", 2, ""),
        (": 7>f; echo a >&7", "", 2, ""), // fd 7 is closed again after the command
        ("cat <<EOF\n$x\nEOF\n", "", 2, "parameter expansion: not supported yet"),
        ("cat <<EOF\n$(x)\nEOF\n", "", 2, "command substitution: not supported yet"),
        ("cat <<EOF\n`x`\nEOF\n", "", 2, "command substitution: not supported yet"),
        ("cat <<EOF\n$((1))\nEOF\n", "", 2, "arithmetic expansion: not supported yet"),
        ("echo a >$x", "", 2, "parameter expansion: not supported yet"),
    ];
    check_rows(&[], rows);
}

// dash has no descriptor above 9, so these are not suite cases. A saved copy of a descriptor
// uses a high number that a script can not name.
#[test]
fn saved_copies_are_not_visible_to_the_script() {
    let rows: &[Row] = &[
        ("{ echo a; } >f 10>g 11>h; cat f", "a\n", 0, ""),
        ("echo a >f; { cat; } <f 10>g; echo b", "a\nb\n", 0, ""),
        ("{ echo a; } 10>g >&10; cat g", "a\n", 0, ""),
        (": >f 10>g 11>h 12>i; echo x", "x\n", 0, ""),
        ("{ exec 10>f; echo x; } >out; cat out; echo y >&10; cat f", "x\ny\n", 0, ""),
        ("{ exec 100>f; } >out; echo no", "", 2, ""),
        ("{ echo a; } >f 100>g; cat f", "a\n", 0, ""), // the copy of 1 skips the target 100
        ("exec 100>&-; : >&100 1>f; echo no", "", 2, "100: bad fd number"),
    ];
    check_rows(&[], rows);
    let out =
        run_in(&TempDir::new(), &[], "exec 10>&- 100>&-; { :; } >&10; { :; } >&100; echo after");
    assert_eq!(stdout(&out), "after\n", "both groups fail, the shell continues");
    assert_eq!(stderr(&out).lines().count(), 2, "one error each: {}", stderr(&out));
}

#[test]
fn saves_use_low_numbers_under_a_low_descriptor_limit() {
    let out = run_limited("-n 50", ": >f; echo ok");
    assert_eq!(stdout(&out), "ok\n", "{}", stderr(&out));
    let tight = run_limited("-n 8", ": >f; echo no");
    assert_eq!(tight.status.code(), Some(2), "no number for a copy");
    assert_eq!(stdout(&tight), "", "the shell exits");
}

#[test]
fn noclobber_stops_output_to_a_regular_file() {
    let dir = TempDir::new();
    let out = run_in(&dir, &["-C"], "echo a >f; echo b >f; cat f");
    assert_eq!(stdout(&out), "a\n", "stdout");
    assert!(stderr(&out).contains("f: File exists"), "{}", stderr(&out));
    let forced = run_in(&dir, &["-C"], "echo c >|f; echo d >>f; cat f");
    assert_eq!(stdout(&forced), "c\nd\n", ">| and >> ignore noclobber");
    let device = run_in(&dir, &["-C"], "echo a >/dev/null; echo ok");
    assert_eq!((stdout(&device).as_str(), stderr(&device).as_str()), ("ok\n", ""), "a device");
}

#[test]
fn a_new_file_has_mode_0666_minus_the_umask() {
    let dir = TempDir::new();
    let out = run_with(
        Command::new("sh")
            .args(["-c", "umask 027; \"$0\" -c ': >g'; ls -l g | cut -c1-10", PSH])
            .current_dir(&dir.0),
    );
    assert_eq!(stdout(&out), "-rw-r-----\n", "mode of g");
}

#[test]
fn a_large_here_document_does_not_block() {
    let line = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcde\n";
    let body = line.repeat(16_384);
    let dir = TempDir::new();
    fs::write(dir.0.join("big.sh"), format!("wc -c <<EOF\n{body}EOF\n")).expect("script");
    let out = run_with(
        Command::new("timeout").args(["-s", "KILL", "5", PSH, "big.sh"]).current_dir(&dir.0),
    );
    assert_eq!(stdout(&out).trim(), "1048576", "bytes read");
}
