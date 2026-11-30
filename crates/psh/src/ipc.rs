//! The control socket of an interactive shell: JSON lines from programs of the same user, read in
//! the wait for a key. And its client, `psh --ctl`.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::ffi::{OsStr, OsString};
use std::fs::{self, DirBuilder, Permissions};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, FileTypeExt, MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use serde_json::{Map, Value, json};

use crate::builtin::jobs;
use crate::lua::{self, Outcome};
use crate::redir::high;
use crate::script;
use crate::shell::{Flow, Shell, report_line};
use crate::sys::{self, Disposition};
use crate::usage;

/// The most bytes of a request, without its newline.
const LINE: usize = 64 * 1024;

/// The most open connections: one more gets the error `busy` and is closed.
const CLIENTS: usize = 128;

/// The reads of one connection before a prompt: enough for the longest line, and an end for a client
/// that sends without end.
const READS: usize = 17;

/// The most requests that wait for a prompt: one more gets the error `busy`.
const WAITING: usize = 16;

/// How long `--ctl` waits for the reply of one shell.
const WAIT: Duration = Duration::from_secs(5);

const USAGE: &str = "usage: psh --ctl [--pid N | --all] query | reload lua|rc|all | \
    set var|env NAME VALUE | event NAME [DATA]";

/// The socket of the shell, when it has one.
#[derive(Debug, Default)]
pub(crate) struct Ipc {
    /// `psh.opt.ipc` is false.
    pub(crate) off: bool,
    socket: Option<Socket>,

    /// The requests that change the shell, until the next `PS1` prompt. They keep no connection
    /// open.
    waiting: VecDeque<(Weak<UnixStream>, Value)>,

    /// The connection of the request that runs, also when the socket closes meanwhile.
    running: Option<Rc<UnixStream>>,
}

#[derive(Debug)]
struct Socket {
    listener: UnixListener,
    clients: Vec<Client>,
    path: PathBuf,

    /// The [`file_id`] of the socket after the bind: another file at `path` is not removed.
    made: (u64, u64),

    /// The process that made the file; a child that has a copy of this value leaves the file.
    owner: i32,
}

#[derive(Debug)]
struct Client {
    stream: Rc<UnixStream>,

    /// The bytes after the last whole line.
    input: Vec<u8>,
}

impl Drop for Socket {
    fn drop(&mut self) {
        if self.owner == sys::pid() && file_id(&self.path).is_ok_and(|now| now == self.made) {
            // A file that can not be removed is removed by the next shell.
            drop(fs::remove_file(&self.path));
        }
    }
}

impl Ipc {
    pub(crate) const fn is_open(&self) -> bool {
        self.socket.is_some()
    }

    /// The descriptors that the wait for a key polls: the listener, then the clients.
    pub(crate) fn sources(&self) -> impl Iterator<Item = BorrowedFd<'_>> {
        self.socket.iter().flat_map(|socket| {
            let clients = socket.clients.iter().map(|client| client.stream.as_fd());
            std::iter::once(socket.listener.as_fd()).chain(clients)
        })
    }

    /// Is `fd` a descriptor of the socket? A script can not name it.
    pub(crate) fn holds(&self, fd: RawFd) -> bool {
        self.sources().any(|source| source.as_raw_fd() == fd)
            || self.running.iter().any(|stream| stream.as_raw_fd() == fd)
    }

    pub(crate) fn is_waiting(&self) -> bool {
        !self.waiting.is_empty()
    }

    /// A `SIGHUP` that no trap has ends the shell as its default action does, after the file is gone.
    pub(crate) fn hang_up(&mut self, traps: &HashMap<i32, Vec<u8>>) {
        if self.is_open() && sys::is_pending(sys::SIGHUP) && !traps.contains_key(&sys::SIGHUP) {
            self.socket = None;
            sys::end_by(sys::SIGHUP);
        }
    }
}

