//! `psh.spawn`: a helper program with a JSON-lines channel (0010, 0015).

use std::cell::RefCell;
use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::{AsFd, AsRawFd, RawFd};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use mlua::{Error, Lua, Result, UserData, UserDataMethods, Value};
use nix::fcntl::{FcntlArg, OFlag, fcntl};
use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
use serde_json::{Map, Number};

use crate::builtin::trap;
use crate::exec::{exec_external, program_at, search};
use crate::redir::high;
use crate::shell::Shell;
use crate::sys::{self, Change, Disposition, Group, Open, Waited};

/// The result of a step of a helper, with the text of the error for Lua.
type Done<T> = std::result::Result<T, String>;

/// The longest line that a helper may write.
const LIMIT: usize = 16 * 1024 * 1024;

/// How deep a table may nest, so that a table that holds itself is an error.
const DEPTH: usize = 64;

/// The helpers that are open: the process group and the two descriptors of each. The shell reads it
/// to keep scripts off the descriptors, and to end the helpers when `exec` replaces it.
#[derive(Debug, Default, Clone)]
pub(crate) struct Live(Rc<RefCell<Vec<Entry>>>);

/// The next `key` of an [`Entry`].
static KEYS: AtomicU64 = AtomicU64::new(0);

/// A helper that is open. The `key` is its own: the process ID can come again for a new helper.
#[derive(Debug)]
struct Entry {
    key: u64,

    /// The process, and its group.
    pid: i32,
    fds: [RawFd; 2],

    /// Set when the shell reaped the process.
    status: Option<Change>,
}

impl Live {
    /// Is `fd` a descriptor of a helper? A script can not name it.
    pub(crate) fn holds(&self, fd: RawFd) -> bool {
        self.0.borrow().iter().any(|entry| entry.fds.contains(&fd))
    }

    /// Closes the descriptors in a child of the shell: a script with no `#!` runs in the child, so
    /// they do not close at an exec.
    fn close_all(&self) {
        self.0.borrow().iter().flat_map(|entry| entry.fds).for_each(sys::close);
    }

    /// Ends the groups at once, as the shell is replaced by a program (`exec`).
    pub(crate) fn kill_all(&self) {
        // A reaped leader can leave members; an empty group is as good as ended.
        for entry in self.0.borrow().iter() {
            drop(sys::kill(-entry.pid, sys::SIGKILL));
        }
    }

    /// Reaps the helpers that ended, with the other children of the shell, and keeps their status
    /// for `close`.
    pub(crate) fn reap(&self) {
        for entry in self.0.borrow_mut().iter_mut().filter(|entry| entry.status.is_none()) {
            if let Waited::Changed(change) = sys::wait_pid(entry.pid, false, false) {
                entry.status = Some(change);
            }
        }
    }
}

/// A helper process: pipes on its standard input and output, and its own process group.
pub(crate) struct Helper {
    pid: i32,
    stdin: Option<File>,

    /// `None` once the handle is closed.
    stdout: Option<File>,
    buf: Vec<u8>,
    id: u64,
    key: u64,
    live: Live,
}

fn nonblocking(file: &File) -> io::Result<()> {
    let _flags = fcntl(file, FcntlArg::F_SETFL(OFlag::O_NONBLOCK))?;
    Ok(())
}

