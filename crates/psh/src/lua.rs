//! The Lua state of an interactive shell: `config.lua`, the `lua` built-in and the table `psh` (0010).

use std::cell::{Cell, RefCell};
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::time::{Duration, Instant};

use mlua::{
    Error, FromLua, Function, HookTriggers, IntoLua, IntoLuaMulti, Lua, LuaString, MultiValue,
    Result, Table, Value, VmState,
};
use psh_editor::{Action, Bound, Prompt, Style, is_sgr};

use crate::builtin::{compgen, plugin, timings};
use crate::exec::search;
use crate::helper;
use crate::history;
use crate::ipc;
use crate::prompt;
use crate::redir::capture;
use crate::script::run_text;
use crate::shell::{Exec, Flow, Key, Shell};
use crate::subst;
use crate::sys;

/// The name in the Lua registry of the table that holds the function `call` of the current entry.
const HOST: &str = "psh";

/// Makes the table `psh`. `host.call` is the function of the entry that runs now, so a function that
/// a chunk keeps works in every later entry.
const PRELUDE: &str = r#"
local host = ...

-- `require` reads the folders of loaded plugins only, never the current folder or a C module.
package.path, package.cpath = "", ""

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

-- The functions that the shell calls live here: a key of `binds` is the bytes of a key, a list of
-- `hooks` is in the order of the calls of `psh.hook`.
local binds, hooks, busy = {}, {}, {}
host.binds, host.hooks, host.busy = binds, hooks, busy
local events = {
    startup = true, prompt = true, pre_exec = true, post_exec = true, cd = true,
    history_add = true, exit = true, not_found = true, ipc = true,
}
host.events = events

psh = {
    api = "0.1.0",
    var = view("var"),
    env = view("env"),
    opt = view("opt"),
    alias = call("alias"),
    run = call("run"),
    spawn = function(argv)
        local ok, raw = host.call("spawn", argv)
        if not ok then
            error(raw, 2)
        end
        -- The methods give the error as text, not as an error object that has a stack trace.
        return {
            call = function(_, method, params) return check(raw:call(method, params)) end,
            close = function() raw:close() end,
        }
    end,
    bind = call("bind"),
    editor = call("editor"),
    history = { search = call("history_search"), add = call("history_add") },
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
        -- The one for "*" is a function that gives the spec of a command that has none.
        if type(command) ~= "string" or type(spec) ~= (command == "*" and "function" or "table") then
            error("psh.complete: a command and a spec expected", 2)
        end
        host.specs[command] = spec
    end,
    theme = call("theme"),
    json = call("json"),
    abbr = function(name, text, opts)
        return check(host.call(opts and opts.anywhere and "abbr anywhere" or "abbr", name, text))
    end,
}
-- The specs of `psh.complete`, and the ones of plugins and of psh, loaded at their first use.
host.specs, host.found = {}, {}
function host.wake() end
host.spec = host.wake

-- The functions of `psh.async`, by the place of the call.
local asyncs = {}

function psh.async(argv, fn)
    if type(fn) ~= "function" then
        error("a function expected", 2)
    end
    local place = host.from(host.owner)
    local ok, message = host.call("async", place, argv)
    if not ok then
        error(message, 2)
    end
    asyncs[place] = fn
end

function host.done(place, ...)
    local fn = asyncs[place]
    asyncs[place] = nil
    local ok, result = host.limited(fn, ...)
    if not ok then
        result = ok == nil and "the function of psh.async at " .. place .. " took over 1 s: stopped"
            or tostring(result)
        io.stderr:write("psh: ", result, "\n")
    end
end

function psh.hook(event, fn)
    if not events[event] then
        error(tostring(event) .. ": no such event", 2)
    elseif type(fn) ~= "function" then
        error("a function expected", 2)
    end
    hooks[event] = hooks[event] or {}
    local from = host.from(host.owner)
    local id = host.stat(true, event, from)
    table.insert(hooks[event], { fn = fn, fails = 0, id = id, from = from })
end

