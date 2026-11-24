//! The Lua state of an interactive shell: `config.lua`, the `lua` built-in and the table `psh` (0010).

use std::cell::{Cell, RefCell};
use std::io::{self, Write};

use mlua::{
    Error, FromLua, Function, HookTriggers, IntoLua, IntoLuaMulti, Lua, LuaString, MultiValue,
    Result, Table, Value, VmState,
};

use psh_syntax::Program;

use crate::history;
use crate::redir::capture;
use crate::script::run_text;
use crate::shell::{Exec, Flow, Shell, is_name};
use crate::subst;
use crate::sys;

/// The name in the Lua registry of the table that holds the function `call` of the current entry.
const HOST: &str = "psh";

/// Makes the table `psh`. `host.call` is the function of the entry that runs now, so a function that
/// a chunk keeps works in every later entry.
const PRELUDE: &str = r#"
local host = ...

-- The caller is the level 2, because each call of `check` is a tail call.
local function check(ok, ...)
    if ok then
        return ...
    end
    error(..., 2)
end

local function call(op)
    return function(...)
        return check(host.call(op, ...))
    end
end

local function view(op)
    return setmetatable({}, {
        __index = function(_, name)
            return check(host.call(op, name))
        end,
        __newindex = function(_, name, value)
            return check(host.call("set " .. op, name, value))
        end,
        __metatable = false,
    })
end