/// Starts the program `argv[0]`, found on `PATH`, as a helper. It has `/dev/null` as its standard error
/// and the default signals (as the commands of the async segments, `prompt::start`).
pub(crate) fn start(sh: &mut Shell, argv: &[Vec<u8>]) -> Result<Helper> {
    let name = argv.first().filter(|name| !name.is_empty() && !name.contains(&b'/'));
    let name = name.ok_or_else(|| Error::runtime("no / in the name of the program"))?;
    let shown = String::from_utf8_lossy(name);
    let os = |err: io::Error| Error::runtime(format!("{shown}: {}", sys::error_text(&err)));
    let path = search(sh, name).ok_or_else(|| Error::runtime(format!("{shown}: not found")))?;
    // The program that is checked is the one that runs, not a name that can change in between.
    let canonical = path.canonicalize().map_err(os)?;
    // 0015: a plugin download never runs, also through a link or a `PATH` entry in the folder.
    let plugins =
        sh.xdg_dir(b"XDG_DATA_HOME", ".local/share").map(|dir| dir.join("pumice/plugins"));
    if let Some(Ok(dir)) = plugins.map(|dir| dir.canonicalize())
        && canonical.starts_with(dir)
    {
        return Err(Error::runtime(format!("{shown}: from a plugin")));
    }
    // High numbers: one of 0, 1 and 2 that is closed is not taken by these.
    let pipe = || -> Result<_> {
        let (read, write) = sys::pipe().map_err(os)?;
        Ok((high(read).map_err(os)?, high(write).map_err(os)?))
    };
    let (in_read, in_write) = pipe()?;
    let (out_read, out_write) = pipe()?;
    let null = high(sys::open_file(b"/dev/null", Open::ReadWrite).map_err(os)?).map_err(os)?;
    let program = program_at(sh, argv, Some(canonical));
    let parent = [in_write.as_raw_fd(), out_read.as_raw_fd()];
    let child = sys::spawn(Some(Group { id: 0, tty: None }), || {
        parent.into_iter().for_each(sys::close);
        sh.helpers.close_all();
        drop(std::mem::take(&mut sh.prompt));
        trap::set_interactive(sh, false);
        // What the shell or a `trap` ignores does not reach the helper.
        sys::signals().for_each(|(number, _)| sys::set_disposition(number, Disposition::Default));
        sys::unblock_signals();
        let placed = sys::dup_to(in_read.as_raw_fd(), 0)
            .and_then(|()| sys::move_fd(null, 2))
            .and_then(|()| sys::move_fd(out_write, 1));
        if placed.is_err() { 126 } else { exec_external("", 0, &program) }
    })
    .map_err(os)?;
    let (stdin, stdout) = (File::from(in_write), File::from(out_read));
    nonblocking(&stdin).and_then(|()| nonblocking(&stdout)).map_err(os)?;
    let pid = child.id();
    let live = sh.helpers.clone();
    let key = KEYS.fetch_add(1, Ordering::Relaxed);
    live.0.borrow_mut().push(Entry { key, pid, fds: parent, status: None });
    Ok(Helper { pid, stdin: Some(stdin), stdout: Some(stdout), buf: Vec::new(), id: 0, key, live })
}

impl Helper {
    /// Ends the helper: its input closes, and after 100 ms its group gets SIGKILL. The status is
    /// reaped. It does nothing for a handle that is closed.
    fn close(&mut self) {
        if self.stdout.take().is_none() {
            return;
        }
        let reaped = {
            let mut live = self.live.0.borrow_mut();
            let reaped = live.iter().any(|entry| entry.key == self.key && entry.status.is_some());
            live.retain(|entry| entry.key != self.key);
            reaped
        };
        self.stdin = None;
        if reaped {
            // The leader is gone; its children are not.
            drop(sys::kill(-self.pid, sys::SIGKILL));
            return;
        }
        let ended = (0..100).any(|_| match sys::wait_pid(self.pid, false, false) {
            Waited::Running | Waited::Interrupted => {
                std::thread::sleep(Duration::from_millis(1));
                false
            }
            Waited::Changed(_) | Waited::NotChild => true,
        });
        // The group can be gone: then there is no one to kill.
        drop(sys::kill(-self.pid, sys::SIGKILL));
        // A signal that comes during the wait does not end it.
        while !ended && matches!(sys::wait_pid(self.pid, true, false), Waited::Interrupted) {}
    }