/// Opens the socket `$XDG_RUNTIME_DIR/pumice/<pid>.sock`, unless the shell must have none.
pub(crate) fn open(sh: &mut Shell) {
    if sh.ipc.off || sh.options.pure || sh.options.restricted {
        return;
    }
    let runtime = sh.var(b"XDG_RUNTIME_DIR").map(|dir| Path::new(OsStr::from_bytes(dir)));
    let Some(folder) = runtime.filter(|dir| dir.is_absolute()).map(|dir| dir.join("pumice")) else {
        return;
    };
    match listen(&folder) {
        Ok(socket) => {
            sh.ipc.socket = Some(socket);
            // So that the file goes too. A signal that is ignored stays ignored.
            if !sys::is_ignored(sys::SIGHUP) {
                sys::set_disposition(sys::SIGHUP, Disposition::Catch);
            }
        }
        Err(err) => {
            let (folder, why) = (folder.display(), sys::error_text(&err));
            report_line(0, format_args!("ipc: {folder}: {why}"));
        }
    }
}

fn listen(folder: &Path) -> io::Result<Socket> {
    let user = sys::user_ids()[1];
    // No other user can then give the folder, or a file in it, another name after the checks. The
    // mode of a symbolic link has the write bits, so a link is refused too.
    let runtime = folder.parent().unwrap_or(folder).symlink_metadata()?;
    if runtime.uid() != user || runtime.mode() & 0o022 != 0 {
        return Err(io::Error::other("XDG_RUNTIME_DIR: not of this user, or others can write it"));
    }
    // The check below reports a folder that can not be made. The umask can take bits away.
    if DirBuilder::new().mode(0o700).create(folder).is_ok() {
        fs::set_permissions(folder, Permissions::from_mode(0o700))?;
    }
    let found = folder.symlink_metadata()?;
    if !found.is_dir() || found.uid() != user || found.mode() & 0o7777 != 0o700 {
        return Err(io::Error::other("not a folder of this user with mode 0700"));
    }
    remove_stale(folder, user);
    let owner = sys::pid();
    // The file gets its name once it listens: another shell removes a socket that refuses.
    let (new, path) = (folder.join(format!("{owner}.new")), folder.join(format!("{owner}.sock")));
    make_room(&new)?;
    make_room(&path)?;
    // The socket has the mode 0600 from its first moment.
    let umask = sys::umask(Some(0o177));
    let listener = UnixListener::bind(&new);
    sys::umask(Some(umask));
    let listener = listener?;
    let made = file_id(&new)?;
    fs::rename(&new, &path)?;
    // A high number, which scripts do not use.
    let listener = UnixListener::from(high(listener.into())?);
    listener.set_nonblocking(true)?;
    Ok(Socket { listener, clients: Vec::new(), path, made, owner })
}

/// The device and inode of the file at `path`.
fn file_id(path: &Path) -> io::Result<(u64, u64)> {
    path.symlink_metadata().map(|found| (found.dev(), found.ino()))
}

/// Removes a socket at `path`, so that a new one can take the name. Another file stays.
fn make_room(path: &Path) -> io::Result<()> {
    let Ok(found) = path.symlink_metadata() else { return Ok(()) };
    if !found.file_type().is_socket() {
        return Err(io::Error::other("a file that is not a socket is in the way"));
    }
    fs::remove_file(path)
}

/// Closes the socket, if there is one. The shell that made it removes the file too.
pub(crate) fn close(sh: &mut Shell) {
    if sh.ipc.socket.take().is_some() && !sh.traps.contains_key(&sys::SIGHUP) {
        sys::set_start_disposition(sys::SIGHUP);
    }
}

/// Removes each socket of `user` that no process listens on. A `.new` socket of a process that runs
/// stays: it may not listen yet.
fn remove_stale(folder: &Path, user: u32) {
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        let socket = entry.metadata().is_ok_and(|m| m.file_type().is_socket() && m.uid() == user);
        let old = match path.extension().and_then(OsStr::to_str) {
            Some("sock") => true,
            Some("new") => !runs(&path),
            _ => false,
        };
        if socket && old && sys::refuses(&path) {
            drop(fs::remove_file(path));
        }
    }
}

