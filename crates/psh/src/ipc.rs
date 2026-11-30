//! The control socket of an interactive shell: JSON lines from programs of the same user, read in
//! the wait for a key.

use std::collections::HashMap;
use std::ffi::OsStr;
use std::fs::{self, DirBuilder, Permissions};
use std::io::{self, Read, Write};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, FileTypeExt, MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::builtin::jobs;
use crate::redir::high;
use crate::shell::{Shell, report_line};
use crate::sys::{self, Disposition};

/// The most bytes of a request, without its newline.
const LINE: usize = 64 * 1024;

/// The most open connections: one more closes the oldest.
const CLIENTS: usize = 16;

/// The socket of the shell, when it has one.
#[derive(Debug, Default)]
pub(crate) struct Ipc {
    /// `psh.opt.ipc` is false.
    pub(crate) off: bool,
    socket: Option<Socket>,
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
    stream: UnixStream,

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
        None => accept(&mut socket),
        Some(at) => {
            if socket.clients.get_mut(at).is_some_and(|client| !read(sh, client)) {
                drop(socket.clients.remove(at));
            }
        }
    }
    sh.ipc.socket = Some(socket);
}

fn accept(socket: &mut Socket) {
    // A client that can not be taken is closed.
    let Ok((stream, _)) = socket.listener.accept() else { return };
    if !sys::peer_uid(&stream).is_ok_and(|peer| allowed(peer, sys::user_ids()[1])) {
        return;
    }
    let Ok(stream) = high(stream.into()).map(UnixStream::from) else { return };
    if stream.set_nonblocking(true).is_err() {
        return;
    }
    if socket.clients.len() == CLIENTS {
        drop(socket.clients.remove(0));
    }
    socket.clients.push(Client { stream, input: Vec::new() });
}

/// Only the user of the shell may talk to it, also not the superuser.
const fn allowed(peer: u32, user: u32) -> bool {
    peer == user
}

/// Reads what `client` sent and answers each whole line. False when the connection ends.
fn read(sh: &mut Shell, client: &mut Client) -> bool {
    let mut chunk = [0; 4096];
    let Ok(len @ 1..) = client.stream.read(&mut chunk) else { return false };
    client.input.extend_from_slice(chunk.get(..len).unwrap_or_default());
    loop {
        let end = client.input.iter().position(|&byte| byte == b'\n');
        let (reply, go_on) = if end.unwrap_or(client.input.len()) > LINE {
            (failure(&Value::Null, "line too long"), false)
        } else if let Some(end) = end {
            let line: Vec<u8> = client.input.drain(..=end).collect();
            answer(sh, &line)
        } else {
            return true;
        };
        // A client that does not read its replies fills the socket, and the write fails.
        if client.stream.write_all(format!("{reply}\n").as_bytes()).is_err() || !go_on {
            return false;
        }
    }
}

/// The reply to the request `line`, and whether the connection goes on.
fn answer(sh: &mut Shell, line: &[u8]) -> (Value, bool) {
    let Ok(request) = serde_json::from_slice::<Value>(line) else {
        return (failure(&Value::Null, "not a JSON line"), false);
    };
    let id = request.get("id").unwrap_or(&Value::Null);
    if request.get("op").and_then(Value::as_str) != Some("query") {
        return (failure(id, "unknown operation"), true);
    }
    let job = jobs::running(sh).map(str::to_owned);
    let state = json!({
        "pid": sh.pid,
        "tty": sys::tty_name(),
        "cwd": String::from_utf8_lossy(&sh.cwd),
        "job": job,
        "status": sh.status,
    });
    (json!({"id": id, "ok": state}), true)
}

fn failure(id: &Value, error: &str) -> Value {
    json!({"id": id, "ok": false, "error": error})
}

#[cfg(test)]
mod tests;