-- Runs the functions of `event`. False when one gave `false`. A hook that fails 3 times in a row is
-- turned off, and one that fires itself (a `cd` in a `cd` hook) does not run again.
function host.fire(event, ...)
    if busy[event] then
        return true
    end
    busy[event] = true
    local keep = true
    for _, hook in ipairs(hooks[event]) do
        if hook.fails < 3 then
            -- The stub of a lazy plugin has no `id`: its time is the load.
            local since = hook.id and host.now()
            local run = since and event ~= "exit" and host.limited or pcall
            local ok, result = run(hook.fn, ...)
            if ok == nil then
                result = "the " .. event .. " hook of " .. hook.from .. " took over 1 s: stopped"
            end
            if since then
                host.ran(hook.id, since)
            end
            if ok then
                hook.fails = 0
                keep = keep and result ~= false
            else
                hook.fails = hook.fails + 1
                io.stderr:write("psh: ", tostring(result), "\n")
                if hook.fails == 3 then
                    io.stderr:write("psh: the ", event, " hook failed 3 times: turned off\n")
                end
            end
        end
    end
    busy[event] = nil
    return keep
end

-- The functions stay here; the shell knows the names.
local commands = {}
host.commands = commands
function host.command(name, fn, opts)
    check(host.call("command", name, opts and opts.desc))
    commands[name] = fn
end
function psh.command(name, fn, opts)
    if host.staged and type(name) == "string" then
        table.insert(host.staged, { name, fn, opts })
    else
        host.command(name, fn, opts)
    end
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
        -- A function gives the list at each prompt, from the status, the jobs and the columns.
        local good = type(argv) == "function" or type(argv) == "table" and #argv > 0
        for _, arg in ipairs(type(argv) == "table" and argv or {}) do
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
    local from = host.from(host.owner)
    return check(pcall(function()
        local new, commands = { left = {}, right = {} }, {}
        for name, value in pairs(spec) do
            if name ~= "left" and name ~= "right" and name ~= "transient" then
                error(tostring(name) .. ": no such part of the prompt", 0)
            end
            new[name] = {}
            add(new[name], commands, value)
            for n, segment in ipairs(new[name]) do
                segment.id = segment.draw and host.stat(false, name .. " " .. n, from)
            end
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
                    segment.text = shown(host.timed(segment.id, segment.draw))
                    host.call("status", status)
                end
            end
        end
        -- Below 0, the commands of the async segments stay.
        for n, segment in ipairs(ended == 0 and async or {}) do
            local argv = segment.argv
            if type(argv) == "function" then
                argv = argv(status, select(2, host.call("jobs")), select(2, host.call("columns")))
            end
            assert(host.call("start", n, argv))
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

/// `psh.plugin` and `psh.use`.
const PLUGIN: &str = include_str!("plugin.lua");

/// Loads the plugins and integrations, compiled at the first one.
const LOADER: &str = include_str!("loader.lua");

/// The integrations of `psh.use` (0016): the name, which is also the program (not for `command-not-found`), and the code.
const INTEGRATIONS: [(&str, &str); 8] = [
    ("atuin", include_str!("../integrations/atuin.lua")),
    ("carapace", include_str!("../integrations/carapace.lua")),
    ("command-not-found", include_str!("../integrations/command-not-found.lua")),
    ("direnv", include_str!("../integrations/direnv.lua")),
    ("fzf", include_str!("../integrations/fzf.lua")),
    ("mise", include_str!("../integrations/mise.lua")),
    ("starship", include_str!("../integrations/starship.lua")),
    ("zoxide", include_str!("../integrations/zoxide.lua")),
];

/// The specs of `psh.complete` that ship in psh, by command.
const SPECS: [(&[u8], &str); 4] = [
    (b"cargo", include_str!("../completions/cargo.lua")),
    (b"git", include_str!("../completions/git.lua")),
    (b"make", include_str!("../completions/make.lua")),
    (b"ssh", include_str!("../completions/ssh.lua")),
];

/// Runs `config.lua`, then loads the plugins of it. A file that can not be read is passed over, as the
/// other startup files. Gives the error of the file, which is shown too.
pub(crate) fn config(sh: &mut Shell) -> Outcome<()> {
    let Some(dir) = sh.xdg_dir(b"XDG_CONFIG_HOME", ".config") else {
        return Ok(Ok(()));
    };
    let path = dir.join("pumice/config.lua");
    let Ok(text) = std::fs::read(&path) else {
        return Ok(Ok(()));
    };
    // It sets `psh.plugin`, and `host.load` that loads the plugins.
    finish(sh, "psh.plugin", |lua, host| {
        lua.load(PLUGIN).set_name("=psh.plugin").call::<()>(host).map(|()| 0)
    })?;
    let name = format!("@{}", path.display());
    let ran = attempt(sh, &name, |lua, _| lua.load(&text).set_name(&name).exec())?;
    if let Err(message) = &ran {
        warn(message);
    }
    finish(sh, "psh.plugin", |_, host| host.get::<Function>("load")?.call::<()>(()).map(|()| 0))?;
    Ok(ran)
}

/// Forgets the Lua state, with its hooks, keys, commands and prompt, before `config.lua` runs again.
pub(crate) fn reset(sh: &mut Shell) {
    sh.prompt.reset();
    sh.lua = None;
    sh.commands.clear();
    if let Some(ps1) = sh.vars.get_mut(&b"PS1"[..]) {
        ps1.lua = false;
    }
}

/// Turns on the integrations that `config.lua` asked for with `psh.use`, after the last startup file.
pub(crate) fn integrations(sh: &mut Shell) -> Exec {
    if sh.lua.is_none() {
        return Ok(0);
    }
    finish(sh, "psh.use", |_, host| host.get::<Function>("use")?.call::<()>(()).map(|()| 0))
}

/// The source, the tag and, when its folder was found, the name of each plugin of `psh.plugin`. None in
/// a shell that is not interactive.
pub(crate) fn plugins(sh: &Shell) -> Vec<(String, Option<String>, Option<String>)> {
    let read = || -> Result<Vec<_>> {
        let Some(lua) = &sh.lua else { return Ok(Vec::new()) };
        let plugins: Option<Vec<Table>> =
            lua.named_registry_value::<Table>(HOST)?.get("plugins")?;
        let row = |p: &Table| Ok((p.get("source")?, p.get("tag")?, p.get("name")?));
        plugins.unwrap_or_default().iter().map(row).collect()
    };
    read().unwrap_or_default()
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
            warn(&text);
            1
        })
    })
}

