//! Tests of the `|>` pipeline in a psh built with `data`.

#![cfg(test)]
#![cfg(feature = "data")]

#[expect(dead_code, reason = "each test file uses a part of the helpers")]
mod common;

use common::{Pty, Row, TempDir, check_rows};

#[test]
fn data_rows() {
    const ROWS: &[Row] = &[
        // JSON in, JSON lines into a pipe; the keys keep their order.
        (r#"echo '[{"b":1,"a":2},[3]]' |> from json"#, "{\"b\":1,\"a\":2}\n[3]\n", 0, ""),
        (r#"echo '{"a":1}' |> from json"#, "{\"a\":1}\n", 0, ""),
        (r#"printf '{"a":1}\n\n"x"\n' |> from jsonl"#, "{\"a\":1}\n\"x\"\n", 0, ""),
        (r#"printf '{"a":1}\n2\n' |> from jsonl |> to json"#, "[{\"a\":1},2]\n", 0, ""),
        (r"echo '[1,[2]]' |> from json |> to jsonl", "1\n[2]\n", 0, ""),
        // Byte commands around data stages; more than a pipe holds does not block.
        (r"echo '[1]' |> from json |> to json | cat", "[1]\n", 0, ""),
        (r"seq 100000 |> from jsonl | tail -n 1", "100000\n", 0, ""),
        (r"seq 100000 | cat |> from jsonl |> tail -n 1", "100000\n", 0, ""),
        (r"echo raw |> cat", "raw\n", 0, ""),
        // A data name comes first after `|>` only.
        (r"from() { echo fn; }; echo 1 |> from jsonl; echo 1 | from", "1\nfn\n", 0, ""),
        // The stage runs in the shell: redirections and the expansions of its words.
        (r"echo 1 |> from ${f:=jsonl} > out; cat out; echo $f", "1\njsonl\n", 0, ""),
        (r"echo 1 |> from jsonl > out |> to json; cat out", "[]\n1\n", 0, ""),
        (r"shopt -s lastpipe; echo 1 |> from jsonl |> read x; echo $x", "1\n", 0, ""),
        // The name is found after its expansion, also after an assignment.
        (r#"f=from; echo 1 |> "$f" jsonl; c=cat; echo x |> $c"#, "1\nx\n", 0, ""),
        (r"echo 1 |> LANG=C from jsonl", "1\n", 0, ""),
        (r"echo 2 >f; echo 1 |> from json <f", "2\n", 0, ""),
        // The commands before a data command keep their statuses.
        (r"set -o pipefail; false | env printf 1 |> from jsonl; echo $?", "1\n1\n", 0, ""),
        (r"set -eo pipefail; false | env printf 1 |> from jsonl; echo no", "1\n", 1, ""),
        // Errors, and the status of the pipeline.
        (r"echo '{' |> from json; echo $?", "1\n", 0, "psh: line 1: from json: EOF"),
        (r"printf '1\nx\n' |> from jsonl", "", 1, "from jsonl: line 2: expected value"),
        (
            r"echo 1 |> from yaml",
            "",
            1,
            "from yaml: unknown format; use json, jsonl, csv, ssv or tsv",
        ),
        (r"echo 1 |> to ssv", "", 1, "to ssv: unknown format; use json, jsonl, csv or tsv"),
        (r"echo 1 |> to", "", 1, "to: needs one format: json, jsonl, csv or tsv"),
        (r"echo 1 |> to json", "", 1, "to json: the input is not data"),
        (r"echo x |> from json |> to jsonl; echo $?", "0\n", 0, "from json"),
        (r"set -o pipefail; echo x |> from json |> to jsonl; echo $?", "1\n", 0, "from json"),
        (r"set -o pipefail; false |> from jsonl; echo $?", "1\n", 0, ""),
        (r"echo 1 |> from jsonl |> false; echo $?", "1\n", 0, ""),
        (r"! echo x |> from json; echo $?", "0\n", 0, "from json"),
        (r"set -e; echo x |> from json; echo no", "", 1, "from json"),
        (r"set -e; echo x |> from json |> cat; echo yes", "yes\n", 0, "from json"),
        // CSV: quotes, a quoted newline, a short record, empty and repeated header names.
        (
            r#"printf 'a,b\n"x,y","say ""hi"""\n"two\nlines"\n' |> from csv"#,
            "{\"a\":\"x,y\",\"b\":\"say \\\"hi\\\"\"}\n{\"a\":\"two\\nlines\",\"b\":null}\n",
            0,
            "",
        ),
        (
            r"printf 'a,,a,a_3\n1,2,3,4\n' |> from csv",
            "{\"a\":1,\"column2\":2,\"a_3\":3,\"a_3_4\":4}\n",
            0,
            "",
        ),
        (r"printf '' |> from csv", "", 0, ""),
        // The line of an error counts empty lines and CRLF ends.
        (
            r"printf 'a,b\r\n\r\n1,2,3\r\n' |> from csv",
            "",
            1,
            "psh: line 1: from csv: line 3: 3 fields, but the header has 2",
        ),
        (r"printf 'a\n\377\n' |> from csv", "", 1, "from csv: line 2: invalid UTF-8"),
        // The number rule.
        (
            r#"printf 'i,f,e,p,h,s,n,big\n-7,2.5,1e3,+1,0x10,"",NaN,99999999999999999999\n' |> from csv"#,
            "{\"i\":-7,\"f\":2.5,\"e\":1000.0,\"p\":\"+1\",\"h\":\"0x10\",\"s\":\"\",\"n\":\"NaN\",\"big\":1e+20}\n",
            0,
            "",
        ),
        (r"printf 'a\tb\n1\tx y,z\n' |> from tsv", "{\"a\":1,\"b\":\"x y,z\"}\n", 0, ""),
        // SSV, as `ps aux` writes: the last column keeps its spaces.
        (
            r"printf '\nUSER  PID %%CPU COMMAND\nroot    1  0.5 init  --log  \n\n me 42 12 sh -c x\nme 7\n' |> from ssv",
            "{\"USER\":\"root\",\"PID\":1,\"%CPU\":0.5,\"COMMAND\":\"init  --log\"}\n\
             {\"USER\":\"me\",\"PID\":42,\"%CPU\":12,\"COMMAND\":\"sh -c x\"}\n\
             {\"USER\":\"me\",\"PID\":7,\"%CPU\":null,\"COMMAND\":null}\n",
            0,
            "",
        ),
        (r"printf 'a\n\377\n' |> from ssv", "", 1, "from ssv: line 2: invalid UTF-8"),
        // CSV and TSV out: the union of the keys, `null`, nested values, quotes and escapes.
        (
            r#"printf %s '[{"a":1,"b":null},{"c":{"d":[1,true]},"a":"x,\"y\""},"s"]' |> from json |> to csv"#,
            "a,b,c,value\n1,,,\n\"x,\"\"y\"\"\",,\"{\"\"d\"\":[1,true]}\",\n,,,s\n",
            0,
            "",
        ),
        (
            r#"printf %s '{"a":"t\tn\n\\","b\t":"\"q\""}' |> from json |> to tsv"#,
            "a\tb\\t\nt\\tn\\n\\\\\t\"q\"\n",
            0,
            "",
        ),
        (r"echo '[]' |> from json |> to csv", "", 0, ""),
        // An empty field alone is not an empty line, which a reader skips.
        (r"echo '[null]' |> from json |> to csv", "value\n\"\"\n", 0, ""),
        (r#"printf 'a,b\n1,"x,y"\n,z\n' |> from csv |> to csv"#, "a,b\n1,\"x,y\"\n,z\n", 0, ""),
    ];
    check_rows(&[], ROWS);
}

/// A data command is a built-in for restricted mode: a refused expansion gives its status 1, and
/// the log has its line. Only a debug build takes the policy of a test folder.
#[cfg(debug_assertions)]
#[test]
fn data_in_restricted_mode() {
    use common::{PSH, run_with, stderr, stdout};
    use std::os::unix::fs::PermissionsExt as _;
    use std::os::unix::{net::UnixDatagram, process::CommandExt as _};

    const POLICY: &str = "profile.p={match={},pipes=true,\
        layers={landlock='off',seccomp='off',net=true,tmp='shared'}}";
    const REFUSED: &str = "psh: restricted: command substitution is not allowed";
    for (script, want_out, want_err, want_log) in [
        ("echo 1 |> from jsonl", "1\n", "", &["echo 1", "from jsonl"][..]),
        (r#"echo 1 |> from "$(echo jsonl)"; echo $?"#, "1\n", REFUSED, &["echo 1", "echo 1"]),
        (r#"echo 1 |> "$(echo from)" jsonl; echo $?"#, "1\n", REFUSED, &["echo 1"]),
    ] {
        let dir = TempDir::new();
        let mode = std::fs::Permissions::from_mode(0o755);
        std::fs::set_permissions(&dir.0, mode).expect("chmod");
        dir.file("restricted.toml", POLICY.as_bytes(), 0o644);
        let socket = UnixDatagram::bind(dir.0.join("log")).expect("bind the log socket");
        socket.set_nonblocking(true).expect("nonblocking socket");
        let mut command = std::process::Command::new(PSH);
        command.arg0("rpsh").args(["-c", script]).env("PSH_TEST_POLICY_ROOT", &dir.0);
        let out = run_with(command.current_dir(&dir.0));
        assert_eq!(stdout(&out), want_out, "stdout of {script}: {}", stderr(&out));
        assert!(stderr(&out).contains(want_err), "stderr of {script}: {}", stderr(&out));
        let mut buffer = [0; 256];
        let next = || {
            let size = socket.recv(&mut buffer).ok()?;
            let line = String::from_utf8_lossy(&buffer[..size]);
            line.split_once(" argv=").map(|(_, argv)| argv.to_owned())
        };
        let log: Vec<_> = std::iter::from_fn(next).collect();
        assert_eq!(log, want_log, "log of {script}");
    }
}

/// A table on a terminal: the columns of the terminal, a command, and what it shows.
#[test]
fn data_on_a_terminal() {
    const MIXED: &str = r#"[{"name":"a","n":1},{"n":22,"x":null},"s",[1]]"#;
    for (cols, json, command, want) in [
        (
            80,
            MIXED,
            "from json",
            "name  n   x     value\r\na     1\r\n      22  null\r\n                s\r\n\
             \u{20}               [1]\r\n",
        ),
        (12, MIXED, "from json", "name  n   x\r\na     1\r\n      22  nu\r\n\r\n\r\n"),
        (80, r#"[1,"\u001b[2J"]"#, "from json", "value\r\n1\r\n\\u{1b}[2J\r\n"),
        (80, "[1]", "from json |> to json", "[\r\n  1\r\n]\r\n"),
        (80, "[1,2]", "from json |> to jsonl", "1\r\n2\r\n"),
    ] {
        let dir = TempDir::new();
        dir.file("f", json.as_bytes(), 0o644);
        let mut pty = Pty::start(&dir);
        pty.expect("$ ");
        pty.resize(cols);
        // A short line: the editor does not wrap it in a narrow terminal.
        dir.file("s", format!("cat f |> {command}; echo end").as_bytes(), 0o644);
        pty.send(". ./s\r");
        pty.expect("./s");
        pty.expect("\r\n");
        assert_eq!(pty.expect("end\r\n"), want, "{command} of {json} in {cols} columns");
        assert_eq!(pty.finish(), 0, "status after {command}");
    }
}
