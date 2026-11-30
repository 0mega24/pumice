//! Tests of the IPC socket of an interactive shell, through a pseudo-terminal.

#![cfg(test)]

#[expect(dead_code, reason = "each test file uses a part of the helpers")]
mod common;

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use common::{PSH, Pty, TempDir, run_with};

/// `Type`: keys, and a text that the terminal then shows. `Nested`: keys for a new shell in the
/// shell, and its status with the number of files then in the folder. `Connect`: new clients. `Ask`:
/// a client, the bytes that its line is padded to, the line (empty: none), and the start of its next
/// reply (empty: the end of the connection). `Gone`: a client sends a query and goes away.
enum Step {
    Type(&'static str, &'static str),
    Nested(&'static str, &'static str),
    Connect(usize),
    Ask(usize, usize, &'static str, &'static str),
    Gone,
}

use Step::{Ask, Connect, Gone, Nested, Type};

const QUERY: &str = r#"{"id":1,"op":"query"}"#;
const OK: &str = r#"{"id":1,"ok":{"#;
// The markers are arithmetic: the echo of the typed keys does not match them.
const NONE: Step = Type("[ -e $XDG_RUNTIME_DIR/pumice ] || echo none-$((1+1))\r", "none-2");
const REFUSED: &str = "pumice: not a folder of this user with mode 0700";
const WRITABLE: &str = "pumice: XDG_RUNTIME_DIR: not of this user, or others can write it";
const STATE: &str =
    r#"{"id":1,"ok":{"cwd":"$DIR","job":"sleep 9","pid":$PID,"status":1,"tty":"/dev/pts/"#;
const UNKNOWN: &str = r#"{"error":"unknown operation","id":null,"ok":false}"#;