    /// Writes the request and reads lines until the one with its id. It writes and reads in turn, so
    /// that a helper that does not read does not block the shell, and Ctrl-C ends the call.
    fn exchange(&mut self, method: &str, params: &serde_json::Value) -> Done<serde_json::Value> {
        let ended = || "helper ended".to_owned();
        self.id += 1;
        let id = self.id;
        let mut out =
            serde_json::json!({ "id": id, "method": method, "params": params }).to_string();
        out.push('\n');
        let mut sent = 0;
        // Only a read that brought a newline can complete a line: a long line is scanned once.
        let mut lines = true;
        // A helper that ended must give an error, not SIGPIPE.
        sys::ignoring(&[sys::SIGPIPE], || {
            loop {
                while let Some(end) =
                    lines.then(|| self.buf.iter().position(|&byte| byte == b'\n')).flatten()
                {
                    let reply: Vec<u8> = self.buf.drain(..=end).collect();
                    // Another id and a line that is no JSON are not for this call.
                    if let Ok(reply) = serde_json::from_slice::<serde_json::Value>(&reply)
                        && reply.get("id").and_then(serde_json::Value::as_u64) == Some(id)
                    {
                        return Ok(reply);
                    }
                }
                lines = false;
                if sys::is_pending(sys::SIGINT) || sys::time_over() {
                    return Err("interrupted".to_owned());
                }
                // What is left is the start of a line.
                if self.buf.len() > LIMIT {
                    return Err("reply too long".to_owned());
                }
                let (Some(stdin), Some(stdout)) = (self.stdin.as_mut(), self.stdout.as_mut())
                else {
                    return Err(ended());
                };
                let mut both = [
                    PollFd::new(stdout.as_fd(), PollFlags::POLLIN),
                    PollFd::new(stdin.as_fd(), PollFlags::POLLOUT),
                ];
                let mut one = [PollFd::new(stdout.as_fd(), PollFlags::POLLIN)];
                let watched: &mut [PollFd<'_>] =
                    if sent < out.len() { &mut both } else { &mut one };
                // A signal that comes just before the wait does not end it: the next round sees it.
                let _ = poll(watched, PollTimeout::from(50_u8));
                if let Some(rest) = out.as_bytes().get(sent..).filter(|rest| !rest.is_empty()) {
                    match stdin.write(rest) {
                        Ok(size) => sent += size,
                        Err(err) if is_retry(&err) => {}
                        Err(_) => return Err(ended()),
                    }
                }
                let mut bytes = [0; 16384];
                match stdout.read(&mut bytes) {
                    Ok(size @ 1..) => {
                        let read = bytes.get(..size).unwrap_or_default();
                        lines = read.contains(&b'\n');
                        self.buf.extend_from_slice(read);
                    }
                    Err(err) if is_retry(&err) => {}
                    Ok(_) | Err(_) => return Err(ended()),
                }
            }
        })
    }
}

/// A read or write that has to be tried again.
fn is_retry(err: &io::Error) -> bool {
    matches!(err.kind(), io::ErrorKind::Interrupted | io::ErrorKind::WouldBlock)
}

impl Drop for Helper {
    fn drop(&mut self) {
        self.close();
    }
}

/// The result of a method of a handle for the Lua wrapper of the prelude: true and the value, or false
/// and the text of the error. An error that is no Lua error object has no stack trace to read.
fn answer(lua: &Lua, done: Done<Value>) -> Result<(bool, Value)> {
    match done {
        Ok(value) => Ok((true, value)),
        Err(text) => Ok((false, Value::String(lua.create_string(text)?))),
    }
}

impl UserData for Helper {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method_mut("call", |lua, this, (method, params): (String, Value)| {
            let mut ask = || {
                if this.stdout.is_none() {
                    return Err("helper closed".to_owned());
                }
                let params = to_json(&params, 0)?;
                // A helper that failed or was interrupted has no more replies to give.
                let reply = this.exchange(&method, &params).inspect_err(|_| this.close())?;
                if let Some(error) = reply.get("error").filter(|error| !error.is_null()) {
                    return Err(error.as_str().map_or_else(|| error.to_string(), str::to_owned));
                }
                from_json(lua, reply.get("result").unwrap_or(&serde_json::Value::Null))
            };
            answer(lua, ask())
        });
        methods.add_method_mut("close", |_, this, ()| {
            this.close();
            Ok(())
        });
    }
}

