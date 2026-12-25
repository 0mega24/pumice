//! Tests of the IPC socket of an interactive shell, through a pseudo-terminal.

#![cfg(test)]

#[expect(dead_code, reason = "each test file uses a part of the helpers")]
mod common;

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use nix::sys::socket::{Backlog, listen};

use common::{PSH, Pty, TempDir, run_with, stderr, stdout};

/// `Type`: keys, and a text that the terminal then shows. `Nested`: keys for a new shell in the
/// shell, and its status with the number of files then in the folder. `Connect`: new clients. `Ask`:
/// a client, the bytes that its line is padded to, the line (empty: none), and the start of its next
/// reply (empty: the end of the connection). `Gone`: a client sends a query and goes away. `Ctl`:
/// the words of a `psh` command, its status, and a text of its output. `Second`: one more shell.
/// `Fill`: a client sends that many operations and reads nothing.
enum Step {
    Type(&'static str, &'static str),
    Nested(&'static str, &'static str),
    Connect(usize),
    Ask(usize, usize, &'static str, &'static str),
    Gone,
    Ctl(&'static str, i32, &'static str),
    Second,
    Fill(usize, usize),
}

use Step::{Ask, Connect, Ctl, Fill, Gone, Nested, Second, Type};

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
    Ask(0, 0, r#"{"id":2,"op":"nope"}"#, r#"{"error":"unknown operation","id":2"#),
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
    Connect(128),
    Ask(130, 0, "", r#"{"error":"busy","id":null,"ok":false}"#),
    Ask(130, 0, "", ""),
    Ctl("--ctl query", 1, r#"{"error":"busy","id":null,"ok":false,"pid":$PID}"#),
    Ask(2, 0, QUERY, OK),
    Ask(129, 0, QUERY, OK),
    // No redirection, subshell or failed `exec` takes the socket away.
    Type("for f in /proc/$$/fd/*; do [ -S $f ] && eval \"exec ${f##*/}>&-\"; done\r", "\r\n"),
    Type("(n=0; for f in /proc/self/fd/*; do [ -S $f ] && n=1; done; echo sub-$n)\r", "sub-0"),
    Type("(sh -c 'kill -HUP $PPID'; sleep 9); echo hup-$?\r", "hup-129"),
    Type("umask 027; exec /nonexistent; echo exec-$?-$(umask)\r", "exec-127-0027"),
    Connect(1),
    Ask(131, 0, QUERY, OK),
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
#[cfg(feature = "test-hooks")]
const RESTRICTED: &str = "chmod 755 .; echo \"profile.a={match={},interactive=true,\
    env={keep=['XDG_RUNTIME_DIR']},layers={landlock='off',seccomp='off',net=true,tmp='shared'}}\" \
    >restricted.toml";

const DONE: &str = "{\"id\":1,\"ok\":true,\"pid\":$PID}\n";
const BOTH: &str = "{\"id\":1,\"ok\":true,\"pid\":$PID}\n{\"id\":1,\"ok\":true,\"pid\":$PID2}\n";
const HOOK: &str =
    r#"echo 'psh.hook("ipc", function(...) print("hook", ...) end)' >config/pumice/config.lua"#;
const SETS: &str = r#"{"id":2,"op":"set","args":{"scope":"var","name":"P","value":"a"}}
{"id":3,"op":"set","args":{"scope":"var","name":"P","value":"b"}}
{"id":1,"op":"query"}"#;
const NUL: &str = r#"{"id":2,"op":"set","args":{"scope":"var","name":"a","value":"\u0000"}}"#;
const FILL: &str = r#"{"id":4,"op":"set","args":{"scope":"var","name":"F","value":"f"}}"#;
const BAD: &str = r#"{"error":"bad args","id":2,"ok":false}"#;

const CTL: &[Step] = &[
    // A stale socket is not a shell.
    Type(": >$XDG_RUNTIME_DIR/pumice/1.sock; echo m-$((1+1))\r", "m-2\r\n"),
    Ctl("--ctl query", 0, r#"{"id":1,"ok":{"cwd":"$DIR","job":null,"pid":$PID,"#),
    Ctl("--ctl set var V v1", 0, DONE),
    Ctl("--ctl set env E e1", 0, DONE),
    Type("readonly R=1; echo $V-end; printenv V E\r", "v1-end\r\ne1\r\n"),
    Ctl("--ctl set var R 2", 1, r#""error":"R: is read only","id":1,"ok":false"#),
    Ctl("--ctl set var 1x 2", 1, "1x: not a valid name"),
    Ctl("--ctl event ping {\"a\":1}", 0, DONE),
    Type("", "hook\tping\t{\"a\":1}\r\n"),
    Connect(1),
    Ask(0, 0, r#"{"id":2,"op":"reload"}"#, BAD),
    Ask(0, 0, r#"{"id":2,"op":"set","args":{"scope":"x","name":"a","value":"b"}}"#, BAD),
    Ask(0, 0, r#"{"id":2,"op":"event","args":{"name":"a","data":1}}"#, BAD),
    Ask(0, 0, NUL, r#"{"error":"a: a NUL byte in the value""#),
    // The first prompt after a command shows what came while it ran.
    Type("PS1='$V> '\r", "v1> "),
    Type("echo go-$((1+1)); sleep 1; echo mid-$V\r", "go-2"),
    Ctl("--ctl set var V later", 0, DONE),
    Type("", "mid-v1\r\nlater> "),
    // At `PS2` the operations wait, then run in their order.
    Type("for i in 1; do\r", "\r\n> "),
    Ask(0, 0, SETS, OK),
    // 16 operations can wait. The queue keeps no connection open, and its operations still run.
    Fill(0, 15),
    Ask(0, 0, "", r#"{"error":"busy","id":4,"ok":false}"#),
    Ask(0, 0, "nope", r#"{"error":"not a JSON line""#),
    Ask(0, 0, "", ""),
    Type("echo in-$P-\r", "\r\n> "),
    Type("done\r", "in--\r\n"),
    Type("echo is-$P-$F\r", "is-b-f"),
    Type(
        "echo 'psh.prompt { left = \"new> \" }' >>config/pumice/config.lua; echo m-$((1+1))\r",
        "m-2\r\n",
    ),
    Ctl("--ctl reload lua", 0, DONE),
    Type("", "new> "),
    // The hook of the old Lua state is gone.
    Ctl("--ctl event once", 0, DONE),
    Type("", "hook\tonce\tnil\r\nnew> "),
    Type(": >config/pumice/config.lua; echo m-$((1+1))\r", "m-2\r\n"),
    Ctl("--ctl reload lua", 0, DONE),
    Type("", "later> "),
    Type("echo 'x(' >config/pumice/config.lua; echo m-$((1+1))\r", "m-2\r\n"),
    Ctl("--ctl reload lua", 1, "config.lua:"),
    // A reload keeps `$?`, and its redirections work.
    Type(
        "echo from-rc >f; echo 'read -r RC <f; echo ran-$RC' >.pshrc; ! echo m-$((1+1))\r",
        "m-2\r\n",
    ),
    Ctl("--ctl reload rc", 0, DONE),
    Type("", "ran-from-rc"),
    Type("echo is-$?\r", "is-1"),
    Type(
        "echo 'psh.var.O = \"lua\"' >config/pumice/config.lua; echo 'O=$O-rc' >.pshrc; echo m-$((1+1))\r",
        "m-2\r\n",
    ),
    Ctl("--ctl reload all", 0, DONE),
    Type("echo $O\r", "lua-rc"),
    Type("echo if >.pshrc; echo m-$((1+1))\r", "m-2\r\n"),
    Ctl("--ctl reload rc", 1, ".pshrc: failed"),
    Second,
    Ctl("--ctl query", 2, "psh: --ctl: more than one shell: $PID $PID2;"),
    Ctl("--ctl --pid $PID2 set var A one", 0, "{\"id\":1,\"ok\":true,\"pid\":$PID2}\n"),
    Ctl("--ctl --all set var A all", 0, BOTH),
    // A shell that runs a command for longer than the client waits.
    Type("echo go-$((2+2)); sleep 9\r", "go-4"),
    Ctl("--ctl --pid $PID set var A late", 1, "\"error\":\"no reply in 5 s"),
    Type("\x03", "later> "),
    // The late operation ran. Then a shell ends before it reads a request.
    Type("echo is-$A; sleep 1; exec true\r", "is-late"),
    Ctl("--ctl --pid $PID query", 1, "Connection reset by peer"),
];

const NO_SHELL: &[Step] = &[
    Type(MODES, "\r\n"),
    NONE,
    Ctl("--ctl query", 2, "psh: --ctl: no shell"),
    Ctl("--ctl --pid x query", 2, "usage: psh --ctl"),
    Ctl("--ctl", 2, "usage: psh --ctl"),
    Ctl("--ctl reload now", 2, "usage: psh --ctl"),
    Ctl("--ctl event a b c", 2, "usage: psh --ctl"),
    Ctl("--pure --ctl query", 2, "--ctl: must be the first option"),
];

/// The `sh` commands that change the folder, which is `HOME` and `XDG_RUNTIME_DIR`; the name of
/// the shell; the warning before the first prompt; and the steps after it.
const ROWS: &[(&str, &str, &str, &[Step])] = &[
    ("", PSH, "", SHELL),
    (OFF, PSH, "", NO_SHELL),
    (HOOK, PSH, "", CTL),
    // A build without the feature `test-hooks` has no test root for the policy.
    #[cfg(feature = "test-hooks")]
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
    let (mut clients, mut second) = (Vec::new(), None::<Pty>);
    for step in steps {
        let other = second.as_ref().map_or_else(String::new, |two| two.pid().to_string());
        let named =
            |text: &str| text.replace("$DIR", root).replace("$PID2", &other).replace("$PID", &pid);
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
                let want = named(want);
                assert_eq!(reply.is_empty(), want.is_empty(), "the end, not {reply:?}");
                assert!(reply.starts_with(&want), "{reply:?} for {want:?}");
            }
            Gone => {
                writeln!(connect(&socket).get_mut(), "{QUERY}").expect("send");
            }
            Ctl(words, status, want) => {
                let words = named(words);
                let mut ctl = Command::new(PSH);
                let out = run_with(ctl.args(words.split(' ')).envs(envs).env("HOME", root));
                let text = stdout(&out) + &stderr(&out);
                assert_eq!(out.status.code(), Some(status), "{words}: {text}");
                assert!(text.contains(&named(want)), "{words}: {text:?}");
            }
            Fill(client, count) => {
                let lines = format!("{FILL}\n").repeat(count);
                clients[client].get_mut().write_all(lines.as_bytes()).expect("send");
            }
            Second => {
                let mut two = Pty::start_as(dir, PSH, &envs);
                two.expect("$ ");
                second = Some(two);
            }
        }
    }
    second.map(Pty::finish);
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

/// Sockets that are no shell, each with one way to hold `--ctl`: 1 has a full queue; 2 sends a byte
/// each second; 3 and 4 reply with the longest line and one byte more; 5, alone, reads nothing.
#[test]
fn ctl_peer_rows() {
    let (dir, deaf) = (TempDir::new(), TempDir::new());
    for folder in [&dir, &deaf] {
        fs::create_dir(folder.0.join("pumice")).expect("make the folder");
    }
    let path = |pid: u32| dir.0.join(format!("pumice/{pid}.sock"));
    let socket = |pid| UnixListener::bind(path(pid)).expect("listen");
    let _unread = UnixListener::bind(deaf.0.join("pumice/5.sock")).expect("listen");
    let full = socket(1);
    listen(&full, Backlog::new(0).expect("a backlog")).expect("listen");
    let _queued = UnixStream::connect(path(1)).expect("fill the queue");
    for (pid, len) in [(2, 0), (3, 65536), (4, 65537)] {
        let listener = socket(pid);
        thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                if BufReader::new(&stream).read_line(&mut String::new()).unwrap_or(0) > 0 {
                    while len == 0 && stream.write_all(b" ").is_ok() {
                        thread::sleep(Duration::from_secs(1));
                    }
                    let reply = format!("{{\"ok\":\"{}\"}}\n", "x".repeat(len.max(10) - 10));
                    // The client can go before the last byte.
                    drop(stream.write_all(reply.as_bytes()));
                }
            }
        });
    }
    // Longer than the buffer of a socket.
    let long = "x".repeat(131_000);
    let all: &[&str] = &["no reply in 5 s", "no reply in 5 s", "xx", "too long"];
    let rows = [
        (&dir, vec!["--all", "query"], 12, all),
        (&deaf, vec!["set", "var", &long, &long], 8, &all[..1]),
    ];
    thread::scope(|scope| {
        for (root, words, seconds, replies) in rows {
            scope.spawn(move || {
                let mut ctl = Command::new("timeout");
                ctl.args(["-s", "KILL", "14", PSH, "--ctl"]).args(words);
                let start = Instant::now();
                let out = run_with(ctl.env("XDG_RUNTIME_DIR", &root.0));
                assert!(start.elapsed().as_secs() < seconds, "{:?}", start.elapsed());
                assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
                let text = stdout(&out);
                assert_eq!(text.lines().count(), replies.len(), "{text:.300}");
                for (line, want) in text.lines().zip(replies) {
                    assert!(line.contains(want), "{line:.300} for {want}");
                }
            });
        }
    });
}