/// Does the process that the name of `file` gives run?
fn runs(file: &Path) -> bool {
    let pid = file.file_stem().and_then(OsStr::to_str).and_then(|name| name.parse().ok());
    pid.is_some_and(|pid| sys::kill(pid, 0).is_ok())
}

/// Accepts a client, or answers one, after the wait ended for the descriptor `source` of
/// [`Ipc::sources`].
pub(crate) fn serve(sh: &mut Shell, source: usize) {
    // The answers read the shell, so the socket is out of it meanwhile.
    let Some(mut socket) = sh.ipc.socket.take() else { return };
    match source.checked_sub(1) {
        None => {
            accept(&mut socket);
        }
        Some(at) => {
            if socket.clients.get_mut(at).is_some_and(|client| read(sh, client).is_none()) {
                drop(socket.clients.remove(at));
            }
        }
    }
    sh.ipc.socket = Some(socket);
}

/// Takes the requests that came while a command ran, so that they run before the prompt.
pub(crate) fn drain(sh: &mut Shell) {
    let Some(mut socket) = sh.ipc.socket.take() else { return };
    for _ in 0..CLIENTS {
        if !accept(&mut socket) {
            break;
        }
    }
    socket.clients.retain_mut(|client| {
        for _ in 0..READS {
            match read(sh, client) {
                Some(true) => {}
                other => return other.is_some(),
            }
        }
        true
    });
    sh.ipc.socket = Some(socket);
}

/// Takes one connection. False when none waits.
fn accept(socket: &mut Socket) -> bool {
    let Ok((stream, _)) = socket.listener.accept() else { return false };
    // A client that can not be taken is closed.
    if !sys::peer_uid(&stream).is_ok_and(|peer| allowed(peer, sys::user_ids()[1])) {
        return true;
    }
    let Ok(stream) = high(stream.into()).map(UnixStream::from) else { return true };
    if stream.set_nonblocking(true).is_err() {
        return true;
    }
    // The newest one goes, so that a client that waits keeps its turn.
    if socket.clients.len() == CLIENTS {
        send(&stream, &failure(&Value::Null, "busy"));
    } else {
        socket.clients.push(Client { stream: Rc::new(stream), input: Vec::new() });
    }
    true
}

/// Only the user of the shell may talk to it, also not the superuser.
const fn allowed(peer: u32, user: u32) -> bool {
    peer == user
}

/// Reads once what `client` sent and takes each whole line. `None` when the connection ends, else
/// whether bytes came.
fn read(sh: &mut Shell, client: &mut Client) -> Option<bool> {
    let mut chunk = [0; 4096];
    let len = match (&*client.stream).read(&mut chunk) {
        Ok(0) => return None,
        Ok(len) => len,
        Err(err) => return (err.kind() == io::ErrorKind::WouldBlock).then_some(false),
    };
    client.input.extend_from_slice(chunk.get(..len).unwrap_or_default());
    loop {
        let end = client.input.iter().position(|&byte| byte == b'\n');
        let (reply, go_on) = if end.unwrap_or(client.input.len()) > LINE {
            (Some(failure(&Value::Null, "line too long")), false)
        } else if let Some(end) = end {
            let line: Vec<u8> = client.input.drain(..=end).collect();
            answer(sh, &client.stream, &line)
        } else {
            return Some(true);
        };
        // A client that does not read its replies fills the socket, and the write fails.
        if reply.is_some_and(|reply| !send(&client.stream, &reply)) || !go_on {
            return None;
        }
    }
}

fn send(mut stream: &UnixStream, line: &Value) -> bool {
    stream.write_all(format!("{line}\n").as_bytes()).is_ok()
}