/// The JSON of a Lua value. A table is an array when it is a sequence, else an object with string keys.
pub(crate) fn to_json(value: &Value, depth: usize) -> Done<serde_json::Value> {
    let bad = |what: &str| format!("{what} can not be JSON");
    Ok(match value {
        Value::Nil => serde_json::Value::Null,
        Value::Boolean(value) => (*value).into(),
        Value::Integer(value) => (*value).into(),
        Value::Number(value) => Number::from_f64(*value).ok_or_else(|| bad("a number"))?.into(),
        Value::String(text) => {
            text.to_str().map_err(|_| bad("text that is not UTF-8"))?.to_string().into()
        }
        Value::Table(table) if depth < DEPTH => {
            let pairs = table
                .pairs::<Value, Value>()
                .collect::<Result<Vec<_>>>()
                .map_err(|err| err.to_string())?;
            // The keys are exactly 1..n when the table has n pairs and each index up to n is set.
            let items: Option<Vec<Value>> = (1..=table.raw_len())
                .map(|n| table.raw_get::<Value>(n).ok().filter(|item| !item.is_nil()))
                .collect();
            if let Some(items) = items.filter(|items| items.len() == pairs.len()) {
                let items = items.iter().map(|item| to_json(item, depth + 1));
                serde_json::Value::Array(items.collect::<Done<_>>()?)
            } else {
                let mut object = Map::new();
                for (key, item) in &pairs {
                    let Value::String(key) = key else {
                        return Err(bad("a key that is no string"));
                    };
                    let key = key.to_str().map_err(|_| bad("a key that is not UTF-8"))?;
                    drop(object.insert(key.to_string(), to_json(item, depth + 1)?));
                }
                object.into()
            }
        }
        Value::Table(_) => return Err(bad("a table that nests so deep")),
        other @ (Value::LightUserData(_)
        | Value::Function(_)
        | Value::Thread(_)
        | Value::UserData(_)
        | Value::Error(_)
        | Value::Other(_)) => return Err(bad(&format!("a {}", other.type_name()))),
    })
}

/// The Lua value of JSON: `null` is `nil`. A whole number that Lua can not hold is an error.
pub(crate) fn from_json(lua: &Lua, json: &serde_json::Value) -> Done<Value> {
    let lua_error = |err: Error| err.to_string();
    Ok(match json {
        serde_json::Value::Null => Value::Nil,
        serde_json::Value::Bool(value) => Value::Boolean(*value),
        serde_json::Value::Number(number) => match (number.as_i64(), number.as_f64()) {
            (Some(whole), _) => Value::Integer(whole),
            (None, Some(float)) if number.is_f64() => Value::Number(float),
            _ => return Err(format!("{number}: a number that Lua can not hold")),
        },
        serde_json::Value::String(text) => {
            Value::String(lua.create_string(text).map_err(lua_error)?)
        }
        serde_json::Value::Array(items) => {
            let table = lua.create_table().map_err(lua_error)?;
            for (n, item) in items.iter().enumerate() {
                table.raw_set(n + 1, from_json(lua, item)?).map_err(lua_error)?;
            }
            Value::Table(table)
        }
        serde_json::Value::Object(object) => {
            let table = lua.create_table().map_err(lua_error)?;
            for (key, item) in object {
                table.raw_set(key.as_str(), from_json(lua, item)?).map_err(lua_error)?;
            }
            Value::Table(table)
        }
    })
}