/// An async segment whose command ended, with the output and the status of the command.
pub(crate) type Ended<'a> = (isize, &'a [u8], u8);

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

/// Calls the function of `psh.async` at `place`, whose command ended.
pub(crate) fn done(
    sh: &mut Shell,
    place: &str,
    out: &[u8],
    code: u8,
    err: &[u8],
) -> std::result::Result<(), Flow> {
    // A command that the function runs does not change `$?` of the one of the user.
    let status = sh.status;
    let result = attempt(sh, "psh.async", |lua, host| {
        let (out, err) = (lua.create_string(out)?, lua.create_string(err)?);
        host.get::<Function>("done")?.call::<()>((place, out, code, err))
    });
    sh.status = status;
    result.map(|result| result.unwrap_or_else(|text| warn(&text)))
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

/// Writes the message of an error. It has nowhere else to go when it can not be written.
fn warn(text: &str) {
    drop(writeln!(io::stderr(), "{text}"));
}

/// Runs the functions that `psh.hook` gave for `event`, with `args`. False when one answered
/// `false`. A shell with no such function does nothing. The flow that `os.exit` asks for is the error.
pub(crate) fn fire(
    sh: &mut Shell,
    event: &str,
    args: impl IntoLuaMulti,
) -> std::result::Result<bool, Flow> {
    let hooked = sh.lua.as_ref().is_some_and(|lua| {
        let hooks =
            lua.named_registry_value::<Table>(HOST).and_then(|host| host.get::<Table>("hooks"));
        hooks.and_then(|hooks| hooks.contains_key(event)).unwrap_or(false)
    });
    if !hooked {
        return Ok(true);
    }
    // A command that the hook runs does not change `$?` of the one of the user.
    let status = sh.status;
    let result = attempt(sh, event, |lua, host| {
        let mut args = args.into_lua_multi(lua)?;
        args.push_front(event.into_lua(lua)?);
        host.get::<Function>("fire")?.call::<bool>(args)
    });
    sh.status = status;
    result.map(|result| {
        result.unwrap_or_else(|text| {
            // An interrupt ends the hook where it stands, so the Lua code can not clear its own mark.
            let host = sh.lua.as_ref().and_then(|lua| lua.named_registry_value::<Table>(HOST).ok());
            if let Some(Ok(busy)) = host.map(|host| host.get::<Table>("busy")) {
                drop(busy.raw_set(event, Value::Nil));
            }
            warn(&text);
            true
        })
    })
}

/// What the key with these bytes does, when `psh.bind` gave it a meaning.
pub(crate) fn bound(sh: &Shell, key: &[u8]) -> Option<Bound> {
    let lua = sh.lua.as_ref()?;
    let host: Table = lua.named_registry_value(HOST).ok()?;
    let binds: Table = host.get("binds").ok()?;
    let bound: Value = binds.raw_get(lua.create_string(key).ok()?).ok()?;
    if let Value::Function(_) = bound {
        Some(Bound::Function)
    } else if let Value::String(name) = bound {
        Action::named(&name.to_str().ok()?).map(Bound::Action)
    } else {
        None
    }
}

/// Runs the function of the key `key` with the line and the byte index of the cursor. It gives the
/// new line and cursor, each one `nil` to keep it.
pub(crate) fn edit(
    sh: &mut Shell,
    key: &[u8],
    line: &mut String,
    cursor: &mut usize,
) -> std::result::Result<(), Flow> {
    let result = attempt(sh, "bind", |lua, host| {
        let function: Function = host.get::<Table>("binds")?.raw_get(lua.create_string(key)?)?;
        let (new, at): (Option<String>, Option<usize>) = function.call((line.as_str(), *cursor))?;
        if let Some(new) = new {
            *line = new;
        }
        let at = at.unwrap_or(*cursor).min(line.len());
        *cursor = (0..=at).rev().find(|&i| line.is_char_boundary(i)).unwrap_or(0);
        Ok(())
    });
    result.map(|result| result.unwrap_or_else(|text| warn(&text)))
}

/// The words that a spec has, each with its description, which can be empty, and the text for the
/// menu, which is empty when it is the word. Then, when a file can
/// come there, the number of bytes before its name. Then whether there is a spec.
type Words = (Vec<[String; 3]>, Option<usize>, bool);

/// The words that the spec of the command `words[0]` has for `current`, the word after `words`.
pub(crate) fn complete(sh: &mut Shell, words: &[String], current: &str) -> Outcome<Words> {
    // Restricted mode makes no Lua state: no command has a spec, and a file can come anywhere.
    if sh.options.restricted {
        return Ok(Ok((Vec::new(), Some(0), false)));
    }
    let bash = compgen::has_spec(sh, words.first().map_or("", String::as_str));
    attempt(sh, "psh.complete", |lua, host| {
        let ready: Option<Function> = host.raw_get("complete")?;
        let complete = if let Some(complete) = ready {
            complete
        } else {
            let made: Function = lua.load(COMPLETE).set_name("=psh.complete").call(host)?;
            host.raw_set("complete", &made)?;
            made
        };
        complete.call((words, current, bash))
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
    let since = Instant::now();
    let lua = Lua::new();
    let host = lua.create_table()?;
    timings::install(&lua, &host, &sh.timings)?;
    limit(&lua, &host)?;
    lua.load(PRELUDE).set_name("=psh").call::<()>(&host)?;
    lua.set_named_registry_value(HOST, host)?;
    sh.lua = Some(lua.clone());
    sh.timings.borrow_mut().step("lua prelude", since);
    Ok(lua)
}

/// `host.limited(fn, ...)`: `pcall` with the time limit of a hook (0046), or nil when the time was
/// over. No Lua code runs between the end of `fn` and the end of the limit: it would be stopped.
fn limit(lua: &Lua, host: &Table) -> Result<()> {
    let pcall: Function = lua.globals().get("pcall")?;
    let limited = lua.create_function(move |lua, args: MultiValue| {
        // The limit of a hook holds for the hooks that it fires.
        if sys::deadline().is_some() {
            return pcall.call::<MultiValue>(args);
        }
        sys::set_deadline(Some(Instant::now() + sys::HOOK_LIMIT));
        let result = pcall.call::<MultiValue>(args);
        let over = sys::time_over();
        sys::set_deadline(None);
        if !over {
            return result;
        }
        sys::clear_interrupt();
        watch(lua, 10_000)?;
        Value::Nil.into_lua_multi(lua)
    })?;
    host.set("limited", limited)
}

/// Makes Ctrl-C and the end of the time of a hook stop the chunk. Looks for them after each `every`
/// instructions.
pub(crate) fn watch(lua: &Lua, every: u32) -> Result<()> {
    lua.set_global_hook(HookTriggers::new().every_nth_instruction(every), |lua, debug| {
        if !sys::is_pending(sys::SIGINT) && !sys::time_over() {
            return Ok(VmState::Continue);
        }
        // The signal stays pending, and the time over, so from here each instruction fails, also after a `pcall`. A plugin
        // that loads can not drop its commands.
        watch(lua, 1)?;
        if let Ok(host) = lua.named_registry_value::<Table>(HOST) {
            host.raw_set("staged", Value::Nil)?;
            host.raw_set("owner", Value::Nil)?;
        }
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
pub(crate) fn message(err: &Error) -> String {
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
            sh.prompt.changed = true;
            sh.vars.entry(b"PS1".to_vec()).or_default().lua = true;
            Ok(MultiValue::new())
        }
        "status" => {
            sh.status = u8::from_lua(key, lua)?;
            Ok(MultiValue::new())
        }
        "start" | "async" => start(sh, lua, op, key, value),
        "spawn" => {
            let argv = strings(lua, key)?;
            lua.create_userdata(helper::start(sh, &argv)?)?.into_lua_multi(lua)
        }
        "theme" => set_theme(sh, &Table::from_lua(key, lua)?),
        "run" => run_code(sh, lua, leave, key),
        "bind" => bind(lua, key, value),
        "editor" => set_editor(sh, lua, key),
        "history_search" => search_history(sh, lua, key, value),
        "history_add" => {
            // The line of the command that is read stays.
            let kept = std::mem::replace(
                &mut sh.history.pending,
                String::from_utf8_lossy(&text(lua, key)?).into_owned(),
            );
            sh.history.add(0, Duration::ZERO);
            sh.history.pending = kept;
            Ok(MultiValue::new())
        }
        "output" => {
            // The terminal is the editor's.
            let code = format!("exec </dev/null 2>/dev/null\n{}", code(lua, key)?);
            let out = subst::helper(sh, code);
            let out = out.map_err(|err| Error::runtime(sys::error_text(&err)))?;
            lua.create_string(out)?.into_lua_multi(lua)
        }
        "plugin" => {
            let (source, tag) = (String::from_lua(key, lua)?, value.to_string()?);
            let (dir, (name, lists)) = plugin::find(sh, &source, &tag).map_err(Error::runtime)?;
            let found = lua.create_table_from(lists)?;
            found.set("dir", lua.create_string(dir.as_os_str().as_bytes())?)?;
            found.set("name", name)?;
            found.into_lua_multi(lua)
        }
        "loader" => lua.load(LOADER).set_name("=psh.loader").into_function()?.into_lua_multi(lua),
        "integration" | "spec" | "columns" | "jobs" | "json" => info(sh, lua, op, key),
        "program" => {
            let found = search(sh, &text(lua, key)?).is_some_and(|path| sys::is_executable(&path));
            found.into_lua_multi(lua)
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
            let found = var.and_then(|var| var.value.as_ref()?.get(&Key::Index(0)));
            found.map(|bytes| lua.create_string(bytes)).transpose()?.into_lua_multi(lua)
        }
        "opt" => match text(lua, key)?.as_slice() {
            b"history_size" => history::size(sh).into_lua_multi(lua),
            b"ignore_dups" => (!sh.history.keep_dups).into_lua_multi(lua),
            b"ignore_space" => (!sh.history.keep_spaced).into_lua_multi(lua),
            b"ipc" => (!sh.ipc.off).into_lua_multi(lua),
            b"timings_warn" => (!sh.timings_quiet).into_lua_multi(lua),
            name => Err(no_option(name)),
        },
        "set opt" => set_option(sh, lua, &text(lua, key)?, value),
        _ => {
            sh.prompt.changed = true;
            set_variable(sh, lua, &text(lua, key)?, value, op == "set env")
        }
    }
}

/// Starts the command of an async segment (`start`), whose number is `key`, or of `psh.async`
/// (`async`), whose place is `key`.
fn start(sh: &mut Shell, lua: &Lua, op: &str, key: Value, argv: Value) -> Result<MultiValue> {
    if op == "async" && !sh.options.interactive {
        return Err(Error::runtime("psh.async: only in an interactive shell"));
    }
    let argv = strings(lua, argv)?;
    if op == "async" && argv.is_empty() {
        return Err(Error::runtime("psh.async: a list of strings expected"));
    }
    let place;
    let to = if op == "start" {
        Ok(usize::from_lua(key, lua)?)
    } else {
        place = String::from_utf8_lossy(&text(lua, key)?).into_owned();
        Err(place.as_str())
    };
    prompt::start(sh, to, &argv).map_err(|err| Error::runtime(sys::error_text(&err)))?;
    Ok(MultiValue::new())
}

/// A list of strings, none with a NUL.
fn strings(lua: &Lua, value: Value) -> Result<Vec<Vec<u8>>> {
    Vec::<Value>::from_lua(value, lua)?.into_iter().map(|one| text(lua, one)).collect()
}

/// The reads of `psh.use`, `psh.json`, a completion and the prompt of an integration: the code of an
/// integration or of a spec, the columns of the terminal, the number of jobs, and a JSON text as a table and the names of its nulls.
fn info(sh: &Shell, lua: &Lua, op: &str, key: Value) -> Result<MultiValue> {
    match op {
        "integration" => {
            let name = text(lua, key)?;
            let found = INTEGRATIONS.iter().find(|one| one.0.as_bytes() == name);
            found.map(|one| one.1).into_lua_multi(lua)
        }
        "spec" => {
            let name = text(lua, key)?;
            SPECS.iter().find(|spec| spec.0 == name).map(|spec| spec.1).into_lua_multi(lua)
        }
        "columns" => psh_editor::size().0.into_lua_multi(lua),
        "jobs" => sh.jobs.len().into_lua_multi(lua),
        _ => {
            let json: serde_json::Value =
                serde_json::from_slice(&text(lua, key)?).map_err(Error::external)?;
            // A null is no key of the table, so the names of the null ones come after it.
            let nulls = json.as_object().into_iter().flatten().filter(|pair| pair.1.is_null());
            let nulls: Vec<_> = nulls.map(|pair| pair.0.as_str()).collect();
            (helper::from_json(lua, &json).map_err(Error::runtime)?, nulls).into_lua_multi(lua)
        }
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
    let (result, [out, err]) = capture(sh, None, |sh| {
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
        Err(Flow::Discard) => 1,
        Err(flow @ (Flow::Exit(_) | Flow::Break(_) | Flow::Continue(_))) => {
            leave.set(Some(flow));
            return Err(Error::runtime("exit"));
        }
    };
    (status, lua.create_string(out)?, lua.create_string(err)?).into_lua_multi(lua)
}

/// `psh.bind(key, action)`: puts the bytes of `key` in `binds`, with an action name or a function.
fn bind(lua: &Lua, key: Value, action: Value) -> Result<MultiValue> {
    let name = String::from_utf8_lossy(&text(lua, key)?).into_owned();
    let bytes =
        key_bytes(&name).ok_or_else(|| Error::runtime(format_args!("{name}: no such key")))?;
    let given =
        if let Value::String(given) = &action { Some(given.to_string_lossy()) } else { None };
    let known = matches!(action, Value::Function(_))
        || given.as_deref().is_some_and(|given| Action::named(given).is_some());
    if !known {
        let shown = given.as_deref().unwrap_or("a value");
        return Err(Error::runtime(format_args!("{shown}: no such action")));
    }
    let host: Table = lua.named_registry_value(HOST)?;
    host.get::<Table>("binds")?.raw_set(lua.create_string(bytes)?, action)?;
    Ok(MultiValue::new())
}

/// The bytes that a terminal sends for a key as `psh.bind` names it: `ctrl-g`, `alt-x`, `f5`, an
/// arrow, `home`, `end` or `delete`, the arrows also with `ctrl-`. `None` for any other name.
fn key_bytes(name: &str) -> Option<Vec<u8>> {
    let letter = |rest: &str| rest.chars().next().filter(|_| rest.chars().count() == 1);
    if let Some(rest) = name.strip_prefix("alt-").and_then(letter).filter(char::is_ascii_graphic) {
        return Some(format!("\x1b{rest}").into_bytes());
    }
    if let Some(rest) =
        name.strip_prefix("ctrl-").and_then(letter).filter(char::is_ascii_alphabetic)
    {
        return Some(vec![u8::try_from(rest.to_ascii_lowercase()).ok()? & 0x1f]);
    }
    let (ctrl, key) = name.strip_prefix("ctrl-").map_or((false, name), |key| (true, key));
    let code = match key {
        "up" => 'A',
        "down" => 'B',
        "right" => 'C',
        "left" => 'D',
        "home" if !ctrl => 'H',
        "end" if !ctrl => 'F',
        "f1" if !ctrl => 'P',
        "f2" if !ctrl => 'Q',
        "f3" if !ctrl => 'R',
        "f4" if !ctrl => 'S',
        "delete" if !ctrl => return Some(b"\x1b[3~".to_vec()),
        _ => {
            let n: usize = key.strip_prefix('f')?.parse().ok().filter(|_| !ctrl)?;
            let tilde = *[15, 17, 18, 19, 20, 21, 23, 24].get(n.checked_sub(5)?)?;
            return Some(format!("\x1b[{tilde}~").into_bytes());
        }
    };
    Some(if ctrl { format!("\x1b[1;5{code}") } else { format!("\x1b[{code}") }.into_bytes())
}

/// `psh.editor { mode = "vi" }`: the same as `set -o vi` or `set -o emacs`.
fn set_editor(sh: &mut Shell, lua: &Lua, options: Value) -> Result<MultiValue> {
    for pair in Table::from_lua(options, lua)?.pairs::<String, String>() {
        let (name, mode) = pair?;
        if name != "mode" {
            return Err(no_option(name.as_bytes()));
        }
        match mode.as_str() {
            "vi" | "emacs" => sh.options.vi = mode == "vi",
            _ => return Err(Error::runtime("mode: vi or emacs expected")),
        }
    }
    Ok(MultiValue::new())
}

/// `psh.history.search(text, limit)`: the newest commands that contain `text`, newest first.
fn search_history(sh: &Shell, lua: &Lua, needle: Value, limit: Value) -> Result<MultiValue> {
    let needle = String::from_utf8_lossy(&text(lua, needle)?).into_owned();
    let limit = Option::<usize>::from_lua(limit, lua)?.unwrap_or(usize::MAX);
    let found = sh.history.cmds.iter().rev().filter(|cmd| cmd.contains(&needle)).take(limit);
    lua.create_sequence_from(found.map(String::as_str))?.into_lua_multi(lua)
}

fn set_variable(
    sh: &mut Shell,
    lua: &Lua,
    name: &[u8],
    value: Value,
    export: bool,
) -> Result<MultiValue> {
    let value = if value.is_nil() { None } else { Some(text(lua, value)?) };
    sh.assign(name, value, export).map_err(Error::runtime)?;
    Ok(MultiValue::new())
}

/// `psh.opt` (0011). The size is `HISTSIZE`, so that a shell startup file can override it.
fn set_option(sh: &mut Shell, lua: &Lua, name: &[u8], value: Value) -> Result<MultiValue> {
    if name == b"history_size" {
        let size = usize::from_lua(value, lua)?.into_lua(lua)?;
        return set_variable(sh, lua, b"HISTSIZE", size, false);
    }
    // Each field holds the opposite of its option.
    let field = match name {
        b"ignore_dups" => &mut sh.history.keep_dups,
        b"ignore_space" => &mut sh.history.keep_spaced,
        b"ipc" => &mut sh.ipc.off,
        b"timings_warn" => &mut sh.timings_quiet,
        _ => return Err(no_option(name)),
    };
    let Value::Boolean(on) = value else {
        let name = String::from_utf8_lossy(name);
        return Err(Error::runtime(format_args!("{name}: true or false expected")));
    };
    *field = !on;
    if sh.ipc.off {
        ipc::close(sh);
    }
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
