//! `psh.spawn`: a helper program with a JSON-lines channel (0010, 0015).

use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::{AsFd, AsRawFd};
use std::time::Duration;

use mlua::{Error, Lua, Result, UserData, UserDataMethods, Value};
use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
use serde_json::{Map, Number};

use crate::builtin::trap;
use crate::exec::{exec_external, program_at, search};
use crate::redir::high;
use crate::shell::Shell;
use crate::sys::{self, Disposition, Group, Open, Waited};

/// The longest line that a helper may write.
const LIMIT: usize = 16 * 1024 * 1024;

/// How deep a table may nest, so that a table that holds itself is an error.
const DEPTH: usize = 64;

/// A helper process: pipes on its standard input and output, and its own process group.
pub(crate) struct Helper {
    pid: i32,
    stdin: Option<File>,

    /// `None` once the handle is closed.
    stdout: Option<File>,
    buf: Vec<u8>,
    id: u64,
}

/// Starts the program `argv[0]`, found on `PATH`, as a helper. It has `/dev/null` as its standard error
/// and the default signals (as the commands of the async segments, `prompt::start`).
pub(crate) fn start(sh: &mut Shell, argv: &[Vec<u8>]) -> Result<Helper> {
    let name = argv.first().filter(|name| !name.is_empty() && !name.contains(&b'/'));
    let name = name.ok_or_else(|| Error::runtime("no / in the name of the program"))?;
    let shown = String::from_utf8_lossy(name);
    let path = search(sh, name).ok_or_else(|| Error::runtime(format!("{shown}: not found")))?;
    // 0015: a plugin download never runs, also through a link or a `PATH` entry in the folder.
    let plugins =
        sh.xdg_dir(b"XDG_DATA_HOME", ".local/share").map(|dir| dir.join("pumice/plugins"));
    if let (Ok(real), Some(Ok(dir))) = (path.canonicalize(), plugins.map(|dir| dir.canonicalize()))
        && real.starts_with(dir)
    {
        return Err(Error::runtime(format!("{shown}: from a plugin")));
    }
    let os = |err: io::Error| Error::runtime(sys::error_text(&err));
    // High numbers: one of 0, 1 and 2 that is closed is not taken by these.
    let pipe = || -> Result<_> {
        let (read, write) = sys::pipe().map_err(os)?;
        Ok((high(read).map_err(os)?, high(write).map_err(os)?))
    };
    let (in_read, in_write) = pipe()?;
    let (out_read, out_write) = pipe()?;
    let null = high(sys::open_file(b"/dev/null", Open::ReadWrite).map_err(os)?).map_err(os)?;
    let program = program_at(sh, argv, Some(path));
    let parent = [in_write.as_raw_fd(), out_read.as_raw_fd()];
    let child = sys::spawn(Some(Group { id: 0, tty: None }), || {
        // A script with no `#!` runs in this process, so these do not close at an exec.
        parent.into_iter().for_each(sys::close);
        drop(std::mem::take(&mut sh.prompt));
        trap::set_interactive(sh, false);
        sys::unblock_signals();
        let placed = sys::dup_to(in_read.as_raw_fd(), 0)
            .and_then(|()| sys::move_fd(null, 2))
            .and_then(|()| sys::move_fd(out_write, 1));
        if placed.is_err() { 126 } else { exec_external("", 0, &program) }
    })
    .map_err(os)?;
    let (stdin, stdout) = (File::from(in_write), File::from(out_read));
    Ok(Helper { pid: child.id(), stdin: Some(stdin), stdout: Some(stdout), buf: Vec::new(), id: 0 })
}

impl Helper {
    /// Ends the helper: its input closes, and after 100 ms its group gets SIGKILL. The status is
    /// reaped. It does nothing for a handle that is closed.
    fn close(&mut self) {
        if self.stdout.take().is_none() {
            return;
        }
        self.stdin = None;
        let ended = (0..100).any(|_| {
            let done = !matches!(sys::wait_pid(self.pid, false, false), Waited::Running);
            if !done {
                std::thread::sleep(Duration::from_millis(1));
            }
            done
        });
        // The group can be gone: then there is no one to kill.
        drop(sys::kill(-self.pid, sys::SIGKILL));
        if !ended {
            let _ = sys::wait_pid(self.pid, true, false);
        }
    }

