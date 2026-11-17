//! Tests of redirections and here documents through the psh binary.

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::process::{Command, Output, Stdio};
    use std::sync::atomic::{AtomicUsize, Ordering};

    const PSH: &str = env!("CARGO_BIN_EXE_psh");

    /// A new empty folder that is removed when the value is dropped.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("psh-redir-{}-{n}", std::process::id()));
            fs::create_dir_all(&path).expect("temp folder");
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            drop(fs::remove_dir_all(&self.0));
        }
    }

    /// Runs `psh args... script` in a fresh folder. A hung command fails the test after 5 s.
    fn run_in(dir: &TempDir, flags: &[&str], script: &str) -> Output {
        Command::new("timeout")
            .args(["-s", "KILL", "5", PSH])
            .args(flags)
            .args(["-c", script])
            .current_dir(&dir.0)
            .stdin(Stdio::null())
            .output()
            .expect("psh must start")
    }

    fn stdout(out: &Output) -> String {
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    fn stderr(out: &Output) -> String {
        String::from_utf8_lossy(&out.stderr).into_owned()
    }

    /// Checks the stdout and the exit status of `psh -c script`.
    fn check(script: &str, want_stdout: &str, want_status: i32) {
        let out = run_in(&TempDir::new(), &[], script);
        assert_eq!(stdout(&out), want_stdout, "stdout of {script:?}");
        assert_eq!(out.status.code(), Some(want_status), "status of {script:?}");
    }

    #[test]
    fn output_then_input() {
        check("echo a >f; cat <f", "a\n", 0);
    }

    #[test]
    fn output_truncates_and_append_appends() {
        check("echo aaa >f; echo b >f; cat f", "b\n", 0);
        check("echo a >f; echo b >>f; cat f", "a\nb\n", 0);
        check("echo a >>f; cat f", "a\n", 0);
    }

    #[test]
    fn a_number_before_the_operator_picks_the_descriptor() {
        check("echo a 1>f; cat f", "a\n", 0);
        check("echo a >&2 2>f; cat f", "", 0);
        check("{ echo e >&2; } 2>f; cat f", "e\n", 0);
        check("cat 0<f 2>/dev/null; echo x 3>g; cat g", "x\n", 0);
    }

    #[test]
    fn a_target_is_a_file_name_with_no_splitting_of_quotes() {
        check("echo a >'a b'; cat <'a b'", "a\n", 0);
    }

    #[test]
    fn redirections_run_left_to_right() {
        check("{ echo e >&2; } 2>&1 >/dev/null | cat", "e\n", 0);
        check("{ echo e >&2; } >/dev/null 2>&1 | cat", "", 0);
    }

    #[test]
    fn read_write_opens_for_both_and_keeps_content() {
        check("echo abc >f; cat 0<>f", "abc\n", 0);
        check("echo abc >f; { echo X >&3; } 3<>f; cat f", "X\nc\n", 0);
        check("echo a 3<>new; cat new", "a\n", 0);
    }

    #[test]
    fn duplicating_input_reads_the_other_descriptor() {
        check("echo a >f; cat 3<f <&3", "a\n", 0);
    }

    #[test]
    fn duplicating_a_descriptor_that_is_closed_fails() {
        let out = run_in(&TempDir::new(), &[], "echo a >&7; echo after");
        assert_eq!(stdout(&out), "after\n", "the shell continues");
        assert!(stderr(&out).contains("psh: line 1:"), "{}", stderr(&out));
        let out2 = run_in(&TempDir::new(), &[], "echo a >&7");
        assert_eq!(out2.status.code(), Some(2), "status");
    }

    #[test]
    fn a_word_that_is_not_a_number_fails_as_a_descriptor() {
        let out = run_in(&TempDir::new(), &[], "echo a >&x; echo after");
        assert_eq!(stdout(&out), "after\n", "stdout");
        assert!(
            stderr(&out).contains("x: bad fd number"),
            "{}",
            stderr(&out)
        );
        let out2 = run_in(&TempDir::new(), &[], "echo a >&1x");
        assert_eq!(out2.status.code(), Some(2), "status");
        assert_eq!(stdout(&out2), "", "stdout");
        let out3 = run_in(&TempDir::new(), &[], "echo a >&4294967295");
        assert_eq!(out3.status.code(), Some(2), "a number that is too large");
    }

    #[test]
    fn a_number_that_is_too_large_for_the_target_fails() {
        let out = run_in(&TempDir::new(), &[], "echo a 4294967295>f");
        assert_eq!(out.status.code(), Some(2), "status");
        assert!(stderr(&out).contains("bad fd number"), "{}", stderr(&out));
    }

    #[test]
    fn closing_a_descriptor_makes_a_write_fail() {
        let out = run_in(&TempDir::new(), &[], "echo a >&-; echo after");
        assert_eq!(
            stdout(&out),
            "after\n",
            "the descriptor is back after the command"
        );
        check("cat <&- 2>/dev/null; echo x", "x\n", 0);
        let out2 = run_in(&TempDir::new(), &[], "cat 0<&- 2>&1");
        assert_ne!(out2.status.code(), Some(0), "cat has no input");
    }

    #[test]
    fn closing_a_closed_descriptor_is_not_an_error() {
        check("echo a 5>&-; echo b 5<&-", "a\nb\n", 0);
    }

    #[test]
    fn noclobber_stops_output_to_a_regular_file() {
        let dir = TempDir::new();
        let out = run_in(&dir, &["-C"], "echo a >f; echo b >f; cat f");
        assert_eq!(stdout(&out), "a\n", "stdout");
        assert!(stderr(&out).contains("f: File exists"), "{}", stderr(&out));
        let out2 = run_in(&dir, &["-C"], "echo c >|f; echo d >>f; cat f");
        assert_eq!(stdout(&out2), "c\nd\n", ">| and >> ignore noclobber");
    }

    #[test]
    fn noclobber_allows_output_to_a_file_that_is_not_regular() {
        let out = run_in(&TempDir::new(), &["-C"], "echo a >/dev/null; echo ok");
        assert_eq!(stdout(&out), "ok\n", "stdout");
        assert_eq!(stderr(&out), "", "stderr");
    }

    #[test]
    fn without_noclobber_output_truncates() {
        check("echo a >f; echo b >f; cat f", "b\n", 0);
    }

    #[test]
    fn a_new_file_has_mode_0666_minus_the_umask() {
        let dir = TempDir::new();
        let out = run_in(&dir, &[], ": >f");
        assert_eq!(out.status.code(), Some(0), "status");
        let out2 = Command::new("sh")
            .args([
                "-c",
                "umask 027; \"$0\" -c ': >g'; ls -l g | cut -c1-10",
                PSH,
            ])
            .current_dir(&dir.0)
            .output()
            .expect("sh must start");
        assert_eq!(stdout(&out2), "-rw-r-----\n", "mode of g");
    }

    #[test]
    fn a_missing_input_file_fails_the_command_only() {
        let out = run_in(&TempDir::new(), &[], "cat <nope; echo after");
        assert_eq!(stdout(&out), "after\n", "stdout");
        assert!(
            stderr(&out).contains("psh: line 1: nope: No such file or directory"),
            "{}",
            stderr(&out)
        );
        let out2 = run_in(&TempDir::new(), &[], "cat <nope");
        assert_eq!(out2.status.code(), Some(2), "status");
    }

    #[test]
    fn a_failed_redirection_on_a_group_has_status_2_and_the_shell_continues() {
        let out = run_in(
            &TempDir::new(),
            &[],
            "{ echo no; } >/nonexistent/x; echo after",
        );
        assert_eq!(stdout(&out), "after\n", "stdout");
        let out2 = run_in(&TempDir::new(), &[], "{ echo no; } >/nonexistent/x");
        assert_eq!(out2.status.code(), Some(2), "status");
    }

    #[test]
    fn a_failed_redirection_on_a_command_with_no_word_continues() {
        let out = run_in(&TempDir::new(), &[], "<nope; echo after");
        assert_eq!(stdout(&out), "after\n", "stdout");
    }

    #[test]
    fn a_failed_redirection_on_a_special_builtin_exits_the_shell() {
        for script in [
            ": <nope; echo after",
            "exec <nope; echo after",
            "exit 3 <nope; echo after",
        ] {
            let out = run_in(&TempDir::new(), &[], script);
            assert_eq!(stdout(&out), "", "stdout of {script:?}");
            assert_eq!(out.status.code(), Some(2), "status of {script:?}");
        }
    }

    #[test]
    fn a_command_that_is_not_special_does_not_run_after_a_failed_redirection() {
        check("echo no >/nonexistent/x; echo after", "after\n", 0);
    }

    #[test]
    fn a_redirection_on_a_subshell_stays_in_the_subshell() {
        check("(echo a; echo b) >f; cat f", "a\nb\n", 0);
        check("(echo a) >f; echo b; cat f", "b\na\n", 0);
        check("(cat) <f 2>/dev/null; echo x", "x\n", 0);
    }

    #[test]
    fn a_redirection_on_a_group_is_undone_after_it() {
        check("{ echo a; echo b; } >f; echo c; cat f", "c\na\nb\n", 0);
        check("echo a >f; { cat; } <f; echo b", "a\nb\n", 0);
    }

    #[test]
    fn a_command_with_only_a_redirection_creates_the_file() {
        check(">f; cat f; echo x", "x\n", 0);
        check("echo a >f; >f; cat f", "", 0);
        check("echo a >f; <f; echo b", "b\n", 0);
    }

    #[test]
    fn a_builtin_gets_its_redirections_and_then_loses_them() {
        check(": >f; echo a; cat f", "a\n", 0);
        check("echo a >f; : <f; echo ok", "ok\n", 0);
    }

    #[test]
    fn a_closed_descriptor_is_closed_again_after_the_command() {
        let out = run_in(&TempDir::new(), &[], ": 7>f; echo a >&7");
        assert_eq!(stdout(&out), "", "stdout");
        assert_eq!(out.status.code(), Some(2), "fd 7 is closed again");
    }

    #[test]
    fn a_saved_copy_does_not_use_a_number_that_a_redirection_targets() {
        check("{ echo a; } >f 10>g 11>h; cat f", "a\n", 0);
        check("echo a >f; { cat; } <f 10>g; echo b", "a\nb\n", 0);
        check("{ echo a; } 10>g >&10; cat g", "a\n", 0);
        check(": >f 10>g 11>h 12>i; echo x", "x\n", 0);
    }

    #[test]
    fn several_redirections_of_one_descriptor_restore_the_first_state() {
        check(
            "echo a >f; { echo b; } >g >h; echo c; cat g; cat h",
            "c\nb\n",
            0,
        );
    }

    #[test]
    fn exec_without_a_command_keeps_its_redirections() {
        check("exec 3>f; echo a >&3; echo b >&3; cat f", "a\nb\n", 0);
        check("exec 3>&1 >f; echo a; exec >&3; cat f", "a\n", 0);
    }

    #[test]
    fn an_exec_descriptor_is_inherited_by_later_commands() {
        check("exec 3>f; sh -c 'echo a >&3'; cat f", "a\n", 0);
    }

    #[test]
    fn exec_with_a_command_applies_the_redirections_to_it() {
        check("exec echo a >f; echo no", "", 0);
        check("echo b >g; exec cat <g", "b\n", 0);
    }

    #[test]
    fn a_here_document_is_the_input() {
        check("cat <<EOF\nhi\nthere\nEOF\n", "hi\nthere\n", 0);
    }

    #[test]
    fn an_empty_here_document_is_empty_input() {
        check("cat <<EOF\nEOF\n", "", 0);
    }

    #[test]
    fn a_quoted_delimiter_keeps_the_body_as_it_is() {
        check("cat <<'EOF'\na $x `y` \\n\nEOF\n", "a $x `y` \\n\n", 0);
    }

    #[test]
    fn a_backslash_in_an_unquoted_body_escapes_dollar_backquote_and_backslash() {
        check(
            "cat <<EOF\n\\$x \\`y\\` \\\\ \\n\nEOF\n",
            "$x `y` \\ \\n\n",
            0,
        );
    }

    #[test]
    fn a_here_document_with_a_dash_removes_leading_tabs() {
        check("cat <<-EOF\n\t\tone\n\ttwo\n\tEOF\n", "one\ntwo\n", 0);
    }

    #[test]
    fn a_here_document_can_have_another_descriptor() {
        check("cat 3<<EOF <&3\nx\nEOF\n", "x\n", 0);
    }

    #[test]
    fn a_here_document_on_a_group_and_a_subshell() {
        check("{ cat; } <<EOF\na\nEOF\n", "a\n", 0);
        check("(cat) <<EOF\nb\nEOF\n", "b\n", 0);
    }

    #[test]
    fn a_here_document_in_a_pipeline_stage() {
        check("cat <<EOF | tr a b\naaa\nEOF\n", "bbb\n", 0);
    }

    #[test]
    fn two_here_documents_on_one_line() {
        check("cat <<A; cat <<B\na\nA\nb\nB\n", "a\nb\n", 0);
    }

    #[test]
    fn a_large_here_document_does_not_block() {
        let line = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcde\n";
        let body = line.repeat(16_384);
        assert_eq!(body.len(), 1 << 20, "1 MB body");
        let dir = TempDir::new();
        fs::write(dir.0.join("big.sh"), format!("wc -c <<EOF\n{body}EOF\n")).expect("script");
        let out = Command::new("timeout")
            .args(["-s", "KILL", "5", PSH, "big.sh"])
            .current_dir(&dir.0)
            .stdin(Stdio::null())
            .output()
            .expect("psh must start");
        assert_eq!(stdout(&out).trim(), "1048576", "bytes read");
    }

    #[test]
    fn an_expansion_in_a_here_document_is_not_supported_yet() {
        for (script, feature) in [
            ("cat <<EOF\n$x\nEOF\n", "parameter expansion"),
            ("cat <<EOF\n$(x)\nEOF\n", "command substitution"),
            ("cat <<EOF\n`x`\nEOF\n", "command substitution"),
            ("cat <<EOF\n$((1))\nEOF\n", "arithmetic expansion"),
        ] {
            let out = run_in(&TempDir::new(), &[], script);
            assert_eq!(out.status.code(), Some(2), "status of {script:?}");
            assert!(
                stderr(&out).contains(&format!("{feature}: not supported yet")),
                "{script:?}: {}",
                stderr(&out)
            );
        }
    }

    #[test]
    fn a_target_that_needs_expansion_is_not_supported_yet() {
        let out = run_in(&TempDir::new(), &[], "echo a >$x");
        assert_eq!(out.status.code(), Some(2), "status");
        assert!(stderr(&out).contains("parameter expansion: not supported yet"));
    }

    #[test]
    fn a_script_fd_above_nine_does_not_take_a_saved_copy() {
        check(
            "{ exec 10>f; echo x; } >out; cat out; echo y >&10; cat f",
            "x\ny\n",
            0,
        );
    }

    #[test]
    fn a_saved_copy_is_not_a_dup_source() {
        let out = run_in(
            &TempDir::new(),
            &[],
            "{ :; } >&10; { :; } >&100; echo after",
        );
        assert_eq!(
            stdout(&out),
            "after\n",
            "both groups fail, the shell continues"
        );
        assert_eq!(
            stderr(&out).lines().count(),
            2,
            "one error each: {}",
            stderr(&out)
        );
        assert!(
            stderr(&out).contains("100: bad fd number"),
            "{}",
            stderr(&out)
        );
        check(": >&100 1>f; echo no", "", 2);
    }

    #[test]
    fn a_saved_copy_is_not_a_target() {
        check("{ exec 100>f; } >out; echo no", "", 2);
    }

    /// Runs `script` with the descriptor limit `limit`.
    fn run_limited(limit: u32, script: &str) -> Output {
        let dir = TempDir::new();
        Command::new("bash")
            .args(["-c", "ulimit -n \"$1\" && exec \"$0\" -c \"$2\"", PSH])
            .arg(limit.to_string())
            .arg(script)
            .current_dir(&dir.0)
            .stdin(Stdio::null())
            .output()
            .expect("bash must start")
    }

    #[test]
    fn saves_use_low_numbers_under_a_low_descriptor_limit() {
        let out = run_limited(50, ": >f; echo ok");
        assert_eq!(stdout(&out), "ok\n", "{}", stderr(&out));
        let tight = run_limited(8, ": >f; echo no");
        assert_eq!(tight.status.code(), Some(2), "no number for a copy");
        assert_eq!(stdout(&tight), "", "the shell exits");
    }
}
