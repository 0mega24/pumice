//! Tests of the executor through the psh binary.

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output, Stdio};
    use std::sync::atomic::{AtomicUsize, Ordering};

    const PSH: &str = env!("CARGO_BIN_EXE_psh");

    /// Runs `psh -c script` with no input. A hung command fails the test after 5 s.
    fn run(script: &str) -> Output {
        run_with(Command::new("timeout").args(["-s", "KILL", "5", PSH, "-c", script]))
    }

    fn run_with(command: &mut Command) -> Output {
        command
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
        let out = run(script);
        assert_eq!(stdout(&out), want_stdout, "stdout of {script:?}");
        assert_eq!(out.status.code(), Some(want_status), "status of {script:?}");
    }

    /// A new empty folder that is removed when the value is dropped.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("psh-exec-{}-{n}", std::process::id()));
            fs::create_dir_all(&path).expect("temp folder");
            Self(path)
        }

        fn file(&self, name: &str, text: &str, mode: u32) -> PathBuf {
            let path = self.0.join(name);
            fs::write(&path, text).expect("write file");
            fs::set_permissions(&path, fs::Permissions::from_mode(mode)).expect("chmod");
            path
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            drop(fs::remove_dir_all(&self.0));
        }
    }

    fn path_with(dirs: &[&Path]) -> String {
        let mut parts: Vec<String> = dirs.iter().map(|d| d.display().to_string()).collect();
        parts.push(std::env::var("PATH").expect("PATH is set"));
        parts.join(":")
    }

    #[test]
    fn a_simple_command_gets_its_arguments() {
        check("printf '[%s]' a b", "[a][b]", 0);
    }

    #[test]
    fn quotes_join_and_keep_text() {
        check(
            r#"printf '[%s]' "a  b" 'c' \d "x"'y'z "" ''"#,
            "[a  b][c][d][xyz][][]",
            0,
        );
    }

    #[test]
    fn dollar_single_quotes_decode_escapes_into_one_field() {
        check(
            r"printf '[%s]' $'a\tb  c\x41\101' $'' x$'\n'y",
            "[a\tb  cAA][][x\ny]",
            0,
        );
    }

    #[test]
    fn dollar_single_quotes_cut_the_argument_at_nul() {
        check(r"printf '[%s]' $'a\0b'", "[a]", 0);
    }

    #[test]
    fn backslash_in_double_quotes_escapes_some_characters() {
        check(r#"printf '%s' "a\"b\$c\\d\e""#, r#"a"b$c\d\e"#, 0);
    }

    #[test]
    fn an_empty_command_name_is_not_found() {
        check("''", "", 127);
    }

    #[test]
    fn a_pipeline_connects_output_to_input() {
        check("printf 'b\\na\\n' | sort", "a\nb\n", 0);
        check("echo abc | tr a-c A-C | tr -d B", "AC\n", 0);
    }

    #[test]
    fn a_pipeline_has_the_status_of_its_last_command() {
        check("false | true", "", 0);
        check("true | false", "", 1);
    }

    #[test]
    fn a_pipeline_stage_that_is_a_group_sees_end_of_file() {
        check("echo a | { cat; } | cat", "a\n", 0);
    }

    #[test]
    fn a_writer_stops_when_its_reader_exits() {
        let out = run("{ yes; } | head -n 1");
        assert_eq!(stdout(&out), "y\n", "stdout");
        assert_eq!(out.status.code(), Some(0), "status");
        assert_eq!(stderr(&out), "", "SIGPIPE stops yes with no message");
    }

    #[test]
    fn a_pipeline_works_when_standard_input_is_closed() {
        let out = run_with(Command::new("sh").args(["-c", "\"$0\" -c 'echo a | cat' <&-", PSH]));
        assert_eq!(stdout(&out), "a\n", "stdout");
    }

    #[test]
    fn bang_negates_the_status() {
        check("! true", "", 1);
        check("! false", "", 0);
        check("! (exit 3)", "", 0);
        check("! true | false", "", 0);
    }

    #[test]
    fn and_or_lists_run_by_the_status() {
        check("false || echo ok", "ok\n", 0);
        check("true || echo no", "", 0);
        check("true && echo yes", "yes\n", 0);
        check("false && echo no", "", 1);
        check("false && echo a || echo b", "b\n", 0);
        check("true || false && echo c", "c\n", 0);
    }

    #[test]
    fn a_list_runs_each_command_and_has_the_last_status() {
        check("echo a; echo b", "a\nb\n", 0);
        check("true; false", "", 1);
        check("false; true", "", 0);
    }

    #[test]
    fn a_subshell_exit_does_not_exit_the_shell() {
        check("(exit 3)", "", 3);
        check("(exit 3); echo after", "after\n", 0);
        check("(echo in; exit 1) || echo failed", "in\nfailed\n", 0);
    }

    #[test]
    fn a_group_runs_in_the_shell() {
        check("{ echo a; echo b; }", "a\nb\n", 0);
        check("{ exit 4; }; echo no", "", 4);
    }

    #[test]
    fn a_background_list_reads_dev_null() {
        let mut child = Command::new(PSH)
            .args(["-c", "cat &"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("psh must start");
        let written = child.stdin.take().expect("stdin").write_all(b"x");
        // psh can exit before anyone reads the input.
        if let Err(err) = written {
            assert_eq!(
                err.kind(),
                std::io::ErrorKind::BrokenPipe,
                "write to psh: {err}"
            );
        }
        let out = child.wait_with_output().expect("wait");
        assert_eq!(stdout(&out), "", "background cat does not read psh input");
    }

    #[test]
    fn a_background_list_has_status_zero() {
        check("false &", "", 0);
        check("true; exit 3 & false", "", 1);
    }

    #[test]
    fn a_background_list_ignores_interrupts() {
        check("sh -c 'kill -INT $$; echo survived' &", "survived\n", 0);
    }

    #[test]
    fn a_signal_gives_128_plus_its_number() {
        check("sh -c 'kill -9 $$'", "", 137);
    }

    #[test]
    fn exit_uses_its_operand_modulo_256() {
        check("exit 7; echo no", "", 7);
        check("exit 300", "", 44);
        check("exit 0", "", 0);
    }

    #[test]
    fn exit_without_operand_uses_the_last_status() {
        check("false; exit", "", 1);
        check("true; exit", "", 0);
    }

    #[test]
    fn exit_with_a_bad_number_exits_with_two() {
        for script in ["exit x; echo no", "exit ''", "exit 1a", "exit -1"] {
            let out = run(script);
            assert_eq!(out.status.code(), Some(2), "status of {script:?}");
            assert_eq!(stdout(&out), "", "stdout of {script:?}");
            assert!(stderr(&out).contains("bad number"), "message of {script:?}");
        }
    }

    #[test]
    fn colon_does_nothing_and_succeeds() {
        check("false; : a b", "", 0);
    }

    #[test]
    fn exec_replaces_the_shell() {
        check("exec printf hi; echo no", "hi", 0);
    }

    #[test]
    fn exec_without_command_continues() {
        check("false; exec; echo yes", "yes\n", 0);
    }

    #[test]
    fn exec_of_a_missing_command_exits() {
        check("exec psh-no-such-command; echo no", "", 127);
        check("exec /; echo no", "", 126);
    }

    #[test]
    fn a_missing_command_has_status_127() {
        let out = run("psh-no-such-command; echo next");
        assert_eq!(stdout(&out), "next\n", "the shell continues");
        assert!(
            stderr(&out).contains("psh-no-such-command: not found"),
            "message"
        );
    }

    #[test]
    fn a_command_that_can_not_run_has_status_126() {
        let out = run("/");
        assert_eq!(out.status.code(), Some(126), "status");
        assert!(
            stderr(&out).ends_with("/: Permission denied\n"),
            "message: {}",
            stderr(&out)
        );
    }

    #[test]
    fn a_file_in_path_that_is_not_executable_has_status_126() {
        let dir = TempDir::new();
        drop(dir.file("tool", "exit 0\n", 0o644));
        let out = run_with(
            Command::new(PSH)
                .args(["-c", "tool"])
                .env("PATH", path_with(&[&dir.0])),
        );
        assert_eq!(out.status.code(), Some(126), "status");
    }

    #[test]
    fn the_search_takes_the_first_executable_in_path() {
        let a = TempDir::new();
        let b = TempDir::new();
        drop(a.file("tool", "#!/bin/sh\necho a\n", 0o644));
        drop(b.file("tool", "#!/bin/sh\necho b\n", 0o755));
        let out = run_with(
            Command::new(PSH)
                .args(["-c", "tool"])
                .env("PATH", path_with(&[&a.0, &b.0])),
        );
        assert_eq!(stdout(&out), "b\n", "the executable one");
    }

    #[test]
    fn an_empty_path_entry_is_the_current_folder() {
        let dir = TempDir::new();
        drop(dir.file("tool", "#!/bin/sh\necho here\n", 0o755));
        let path = format!(":{}", std::env::var("PATH").expect("PATH is set"));
        let out = run_with(
            Command::new(PSH)
                .args(["-c", "tool"])
                .env("PATH", path)
                .current_dir(&dir.0),
        );
        assert_eq!(stdout(&out), "here\n", "found in the current folder");
    }

    #[test]
    fn the_search_remembers_a_path() {
        let a = TempDir::new();
        let b = TempDir::new();
        let first = a.file("tool", "#!/bin/sh\necho a\n", 0o755);
        drop(b.file("tool", "#!/bin/sh\necho b\n", 0o755));
        let script = format!("tool; rm {}; tool", first.display());
        let out = run_with(
            Command::new(PSH)
                .args(["-c", &script])
                .env("PATH", path_with(&[&a.0, &b.0])),
        );
        assert_eq!(
            stdout(&out),
            "a\n",
            "the second run uses the remembered path"
        );
        assert_eq!(out.status.code(), Some(127), "and the file is gone");
    }

    #[test]
    fn a_file_with_no_interpreter_runs_as_a_script() {
        let dir = TempDir::new();
        let script = dir.file("plain", "echo one\nexit 5\n", 0o755);
        check(&script.display().to_string(), "one\n", 5);
    }

    #[test]
    fn a_failed_fork_gives_status_two() {
        for script in ["(exit 0)", "true", "true | true", "true &"] {
            let out = run_with(Command::new("bash").args([
                "-c",
                "ulimit -u 1 && exec \"$0\" -c \"$1\"",
                PSH,
                script,
            ]));
            assert_eq!(out.status.code(), Some(2), "status of {script:?}");
            assert!(
                stderr(&out).contains("fork: "),
                "message of {script:?}: {}",
                stderr(&out)
            );
        }
    }

    #[test]
    fn a_syntax_error_stops_the_script_after_the_commands_before_it() {
        check("echo a\n)\necho b", "a\n", 2);
        check("echo a; )", "", 2);
    }

    #[test]
    fn an_error_names_its_line() {
        let out = run("\n\npsh-no-such-command");
        assert_eq!(
            stderr(&out),
            "psh: line 3: psh-no-such-command: not found\n",
            "message"
        );
        let syntax = run("true\n)");
        assert!(
            stderr(&syntax).starts_with("psh: line 2: syntax error: "),
            "{}",
            stderr(&syntax)
        );
    }

    #[test]
    fn a_feature_of_a_later_slice_is_an_error() {
        for (script, feature) in [
            ("echo $x; echo no", "parameter expansion"),
            ("echo \"$x\"", "parameter expansion"),
            ("echo $(true)", "command substitution"),
            ("echo \"`true`\"", "command substitution"),
            ("echo $((1))", "arithmetic expansion"),
            ("echo ~", "tilde expansion"),
            ("echo a*", "pathname expansion"),
            ("echo a?", "pathname expansion"),
            ("echo [ab]", "pathname expansion"),
            ("x=1", "variable assignment"),
            ("echo a >$x", "parameter expansion"),
            ("{ echo a; } >$x", "parameter expansion"),
            ("f() { :; }", "function definition"),
            ("for i in a; do :; done", "for loop"),
            ("case a in a) ;; esac", "case command"),
            ("if true; then :; fi", "if command"),
            ("while false; do :; done", "while loop"),
            ("until true; do :; done", "until loop"),
        ] {
            let out = run(script);
            assert_eq!(out.status.code(), Some(2), "status of {script:?}");
            assert_eq!(stdout(&out), "", "stdout of {script:?}");
            assert_eq!(
                stderr(&out),
                format!("psh: line 1: {feature}: not supported yet\n"),
                "message of {script:?}"
            );
        }
    }

    #[test]
    fn brackets_without_a_pattern_are_literal() {
        check("printf '%s' [ a ]", "[a]", 0);
        check("printf '%s' a]b[", "a]b[", 0);
        check("printf '%s' a\\~ \\~", "a~~", 0);
    }

    #[test]
    fn a_script_file_runs() {
        let dir = TempDir::new();
        let script = dir.file("s.sh", "echo one\nfalse\n", 0o644);
        let out = run_with(Command::new(PSH).arg(&script));
        assert_eq!(stdout(&out), "one\n", "stdout");
        assert_eq!(out.status.code(), Some(1), "status of the last command");
    }

    #[test]
    fn a_missing_script_file_has_status_127() {
        let out = run_with(Command::new(PSH).arg("/psh-no-such-file"));
        assert_eq!(out.status.code(), Some(127), "status");
        assert!(
            stderr(&out).contains("No such file or directory"),
            "message"
        );
    }

    #[test]
    fn a_script_that_can_not_be_read_has_status_126() {
        let out = run_with(Command::new(PSH).arg("/"));
        assert_eq!(out.status.code(), Some(126), "status");
    }

    #[test]
    fn a_script_that_is_not_utf8_has_status_2() {
        let dir = TempDir::new();
        let script = dir.0.join("bad.sh");
        fs::write(&script, b"echo \xff\n").expect("write");
        let out = run_with(Command::new(PSH).arg(&script));
        assert_eq!(out.status.code(), Some(2), "status");
        assert_eq!(stdout(&out), "", "nothing runs");
        assert!(stderr(&out).contains("not valid UTF-8"), "message");
    }

    #[test]
    fn a_binary_file_with_no_interpreter_has_status_126() {
        let dir = TempDir::new();
        let path = dir.0.join("bin");
        fs::write(&path, b"\x7fELF\xff\xfe\n").expect("write");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("chmod");
        let out = run(&path.display().to_string());
        assert_eq!(out.status.code(), Some(126), "status");
        assert!(
            stderr(&out).ends_with("/bin: cannot execute binary file\n"),
            "{}",
            stderr(&out)
        );
    }

    #[test]
    fn a_script_with_no_interpreter_that_can_not_be_read_has_status_126() {
        let dir = TempDir::new();
        let script = dir.file("plain", "echo one\n", 0o111);
        let out = run(&script.display().to_string());
        assert_eq!(out.status.code(), Some(126), "status");
        assert_eq!(stdout(&out), "", "stdout");
        assert!(
            stderr(&out).contains("Permission denied"),
            "{}",
            stderr(&out)
        );
    }

    #[test]
    fn a_failed_pipe_gives_status_two_after_the_started_commands() {
        // The first pipe fails at the lowest limit; one more descriptor lets it open, and then a
        // later pipe fails after a command has started.
        let mut failures = 0;
        for limit in 4..=10 {
            let out = run_with(Command::new("bash").args([
                "-c",
                "ulimit -n \"$1\" && exec \"$0\" -c 'true | true | true | true | true'",
                PSH,
                &limit.to_string(),
            ]));
            if stderr(&out).contains("pipe: ") {
                assert_eq!(
                    out.status.code(),
                    Some(2),
                    "status with {limit} descriptors"
                );
                failures += 1;
            }
        }
        assert!(failures >= 2, "a pipe failed after a command had started");
    }

    #[test]
    fn an_ignored_sigchld_does_not_lose_the_status() {
        let out = run_with(Command::new("bash").args([
            "-c",
            "trap '' CHLD; exec \"$0\" -c 'sh -c \"exit 3\"'",
            PSH,
        ]));
        assert_eq!(out.status.code(), Some(3), "{}", stderr(&out));
    }
}