    /// Writes the request and reads lines until the one with its id.
    fn exchange(
        &mut self,
        method: &str,
        params: &serde_json::Value,
    ) -> std::result::Result<serde_json::Value, String> {
        let ended = || "helper ended".to_owned();
        self.id += 1;
        let id = self.id;
        let line = serde_json::json!({ "id": id, "method": method, "params": params });
        // A helper that ended must give an error, not SIGPIPE.
        sys::set_disposition(sys::SIGPIPE, Disposition::Ignore);
        let wrote = writeln!(self.stdin.as_ref().ok_or_else(ended)?, "{line}");
        sys::set_start_disposition(sys::SIGPIPE);
        wrote.map_err(|_| ended())?;
        loop {
            while let Some(end) = self.buf.iter().position(|&byte| byte == b'\n') {
                let reply: Vec<u8> = self.buf.drain(..=end).collect();
                // Another id and a line that is no JSON are not for this call.
                if let Ok(reply) = serde_json::from_slice::<serde_json::Value>(&reply)
                    && reply.get("id").and_then(serde_json::Value::as_u64) == Some(id)
                {
                    return Ok(reply);
                }
            }
            if sys::is_pending(sys::SIGINT) {
                return Err("interrupted".to_owned());
            }
            let stdout = self.stdout.as_mut().ok_or_else(ended)?;
            let mut fds = [PollFd::new(stdout.as_fd(), PollFlags::POLLIN)];
            // A signal that comes just before the wait does not end it: the next round sees it.
            if poll(&mut fds, PollTimeout::from(50_u8)).is_ok_and(|ready| ready > 0) {
                let mut bytes = [0; 4096];
                match stdout.read(&mut bytes) {
                    Ok(size @ 1..) if self.buf.len() < LIMIT => {
                        self.buf.extend_from_slice(bytes.get(..size).unwrap_or_default());
                    }
                    Err(err) if err.kind() == io::ErrorKind::Interrupted => {}
                    Ok(_) | Err(_) => return Err(ended()),
                }
            }
        }
    }
}

impl Drop for Helper {
    fn drop(&mut self) {
        self.close();
    }
}

/// The result of a method of a handle for the Lua wrapper of the prelude: true and the value, or false
/// and the text of the error. An error that is no Lua error object has no stack trace to read.
fn answer(lua: &Lua, done: std::result::Result<Value, String>) -> Result<(bool, Value)> {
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
                    .map_err(|err| err.to_string())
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
fn to_json(value: &Value, depth: usize) -> std::result::Result<serde_json::Value, String> {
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
                serde_json::Value::Array(items.collect::<std::result::Result<_, _>>()?)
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

/// The Lua value of JSON: `null` is `nil`.
fn from_json(lua: &Lua, json: &serde_json::Value) -> Result<Value> {
    Ok(match json {
        serde_json::Value::Null => Value::Nil,
        serde_json::Value::Bool(value) => Value::Boolean(*value),
        serde_json::Value::Number(number) => number
            .as_i64()
            .map_or_else(|| Value::Number(number.as_f64().unwrap_or_default()), Value::Integer),
        serde_json::Value::String(text) => Value::String(lua.create_string(text)?),
        serde_json::Value::Array(items) => {
            let table = lua.create_table()?;
            for (n, item) in items.iter().enumerate() {
                table.raw_set(n + 1, from_json(lua, item)?)?;
            }
            Value::Table(table)
        }
        serde_json::Value::Object(object) => {
            let table = lua.create_table()?;
            for (key, item) in object {
                table.raw_set(key.as_str(), from_json(lua, item)?)?;
            }
            Value::Table(table)
        }
    })
}
