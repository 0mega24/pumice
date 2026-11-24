//! The Lua state of an interactive shell: `config.lua`, the `lua` built-in and the table `psh` (0010).

use std::cell::{Cell, RefCell};
use std::io::{self, Write};

use mlua::{
    Error, FromLua, Function, HookTriggers, IntoLua, IntoLuaMulti, Lua, LuaString, MultiValue,
    Result, Table, Value, VmState,
};
use psh_editor::{Prompt, Style, is_sgr};

use crate::history;
use crate::prompt;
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
    theme = call("theme"),
    abbr = function(name, text, opts)
        return check(host.call(opts and opts.anywhere and "abbr anywhere" or "abbr", name, text))
    end,
}
host.specs = {}

-- The functions stay here; the shell knows the names.
local commands = {}
function psh.command(name, fn, opts)
    check(host.call("command", name, opts and opts.desc))
    commands[name] = fn
end
function host.invoke(name, args)
    return commands[name](args)
end

-- The parts of the prompt, each a list of segments with their text, and the async segments of all.
local parts, async = {}, {}

-- A segment has no text when its function gives none.
local function shown(value)
    return tostring(value or "")
end

-- Adds the segments of `value` to `part`, and the async ones to `commands` too.
local function add(part, commands, value)
    local kind = type(value)
    if kind == "string" then
        part[#part + 1] = { text = value }
    elseif kind == "function" then
        part[#part + 1] = { draw = value }
    elseif kind ~= "table" then
        error("a segment can not be a " .. kind, 0)
    elseif value.async == nil then
        for _, one in ipairs(value) do
            add(part, commands, one)
        end
    else
        local argv, render = value.async, value.render
        local good = type(argv) == "table" and #argv > 0
        for _, arg in ipairs(good and argv or {}) do
            good = good and type(arg) == "string" and not arg:find("\0")
        end
        if not good then
            error("async: a list of strings expected", 0)
        elseif type(render) ~= "function" then
            error("render: a function expected", 0)
        end
        local segment = { text = shown(value.placeholder), argv = argv, render = render }
        part[#part + 1], commands[#commands + 1] = segment, segment
    end
end

function psh.prompt(spec)
    return check(pcall(function()
        local new, commands = { left = {}, right = {} }, {}
        for name, value in pairs(spec) do
            if name ~= "left" and name ~= "right" and name ~= "transient" then
                error(tostring(name) .. ": no such part of the prompt", 0)
            end
            new[name] = {}
            add(new[name], commands, value)
        end
        parts, async = new, commands
        assert(host.call("prompt"))
    end))
end

local function text(part)
    local texts = {}
    for n, segment in ipairs(part or {}) do
        texts[n] = segment.text
    end
    return part and table.concat(texts)
end

-- Gives the texts of a new prompt (`ended` is 0), or of the same one after the command of the async
-- segment `ended` wrote `out`. Each function sees `status` as `$?`.
function host.prompt(status, ended, out, code)
    if ended > 0 then
        async[ended].text = shown(async[ended].render(out, code))
    else
        for _, part in pairs(parts) do
            for _, segment in ipairs(part) do
                if segment.draw then
                    segment.text = shown(segment.draw())
                    host.call("status", status)
                end
            end
        end
        for n, segment in ipairs(async) do
            assert(host.call("start", n, segment.argv))
        end
    end
    return text(parts.left), text(parts.right), text(parts.transient)
end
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

/// A value or the message of an error, or the flow that ends the shell.
pub(crate) type Outcome<T> = std::result::Result<std::result::Result<T, String>, Flow>;

/// Runs `chunk`, called `name` in messages, with the table `psh` on the shell `sh`. Gives 1 after it
/// reports an error, or the flow that ends the shell.
pub(crate) fn run(sh: &mut Shell, name: &str, chunk: &[u8]) -> Exec {
    finish(sh, name, |lua, _| lua.load(chunk).set_name(name).exec().map(|()| 0))
}

/// Runs the function of the command `name` of `psh.command` with the operands `args`. Gives its
/// status, or 1 after it reports an error.
pub(crate) fn command(sh: &mut Shell, name: &[u8], args: &[Vec<u8>]) -> Exec {
    finish(sh, &String::from_utf8_lossy(name), |lua, host| {
        let invoke: Function = host.raw_get("invoke")?;
        let args = lua.create_sequence_from(
            args.iter().map(|arg| lua.create_string(arg)).collect::<Result<Vec<_>>>()?,
        )?;
        let status: Option<i64> = invoke.call((lua.create_string(name)?, args))?;
        Ok(status.unwrap_or(0).to_le_bytes()[0])
    })
}

/// Makes an entry that runs `body`. Gives its status, 1 after it reports an error, or the flow that
/// ends the shell.
fn finish(sh: &mut Shell, name: &str, body: impl FnOnce(&Lua, &Table) -> Result<u8>) -> Exec {
    attempt(sh, name, body).map(|result| {
        result.unwrap_or_else(|text| {
            // A diagnostic that can not be written has nowhere else to go.
            drop(writeln!(io::stderr(), "{text}"));
            1
        })
    })
}

/// An async segment whose command ended, with the output and the status of the command.
pub(crate) type Ended<'a> = (usize, &'a [u8], u8);

/// The prompt of `psh.prompt` for a new line, or for the same one after `ended`; or the message of an
/// error in it.
pub(crate) fn prompt(sh: &mut Shell, ended: Option<Ended<'_>>) -> Outcome<Prompt> {
    let status = sh.status;
    let (segment, out, code) = ended.unwrap_or_default();
    attempt(sh, "prompt", |lua, host| {
        let draw: Function = host.get("prompt")?;
        let (left, right, transient): (LuaString, LuaString, Option<LuaString>) =
            draw.call((status, segment, lua.create_string(out)?, code))?;
        let text = |part: LuaString| part.to_string_lossy();
        Ok(Prompt { left: text(left), right: text(right), transient: transient.map(text) })
    })
}

/// Runs `body` with the table `psh` on the shell `sh`. An error with no place in a file gets `name`.
fn attempt<T>(
    sh: &mut Shell,
    name: &str,
    body: impl FnOnce(&Lua, &Table) -> Result<T>,
) -> Outcome<T> {
    let leave = Cell::new(None);
    let result = enter(sh, &leave, body);
    if let Some(flow) = leave.get() {
        return Err(flow);
    }
    Ok(result.map_err(|err| {
        let text = message(&err);
        if has_place(&text) {
            return format!("psh: {text}");
        }
        // The `@` or `=` of a chunk name is not part of the file.
        format!("psh: {}: {text}", name.trim_start_matches(['@', '=']))
    }))
}

/// The words that a spec has, each with its description, which can be empty, and the text for the
/// menu, which is empty when it is the word. Then, when a file can
/// come there, the number of bytes before its name.
type Words = (Vec<[String; 3]>, Option<usize>);

/// The words that the spec of the command `words[0]` has for `current`, the word after `words`.
pub(crate) fn complete(sh: &mut Shell, words: &[String], current: &str) -> Outcome<Words> {
    attempt(sh, "psh.complete", |lua, host| {
        let ready: Option<Function> = host.raw_get("complete")?;
        let complete = if let Some(complete) = ready {
            complete
        } else {
            let made: Function = lua.load(COMPLETE).set_name("=psh.complete").call(host)?;
            host.raw_set("complete", &made)?;
            made
        };
        complete.call((words, current))
    })
}

/// Lua reaches the shell only through `call`, which lives as long as the scope. An entry inside an
/// entry (`psh.run` of the `lua` built-in) has its own.
fn enter<T>(
    sh: &mut Shell,
    leave: &Cell<Option<Flow>>,
    body: impl FnOnce(&Lua, &Table) -> Result<T>,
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
        let result = body(&lua, &host);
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
        // `PS1` is marked, so that setting it later takes the prompt back (0003).
        "prompt" => {
            sh.vars.entry(b"PS1".to_vec()).or_default().lua = true;
            Ok(MultiValue::new())
        }
        "status" => {
            sh.status = u8::from_lua(key, lua)?;
            Ok(MultiValue::new())
        }
        "start" => {
            let argv: Vec<LuaString> = Vec::from_lua(value, lua)?;
            let argv: Vec<_> = argv.iter().map(|arg| arg.as_bytes().to_vec()).collect();
            prompt::start(sh, usize::from_lua(key, lua)?, &argv)
                .map_err(|err| Error::runtime(sys::error_text(&err)))?;
            Ok(MultiValue::new())
        }
        "theme" => set_theme(sh, &Table::from_lua(key, lua)?),
        "run" => run_code(sh, lua, leave, key),
        "output" => {
            // The terminal is the editor's.
            let code = format!("exec </dev/null 2>/dev/null\n{}", code(lua, key)?);
            let out = subst::helper(sh, code);
            let out = out.map_err(|err| Error::runtime(sys::error_text(&err)))?;
            lua.create_string(out)?.into_lua_multi(lua)
        }
        "spec" => {
            let name = text(lua, key)?;
            SPECS.iter().find(|spec| spec.0 == name).map(|spec| spec.1).into_lua_multi(lua)
        }
        "command" => {
            let name = text(lua, key)?;
            if !value.is_nil() {
                drop(sh.docs.insert(name.clone(), text(lua, value)?));
            }
            sh.commands.insert(name);
            Ok(MultiValue::new())
        }
        "abbr" | "abbr anywhere" => {
            drop(sh.abbrs.insert(text(lua, key)?, (text(lua, value)?, op == "abbr anywhere")));
            Ok(MultiValue::new())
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

/// `psh.theme`: changes the colors that it names.
fn set_theme(sh: &mut Shell, theme: &Table) -> Result<MultiValue> {
    for pair in theme.pairs::<String, String>() {
        let (name, sgr) = pair?;
        let style = Style::named(&name)
            .ok_or_else(|| Error::runtime(format_args!("{name}: no such color")))?;
        if !is_sgr(&sgr) {
            return Err(Error::runtime(format_args!("{name}: not a color sequence")));
        }
        drop(sh.theme.insert(style, sgr));
    }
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