psh = {
    api = "0.1.0",
    var = view("var"),
    env = view("env"),
    opt = view("opt"),
    alias = call("alias"),
    run = call("run"),
    args = {
        from = function(command)
            return function()
                local found = {}
                for line in check(host.call("output", command)):gmatch("[^\n]+") do
                    found[#found + 1] = { line:match("^([^\t]*)\t?(.*)$") }
                end
                return found
            end
        end,
    },
    complete = function(command, spec)
        if type(command) ~= "string" or type(spec) ~= "table" then
            error("psh.complete: a command and a spec expected", 2)
        end
        host.specs[command] = spec
    end,
}
host.specs = {}
os.exit = call("exit")

-- The descriptors are the shell's: a buffer would hold bytes past a redirection or a fork, and
-- read bytes that belong to the next command.
io.stdin:setvbuf("no")
io.stdout:setvbuf("no")
"#;

/// Makes the function that completes with the specs, at the first use.
const COMPLETE: &str = include_str!("complete.lua");

/// The specs of `psh.complete` that ship in psh, by command.
const SPECS: [(&[u8], &str); 4] = [
    (b"cargo", include_str!("../completions/cargo.lua")),
    (b"git", include_str!("../completions/git.lua")),
    (b"make", include_str!("../completions/make.lua")),
    (b"ssh", include_str!("../completions/ssh.lua")),
];

/// Runs `config.lua`. A file that can not be read is passed over, as the other startup files.
pub(crate) fn config(sh: &mut Shell) -> Exec {
    let Some(dir) = sh.xdg_dir(b"XDG_CONFIG_HOME", ".config") else {
        return Ok(0);
    };
    let path = dir.join("pumice/config.lua");
    match std::fs::read(&path) {
        Ok(text) => run(sh, &format!("@{}", path.display()), &text),
        Err(_) => Ok(0),
    }
}

/// Runs `chunk`, called `name` in messages, with the table `psh` on the shell `sh`. Gives 1 after it
/// reports an error, or the flow that ends the shell.
pub(crate) fn run(sh: &mut Shell, name: &str, chunk: &[u8]) -> Exec {
    let leave = Cell::new(None);
    let result = enter(sh, &leave, |lua| lua.load(chunk).set_name(name).exec());
    if let Some(flow) = leave.get() {
        return Err(flow);
    }
    let Err(err) = result else {
        return Ok(0);
    };
    // The `@` or `=` of a chunk name is not part of the file. A diagnostic that can not be written
    // has nowhere else to go.
    drop(writeln!(io::stderr(), "{}", diagnostic(&err, name.trim_start_matches(['@', '=']))));
    Ok(1)
}

/// The words that the spec of the command `words[0]` has for `current`, the word after `words`, each
/// with its description, which can be empty. Then, when a file can come there, the number of bytes
/// of `current` before its name. An error is a message for the user. `leave` gets the flow that ends
/// the shell.
pub(crate) fn complete(
    sh: &mut Shell,
    leave: &Cell<Option<Flow>>,
    words: &[String],
    current: &str,
) -> std::result::Result<(Vec<[String; 2]>, Option<usize>), String> {
    let result = enter(sh, leave, |lua| {
        let host: Table = lua.named_registry_value(HOST)?;
        let ready: Option<Function> = host.raw_get("complete")?;
        let complete = if let Some(complete) = ready {
            complete
        } else {
            let made: Function = lua.load(COMPLETE).set_name("=psh.complete").call(&host)?;
            host.raw_set("complete", &made)?;
            made
        };
        complete.call((words, current))
    });
    result.map_err(|err| diagnostic(&err, "psh.complete"))
}

/// The message of `err`, with its place or else `name`.
fn diagnostic(err: &Error, name: &str) -> String {
    let text = message(err);
    if has_place(&text) { format!("psh: {text}") } else { format!("psh: {name}: {text}") }
}

/// Lua reaches the shell only through `call`, which lives as long as the scope. An entry inside an
/// entry (`psh.run` of the `lua` built-in) has its own.
fn enter<T>(
    sh: &mut Shell,
    leave: &Cell<Option<Flow>>,
    body: impl FnOnce(&Lua) -> Result<T>,
) -> Result<T> {
    let lua = state(sh)?;
    let host: Table = lua.named_registry_value(HOST)?;
    let outer: Value = host.raw_get("call")?;
    watch(&lua, 10_000)?;
    let shell = RefCell::new(sh);
    lua.scope(|scope| {
        let entry = scope.create_function(|_, (op, key, value): (String, Value, Value)| {
            // A coroutine that ended with `os.exit` gives its caller a few more instructions.
            if leave.get().is_some() {
                return Err(Error::runtime("exit"));
            }
            // A finalizer can run while a call is under way.
            let mut shell = shell.try_borrow_mut().map_err(|_| Error::runtime("psh is busy"))?;
            match call(&mut shell, &lua, leave, &op, (key, value)) {
                Ok(mut values) => {
                    values.push_front(Value::Boolean(true));
                    Ok(values)
                }
                Err(err) if leave.get().is_none() => (false, message(&err)).into_lua_multi(&lua),
                Err(err) => {
                    unwind(&lua)?;
                    Err(err)
                }
            }
        })?;
        host.raw_set("call", entry)?;
        let result = body(&lua);
        host.raw_set("call", outer)?;
        result
    })
}

/// The Lua state of the shell, made at the first use.
fn state(sh: &mut Shell) -> Result<Lua> {
    if let Some(lua) = &sh.lua {
        return Ok(lua.clone());
    }
    let lua = Lua::new();
    let host = lua.create_table()?;
    lua.load(PRELUDE).set_name("=psh").call::<()>(&host)?;
    lua.set_named_registry_value(HOST, host)?;
    sh.lua = Some(lua.clone());
    Ok(lua)
}

/// Makes Ctrl-C stop the chunk. Looks for the signal after each `every` instructions.
fn watch(lua: &Lua, every: u32) -> Result<()> {
    lua.set_global_hook(HookTriggers::new().every_nth_instruction(every), |lua, debug| {
        if !sys::is_pending(sys::SIGINT) {
            return Ok(VmState::Continue);
        }
        // The signal stays pending, so from here each instruction fails, also after a `pcall`.
        watch(lua, 1)?;
        let file = debug.source().short_src.unwrap_or_default().into_owned();
        let line = debug.current_line().unwrap_or(0);
        Err(Error::runtime(format_args!("{file}:{line}: interrupted")))
    })
}

/// Makes each instruction fail, so that a `pcall` does not keep the chunk when the shell ends. A
/// hook belongs to one coroutine: each one that still runs sets its own when it fails.
fn unwind(lua: &Lua) -> Result<()> {
    lua.set_global_hook(HookTriggers::new().every_nth_instruction(1), |lua, _| {
        unwind(lua)?;
        Err(Error::runtime("exit"))
    })
}

/// True when `text` starts with a place, as in `file:line: message`.
fn has_place(text: &str) -> bool {
    let place = text.split_once(": ").and_then(|(head, _)| head.rsplit_once(':'));
    place.is_some_and(|(_, line)| line.parse::<u32>().is_ok())
}

/// The text of `err`, with no stack trace.
fn message(err: &Error) -> String {
    if let Error::CallbackError { cause, .. } = err {
        return message(cause);
    }
    let text = if let Error::RuntimeError(text) | Error::SyntaxError { message: text, .. } = err {
        text.clone()
    } else {
        err.to_string()
    };
    text.split_once("\nstack traceback:").map_or(text.as_str(), |(head, _)| head).to_owned()
}

/// Does what a function or a field of `psh` asks for. When the shell ends, `leave` gets the flow and
/// the error unwinds the chunk.
fn call(
    sh: &mut Shell,
    lua: &Lua,
    leave: &Cell<Option<Flow>>,
    op: &str,
    (key, value): (Value, Value),
) -> Result<MultiValue> {
    match op {
        "exit" => {
            let status = if let Value::Boolean(ok) = key {
                u8::from(!ok)
            } else {
                Option::<i64>::from_lua(key, lua)?.unwrap_or(0).to_le_bytes()[0]
            };
            leave.set(Some(Flow::Exit(status)));
            Err(Error::runtime("exit"))
        }
        "alias" => {
            let (name, value) = (text(lua, key)?, text(lua, value)?);
            drop(sh.aliases.insert(name, value));
            Ok(MultiValue::new())
        }
        "run" => run_code(sh, lua, leave, key),
        "output" => {
            // The terminal is the editor's.
            let code = format!("exec </dev/null 2>/dev/null\n{}", code(lua, key)?);
            let out = subst::output(sh, "", 0, (&Program::default(), Some(&code)));
            let out = out.map_err(|_| Error::runtime("the command can not start"))?;
            lua.create_string(out)?.into_lua_multi(lua)
        }
        "spec" => {
            let name = text(lua, key)?;
            SPECS.iter().find(|spec| spec.0 == name).map(|spec| spec.1).into_lua_multi(lua)
        }
        "var" | "env" => {
            let var = sh.vars.get(&text(lua, key)?).filter(|var| op == "var" || var.exported);
            let found = var.and_then(|var| var.value.as_deref());
            found.map(|bytes| lua.create_string(bytes)).transpose()?.into_lua_multi(lua)
        }
        "opt" => match text(lua, key)?.as_slice() {
            b"history_size" => history::size(sh).into_lua_multi(lua),
            b"ignore_dups" => (!sh.history.keep_dups).into_lua_multi(lua),
            b"ignore_space" => (!sh.history.keep_spaced).into_lua_multi(lua),
            name => Err(no_option(name)),
        },
        "set opt" => set_option(sh, lua, &text(lua, key)?, value),
        _ => set_variable(sh, lua, &text(lua, key)?, value, op == "set env"),
    }
}

/// `psh.run(code)`: the status and the two outputs of `code` in the shell environment of now.
fn run_code(
    sh: &mut Shell,
    lua: &Lua,
    leave: &Cell<Option<Flow>>,
    key: Value,
) -> Result<MultiValue> {
    let code = code(lua, key)?;
    let (result, [out, err]) = capture(sh, |sh| {
        // A `break` does not reach the loops around the chunk.
        let depth = std::mem::take(&mut sh.loop_depth);
        let result = run_text(sh, code);
        sh.loop_depth = depth;
        result
    })
    .map_err(|err| Error::runtime(sys::error_text(&err)))?;
    let status = match result {
        Err(Flow::Error(130)) => {
            // The shell took the Ctrl-C of the command; it stops the chunk and the line around it too.
            drop(sys::kill(sys::pid(), sys::SIGINT));
            watch(lua, 1)?;
            return Err(Error::runtime("interrupted"));
        }
        Ok(status) | Err(Flow::Return(status) | Flow::Error(status) | Flow::Fatal(status)) => {
            status
        }
        Err(flow @ (Flow::Exit(_) | Flow::Break(_) | Flow::Continue(_))) => {
            leave.set(Some(flow));
            return Err(Error::runtime("exit"));
        }
    };
    (status, lua.create_string(out)?, lua.create_string(err)?).into_lua_multi(lua)
}

fn set_variable(
    sh: &mut Shell,
    lua: &Lua,
    name: &[u8],
    value: Value,
    export: bool,
) -> Result<MultiValue> {
    let shown = String::from_utf8_lossy(name);
    if !is_name(name) {
        return Err(Error::runtime(format_args!("{shown}: not a valid name")));
    }
    let exported = sh.vars.get(name).is_some_and(|var| var.exported);
    let done = if !value.is_nil() {
        sh.set_var(name, text(lua, value)?)
    } else if export && !exported {
        Ok(())
    } else {
        sh.unset_var(name)
    };
    done.map_err(|_| Error::runtime(format_args!("{shown}: is read only")))?;
    if let Some(var) = sh.vars.get_mut(name) {
        var.exported |= export;
    }
    Ok(MultiValue::new())
}

/// `psh.opt` (0011). The size is `HISTSIZE`, so that a shell startup file can override it.
fn set_option(sh: &mut Shell, lua: &Lua, name: &[u8], value: Value) -> Result<MultiValue> {
    if name == b"history_size" {
        let size = usize::from_lua(value, lua)?.into_lua(lua)?;
        return set_variable(sh, lua, b"HISTSIZE", size, false);
    }
    let keep = match name {
        b"ignore_dups" => &mut sh.history.keep_dups,
        b"ignore_space" => &mut sh.history.keep_spaced,
        _ => return Err(no_option(name)),
    };
    let Value::Boolean(ignore) = value else {
        let name = String::from_utf8_lossy(name);
        return Err(Error::runtime(format_args!("{name}: true or false expected")));
    };
    *keep = !ignore;
    Ok(MultiValue::new())
}

/// A string or a number as the text of a variable, which has no NUL.
fn text(lua: &Lua, value: Value) -> Result<Vec<u8>> {
    let text = LuaString::from_lua(value, lua)?.as_bytes().to_vec();
    if text.contains(&0) { Err(Error::runtime("a NUL byte in the text")) } else { Ok(text) }
}

/// Shell code.
fn code(lua: &Lua, value: Value) -> Result<String> {
    String::from_utf8(text(lua, value)?).map_err(|_| Error::runtime("not valid UTF-8"))
}

fn no_option(name: &[u8]) -> Error {
    Error::runtime(format_args!("{}: no such option", String::from_utf8_lossy(name)))
}