const SHELL: &[Step] = &[
    Type("stat -c %a $XDG_RUNTIME_DIR/pumice{,/$$.sock}\r", "700\r\n600\r\n"),
    Type("sleep 9 & ! echo job-$((1+1))\r", "job-2"),
    Connect(1),
    Ask(0, 0, QUERY, STATE),
    // The longest line, an unknown operation, a request that is no object, and bad lines.
    Ask(0, 65536, QUERY, OK),
    Ask(0, 0, r#"{"id":2,"op":"reload"}"#, r#"{"error":"unknown operation","id":2"#),
    Ask(0, 0, "[]", UNKNOWN),
    Ask(0, 0, "nope", r#"{"error":"not a JSON line""#),
    Ask(0, 0, "", ""),
    Connect(1),
    Ask(1, 65537, QUERY, r#"{"error":"line too long""#),
    Ask(1, 0, "", ""),
    // A client that goes away before its reply; then more clients than the shell keeps.
    Type("sleep 0.3; echo slept-$?\r", "\r\n"),
    Gone,
    Type("", "slept-0"),
    Connect(1),
    Ask(2, 0, QUERY, OK),
    Connect(16),
    Ask(18, 0, QUERY, OK),
    Ask(2, 0, "", ""),
    Ask(3, 0, QUERY, OK),
    // No redirection, subshell or failed `exec` takes the socket away.
    Type("for f in /proc/$$/fd/*; do [ -S $f ] && eval \"exec ${f##*/}>&-\"; done\r", "\r\n"),
    Type("(n=0; for f in /proc/self/fd/*; do [ -S $f ] && n=1; done; echo sub-$n)\r", "sub-0"),
    Type("(sh -c 'kill -HUP $PPID'; sleep 9); echo hup-$?\r", "hup-129"),
    Type("umask 027; exec /nonexistent; echo exec-$?-$(umask)\r", "exec-127-0027"),
    Connect(1),
    Ask(19, 0, QUERY, OK),
    // The next shell removes stale sockets. It keeps a live one, a file, and a `.new` socket
    // whose process runs.
    Type(": >$XDG_RUNTIME_DIR/pumice/file.sock\r", "\r\n"),
    Type("n() { s=$?; set -- $XDG_RUNTIME_DIR/pumice/*; echo end-$s-$#; }\r", "\r\n"),
    Nested(
        "d=$XDG_RUNTIME_DIR/pumice; ln $d/$$.sock $d/$$.new; ln $d/$$.sock $d/$PPID.new; kill -9 $$\r",
        "end-137-5",
    ),
    Nested(
        "set -- $XDG_RUNTIME_DIR/pumice/*; echo has-$#; rm $XDG_RUNTIME_DIR/pumice/$PPID.new; exit 4\r",
        "has-4\r\nend-4-2",
    ),
    // The socket goes with its shell.
    Nested("exec true\r", "end-0-2"),
    Nested("trap 'exit 3' HUP; kill -HUP $$\r", "end-3-2"),
    Nested("kill -HUP $$; sleep 9\r", "end-129-2"),
    Nested("(sleep 0.2; kill -HUP $$) &\r", "end-129-2"),
    Nested("sh -c 'kill -HUP $PPID; sleep 9'\r", "end-129-2"),
    Nested("trap : HUP; trap - HUP; kill -HUP $$\r", "end-129-2"),
    // A file that is not a socket keeps its name, at the start of a shell and at its end.
    Type(
        "t() { e=$1 sh -c 'export f=$XDG_RUNTIME_DIR/pumice/$$.$e; echo >$f; exec \"$PSH\"'; n; }\r",
        "\r\n",
    ),
    Type("t new\r", "in the way"),
    Type("[ -f $f ] && rm $f; exit\r", "end-0-2"),
    Type("t sock\r", "in the way"),
    Type("[ -f $f ] && rm $f; exit\r", "end-0-2"),
    Nested("f=$XDG_RUNTIME_DIR/pumice/$$.sock; rm $f; echo >$f; exit\r", "end-0-3"),
    // A failed `exec` in a shell with no socket opens none.
    Type(
        "mkdir x; XDG_RUNTIME_DIR=$HOME/x \"$PSH\" -i -c \
        'exec /nonexistent; [ -e $XDG_RUNTIME_DIR/pumice ] || echo none-$((1+1))'\r",
        "none-2",
    ),
    Type("trap 'echo T$?' HUP; lua 'psh.opt.ipc = false'; kill -HUP $$\r", "T0"),
    Type("[ -e $XDG_RUNTIME_DIR/pumice/$$.sock ] || echo off-$((1+1))\r", "off-2"),
];

const MODES: &str = "\"$PSH\" -c :; \"$PSH\" --agent -c :; \"$PSH\" -i -c :; \"$PSH\" --pure\r";
const OFF: &str = "echo 'psh.opt.ipc = false' >config/pumice/config.lua";
#[cfg(debug_assertions)]
const RESTRICTED: &str = "chmod 755 .; echo \"profile.a={match={},interactive=true,\
    env={keep=['XDG_RUNTIME_DIR']},layers={landlock='off',seccomp='off',net=true,tmp='shared'}}\" \
    >restricted.toml";

/// The `sh` commands that change the folder, which is `HOME` and `XDG_RUNTIME_DIR`; the name of
/// the shell; the warning before the first prompt; and the steps after it.
const ROWS: &[(&str, &str, &str, &[Step])] = &[
    ("", PSH, "", SHELL),
    (OFF, PSH, "", &[Type(MODES, "\r\n"), NONE]),
    // A release build has no test root for the policy.
    #[cfg(debug_assertions)]
    (RESTRICTED, "-rpsh", "", &[NONE]),
    ("mkdir -m 755 pumice", PSH, REFUSED, &[]),
    (": >pumice; chmod 700 pumice", PSH, REFUSED, &[]),
    ("chmod 720 .", PSH, WRITABLE, &[NONE]),
];

fn connect(socket: &Path) -> BufReader<UnixStream> {
    let stream = UnixStream::connect(socket).expect("connect");
    stream.set_read_timeout(Some(Duration::from_secs(2))).expect("set a time limit");
    BufReader::new(stream)
}

fn check(dir: &TempDir, arg0: &str, warning: &str, steps: &[Step]) {
    let root = dir.0.to_str().expect("UTF-8 path");
    let envs = [("XDG_RUNTIME_DIR", root), ("PSH_TEST_POLICY_ROOT", root)];
    let mut pty = Pty::start_as(dir, arg0, &envs);
    let before = pty.expect("$ ");
    assert_eq!(before.contains("ipc: "), !warning.is_empty(), "{before:?}");
    assert!(before.contains(warning), "{before:?}");
    let (pid, socket) = (pty.pid().to_string(), dir.0.join(format!("pumice/{}.sock", pty.pid())));
    let mut clients = Vec::new();
    for step in steps {
        match *step {
            Type(keys, text) => {
                pty.send(keys);
                pty.expect(text);
            }
            Nested(keys, text) => {
                pty.send("\"$PSH\"; n\r");
                pty.expect("\r\n$ ");
                pty.send(keys);
                pty.expect(text);
            }
            Connect(count) => clients.extend((0..count).map(|_| connect(&socket))),
            Ask(client, width, line, want) => {
                let client = &mut clients[client];
                if !line.is_empty() {
                    let line = format!("{line}{}\n", " ".repeat(width.saturating_sub(line.len())));
                    client.get_mut().write_all(line.as_bytes()).expect("send");
                }
                let mut reply = String::new();
                client.read_line(&mut reply).expect("a reply or the end");
                let want = want.replace("$DIR", root).replace("$PID", &pid);
                assert_eq!(reply.is_empty(), want.is_empty(), "the end, not {reply:?}");
                assert!(reply.starts_with(&want), "{reply:?} for {want:?}");
            }
            Gone => {
                writeln!(connect(&socket).get_mut(), "{QUERY}").expect("send");
            }
        }
    }
    pty.finish();
}

#[test]
fn ipc_rows() {
    for &(setup, arg0, warning, steps) in ROWS {
        let dir = TempDir::new();
        let setup = format!("chmod 700 .; mkdir -p config/pumice; {setup}");
        let made = run_with(Command::new("sh").args(["-ec", &setup]).current_dir(&dir.0));
        assert!(made.status.success(), "{setup}");
        check(&dir, arg0, warning, steps);
    }
}
