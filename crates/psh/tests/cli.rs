//! Tests of the psh binary.

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::process::{Command, Output, Stdio};

    fn psh(args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_psh"))
            .args(args)
            .output()
            .expect("psh must start")
    }

    fn psh_stdin(args: &[&str], input: &[u8]) -> Output {
        let mut child = Command::new(env!("CARGO_BIN_EXE_psh"))
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("psh must start");
        let written = child.stdin.take().expect("stdin is piped").write_all(input);
        // psh can exit before it reads all of the input, for example on a usage error.
        if let Err(err) = written {
            assert_eq!(
                err.kind(),
                std::io::ErrorKind::BrokenPipe,
                "write to psh: {err}"
            );
        }
        child.wait_with_output().expect("psh must end")
    }

    fn out(o: &Output) -> String {
        String::from_utf8_lossy(&o.stdout).into_owned()
    }

    fn err(o: &Output) -> String {
        String::from_utf8_lossy(&o.stderr).into_owned()
    }

    #[test]
    fn version_prints_name_and_version() {
        let out = psh(&["--version"]);
        assert_eq!(out.status.code(), Some(0), "--version must succeed");
        assert_eq!(
            String::from_utf8_lossy(&out.stdout),
            concat!("psh (pumice) ", env!("CARGO_PKG_VERSION"), "\n"),
            "--version output",
        );
    }

    #[test]
    fn unknown_argument_is_a_usage_error() {
        let out = psh(&["--nope"]);
        assert_eq!(out.status.code(), Some(2), "unknown argument must exit 2");
        assert!(out.stdout.is_empty(), "nothing on stdout");
        assert_eq!(
            String::from_utf8_lossy(&out.stderr),
            "psh: --nope: option not supported yet\n",
            "error text"
        );
    }

    #[test]
    fn no_arguments_exits_zero() {
        assert_eq!(psh(&[]).status.code(), Some(0), "no arguments must exit 0");
    }

    #[test]
    fn stdin_script_runs() {
        let o = psh_stdin(&[], b"echo a\n");
        assert_eq!(out(&o), "a\n", "stdout");
        assert_eq!(o.status.code(), Some(0), "status");
    }

    #[test]
    fn stdin_script_without_final_newline() {
        let o = psh_stdin(&[], b"echo a");
        assert_eq!(out(&o), "a\n", "stdout");
    }

    #[test]
    fn stdin_command_reads_rest_of_script() {
        let o = psh_stdin(&[], b"sh -c 'read x; echo got $x'\nhello\necho after\n");
        assert_eq!(out(&o), "got hello\nafter\n", "stdout");
    }

    #[test]
    fn stdin_multiline_command_and_blank_lines() {
        let o = psh_stdin(
            &["-s"],
            b"
# note
echo yes &&
echo and

# end
echo z
",
        );
        assert_eq!(out(&o), "yes\nand\nz\n", "stdout");
        assert_eq!(o.status.code(), Some(0), "status");
    }

    #[test]
    fn s_option_reads_stdin_despite_operands() {
        let o = psh_stdin(&["-s", "/nonexistent/psh-script"], b"echo a\n");
        assert_eq!(out(&o), "a\n", "stdout");
    }

    #[test]
    fn lone_plus_is_an_operand() {
        assert_eq!(psh(&["+"]).status.code(), Some(127), "+ is a file name");
    }

    #[test]
    fn stdin_status_is_that_of_last_command() {
        assert_eq!(psh_stdin(&[], b"exit 7\n").status.code(), Some(7), "exit");
        assert_eq!(
            psh_stdin(&[], b"sh -c 'exit 3'\n").status.code(),
            Some(3),
            "last"
        );
    }

    #[test]
    fn stdin_syntax_error_names_line_and_earlier_commands_ran() {
        let o = psh_stdin(&[], b"echo a\necho b\nfi\necho c\n");
        assert_eq!(out(&o), "a\nb\n", "commands before the error ran");
        assert_eq!(o.status.code(), Some(2), "status");
        assert!(
            err(&o).starts_with("psh: line 3: syntax error"),
            "stderr: {}",
            err(&o)
        );
    }

    #[test]
    fn stdin_incomplete_command_at_end_is_an_error() {
        let o = psh_stdin(&[], b"echo a\nif true\n");
        assert_eq!(out(&o), "a\n", "stdout");
        assert_eq!(o.status.code(), Some(2), "status");
        assert!(err(&o).contains("syntax error"), "stderr: {}", err(&o));
    }

    #[test]
    fn stdin_invalid_utf8_is_an_error() {
        let o = psh_stdin(&[], b"echo a\necho \xff\n");
        assert_eq!(out(&o), "a\n", "commands before ran");
        assert_eq!(o.status.code(), Some(2), "status");
        assert!(err(&o).starts_with("psh: line 2: "), "line: {}", err(&o));
        assert!(err(&o).contains("not valid UTF-8"), "stderr: {}", err(&o));
    }

    #[test]
    fn stdin_interactive_flag_is_not_available() {
        let o = psh_stdin(&["-i"], b"echo a\n");
        assert_eq!(o.status.code(), Some(2), "status");
        assert_eq!(
            err(&o),
            "psh: interactive mode is not available yet\n",
            "stderr"
        );
        assert!(o.stdout.is_empty(), "nothing ran");
    }

    #[test]
    fn terminal_on_stdin_is_an_error() {
        let Ok(o) = Command::new("script")
            .args(["-qec", env!("CARGO_BIN_EXE_psh"), "/dev/null"])
            .stdin(Stdio::null())
            .output()
        else {
            return; // `script` is not installed
        };
        assert!(
            String::from_utf8_lossy(&o.stdout).contains("interactive mode is not available yet"),
            "output: {}",
            out(&o)
        );
        assert_eq!(o.status.code(), Some(2), "status");
    }

    #[test]
    fn dash_ends_options_and_reads_stdin() {
        assert_eq!(out(&psh_stdin(&["-"], b"echo x\n")), "x\n", "single dash");
        assert_eq!(out(&psh_stdin(&["--"], b"echo y\n")), "y\n", "double dash");
    }

    #[test]
    fn double_dash_ends_options_before_operand() {
        assert_eq!(
            out(&psh(&["-c", "--", "echo hi"])),
            "hi\n",
            "operand after --"
        );
        assert_eq!(
            psh(&["--", "-c"]).status.code(),
            Some(127),
            "-c is a file name after --"
        );
    }

    #[test]
    fn command_string_accepts_name_and_arguments() {
        let o = psh(&["-c", "echo hi", "name", "a", "b"]);
        assert_eq!(out(&o), "hi\n", "stdout");
        assert_eq!(o.status.code(), Some(0), "status");
    }

    #[test]
    fn joined_letters_are_accepted() {
        assert_eq!(out(&psh(&["-Cc", "echo hi"])), "hi\n", "-Cc");
        assert_eq!(out(&psh(&["-C", "+C", "-c", "echo hi"])), "hi\n", "+C");
        assert_eq!(out(&psh_stdin(&["-sC"], b"echo hi\n")), "hi\n", "-sC");
    }

    #[test]
    fn unsupported_options_exit_two() {
        for (arg, text) in [
            ("-x", "-x"),
            ("+x", "+x"),
            ("-o", "-o"),
            ("+o", "+o"),
            ("-cx", "-x"),
        ] {
            let o = psh(&[arg, "echo hi"]);
            assert_eq!(o.status.code(), Some(2), "{arg} status");
            assert_eq!(
                err(&o),
                format!("psh: {text}: option not supported yet\n"),
                "{arg} text"
            );
        }
    }

    #[test]
    fn missing_command_operand_is_a_usage_error() {
        let o = psh(&["-c"]);
        assert_eq!(o.status.code(), Some(2), "status");
        assert_eq!(err(&o), "psh: -c: option requires an argument\n", "stderr");
    }

    #[test]
    fn script_file_statuses() {
        assert_eq!(
            psh(&["/nonexistent/psh-script"]).status.code(),
            Some(127),
            "not found"
        );
    }

    #[test]
    fn version_short_flag() {
        assert_eq!(
            out(&psh(&["-V"])),
            concat!("psh (pumice) ", env!("CARGO_PKG_VERSION"), "\n")
        );
    }
}