/// The reply to the request `line` of `stream`, and whether the connection goes on. A request that
/// changes the shell gets its reply later, from [`apply`].
fn answer(sh: &mut Shell, stream: &Rc<UnixStream>, line: &[u8]) -> (Option<Value>, bool) {
    let Ok(request) = serde_json::from_slice::<Value>(line) else {
        return (Some(failure(&Value::Null, "not a JSON line")), false);
    };
    let id = request.get("id").unwrap_or(&Value::Null);
    match request.get("op").and_then(Value::as_str) {
        Some("query") => {}
        Some("reload" | "set" | "event") if sh.ipc.waiting.len() < WAITING => {
            sh.ipc.waiting.push_back((Rc::downgrade(stream), request));
            return (None, true);
        }
        Some("reload" | "set" | "event") => return (Some(failure(id, "busy")), true),
        _ => return (Some(failure(id, "unknown operation")), true),
    }
    let job = jobs::running(sh).map(str::to_owned);
    let state = json!({
        "pid": sh.pid,
        "tty": sys::tty_name(),
        "cwd": String::from_utf8_lossy(&sh.cwd),
        "job": job,
        "status": sh.status,
    });
    (Some(json!({"id": id, "ok": state})), true)
}

/// Runs the requests that wait, in order, and sends each reply to a connection that is still open.
pub(crate) fn apply(sh: &mut Shell) -> Result<(), Flow> {
    while let Some((stream, request)) = sh.ipc.waiting.pop_front() {
        sh.ipc.running = stream.upgrade();
        let status = sh.status;
        let done = run(sh, &request);
        sh.status = status;
        let id = request.get("id").unwrap_or(&Value::Null);
        let reply = match &done {
            Ok(Err(why)) => failure(id, why),
            Ok(Ok(())) | Err(_) => json!({"id": id, "ok": true}),
        };
        if let Some(open) = sh.ipc.running.take() {
            // The client can be gone.
            send(&open, &reply);
        }
        drop(done?);
    }
    Ok(())
}

/// Runs one operation of [`apply`].
fn run(sh: &mut Shell, request: &Value) -> Outcome<()> {
    let arg = |name| request.get("args").and_then(|args| args.get(name));
    let text = |name| arg(name).and_then(Value::as_str);
    match request.get("op").and_then(Value::as_str) {
        Some("reload") => {
            if let Some(what @ ("lua" | "rc" | "all")) = text("what") {
                return script::reload(sh, what != "rc", what != "lua");
            }
        }
        Some("set") => {
            if let (Some(scope @ ("var" | "env")), Some(name), Some(value)) =
                (text("scope"), text("name"), text("value"))
            {
                // No variable can hold a NUL: a program would get a part of the value.
                if value.contains('\0') {
                    return Ok(Err(format!("{name}: a NUL byte in the value")));
                }
                let value = Some(value.as_bytes().to_vec());
                return Ok(sh.assign(name.as_bytes(), value, scope == "env"));
            }
        }
        _ => {
            let data = arg("data").filter(|data| !data.is_null()).map(Value::as_str);
            if let (Some(name), None | Some(Some(_))) = (text("name"), data) {
                return lua::fire(sh, "ipc", (name, data.flatten())).map(|_| Ok(()));
            }
        }
    }
    Ok(Err("bad args".to_owned()))
}

fn failure(id: &Value, error: &str) -> Value {
    json!({"id": id, "ok": false, "error": error})
}

/// `psh --ctl`: sends one request to the shells of the user (0044). Gives the exit status.
pub(crate) fn ctl(args: &[OsString]) -> u8 {
    let words: Option<Vec<&str>> = args.iter().map(|arg| arg.to_str()).collect();
    let words = words.unwrap_or_default();
    let (pid, all, words) = match words.as_slice() {
        ["--all", rest @ ..] => (None, true, rest),
        ["--pid", pid, rest @ ..] => match pid.parse::<u32>() {
            Ok(pid) => (Some(pid), false, rest),
            Err(_) => return usage(format_args!("{USAGE}")),
        },
        rest => (None, false, rest),
    };
    let (op, fields) = match *words {
        ["query"] => ("query", Value::Null),
        ["reload", what @ ("lua" | "rc" | "all")] => ("reload", json!({"what": what})),
        ["set", scope @ ("var" | "env"), name, value] => {
            ("set", json!({"scope": scope, "name": name, "value": value}))
        }
        ["event", name, ref data @ ..] if data.len() <= 1 => {
            ("event", json!({"name": name, "data": data.first()}))
        }
        _ => return usage(format_args!("{USAGE}")),
    };
    let shells = shells(pid);
    if shells.is_empty() {
        return usage(format_args!("--ctl: no shell"));
    }
    if shells.len() > 1 && !all {
        let pids: Vec<_> = shells.keys().map(u32::to_string).collect();
        let pids = pids.join(" ");
        return usage(format_args!("--ctl: more than one shell: {pids}; use --pid or --all"));
    }
    let request = json!({"id": 1, "op": op, "args": fields});
    let mut status = 0;
    for (shell, path) in shells {
        let mut reply = ask(path, request.clone()).unwrap_or_else(|why| {
            let failed = [("id", json!(1)), ("ok", json!(false)), ("error", json!(why))];
            failed.into_iter().map(|(key, value)| (key.to_owned(), value)).collect()
        });
        if reply.get("ok").is_none_or(|ok| *ok == false) {
            status = 1;
        }
        drop(reply.insert("pid".to_owned(), shell.into()));
        if writeln!(io::stdout(), "{}", Value::from(reply)).is_err() {
            status = 1;
        }
    }
    status
}

/// The sockets that do not refuse a connection, by process ID; or only the one of `only`.
fn shells(only: Option<u32>) -> BTreeMap<u32, PathBuf> {
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
    let folder = runtime.filter(|dir| dir.is_absolute()).map(|dir| dir.join("pumice"));
    let files = folder.and_then(|folder| fs::read_dir(folder).ok());
    let shell = |path: PathBuf| {
        let pid: u32 = path.file_name()?.to_str()?.strip_suffix(".sock")?.parse().ok()?;
        // A full queue is a shell too: it does not refuse.
        (only.is_none_or(|only| only == pid) && !sys::refuses(&path)).then_some((pid, path))
    };
    files.into_iter().flatten().flatten().filter_map(|entry| shell(entry.path())).collect()
}

/// The reply of the shell at `path` to `request`, or why there is none. A thread talks to it, so
/// that one limit holds for the connect, the write and the read, whatever the peer does. The client
/// never forks, and a thread that still waits ends with it.
fn ask(path: PathBuf, request: Value) -> Result<Map<String, Value>, String> {
    let (done, wait) = mpsc::channel();
    drop(thread::spawn(move || done.send(exchange(&path, &request))));
    let late = |_| "no reply in 5 s: the shell can still run it at its next prompt".to_owned();
    let line = wait.recv_timeout(WAIT).map_err(late)?.map_err(|err| sys::error_text(&err))?;
    if line.len() > LINE {
        return Err("the reply is too long".to_owned());
    }
    serde_json::from_slice(&line).map_err(|_| "the shell gave no reply".to_owned())
}

/// Sends `request` and reads the reply line, at most one byte more than [`LINE`].
fn exchange(path: &Path, request: &Value) -> io::Result<Vec<u8>> {
    let stream = UnixStream::connect(path)?;
    // Nothing goes to a process of another user.
    if !allowed(sys::peer_uid(&stream)?, sys::user_ids()[1]) {
        return Err(io::Error::other("a socket of another user"));
    }
    // A shell that is full closes before it reads: the write can fail, and the reply is there.
    drop(writeln!(&stream, "{request}"));
    let mut line = Vec::new();
    let limit = u64::try_from(LINE).map_or(u64::MAX, |most| most + 1);
    BufReader::new((&stream).take(limit)).read_until(b'\n', &mut line)?;
    Ok(line)
}

#[cfg(test)]
mod tests;
