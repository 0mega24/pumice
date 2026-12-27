//! The Lua state of an interactive shell: `config.lua`, the `lua` built-in and the table `psh`.

use std::cell::{Cell, RefCell};
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::time::{Duration, Instant};

use mlua::chunk::ChunkMode;
use mlua::{
    Error, FromLua, Function, HookTriggers, IntoLua, IntoLuaMulti, Lua, LuaString, MultiValue,
    Result, Table, Value, VmState,
};
use psh_editor::{Action, Bound, Prompt, Style, Theme, is_sgr};

use crate::builtin::{compgen, plugin, timings};
use crate::bytes::{lines_for, shown};
use crate::exec::search;
use crate::helper;
use crate::history;
use crate::ipc;
use crate::prompt;
use crate::redir::capture;
use crate::script::run_text;
use crate::shell::{Exec, Flow, Key, Shell, json_line};
use crate::subst;
use crate::sys;

#[cfg(test)]
mod tests;

/// The name in the Lua registry of the table that holds the function `call` of the current entry.
const HOST: &str = "psh";

/// The bytes of a chunk that `build.rs` compiled.
macro_rules! compiled {
    ($name:literal) => {
        include_bytes!(concat!(env!("OUT_DIR"), "/", $name, ".luac"))
    };
}

/// Makes the table `psh`.
const PRELUDE: &[u8] = compiled!("prelude");

/// Makes the function that completes with the specs, at the first use.
const COMPLETE: &str = include_str!("complete.lua");

/// The parser of the flags of man pages and `--help` texts, and the writer of their spec files.
pub(crate) const MANPAGE: &str = include_str!("manpage.lua");

/// `psh.plugin` and `psh.use`.
const PLUGIN: &[u8] = compiled!("plugin");

/// Loads the plugins and integrations, loaded at the first one.
const LOADER: &[u8] = compiled!("loader");

/// The integrations of `psh.use`: the name, which is also the program (not for `command-not-found`,
/// `ghostty` and `television`, whose program is `tv`), and the code.
const INTEGRATIONS: [(&str, &[u8]); 16] = [
    ("atuin", compiled!("atuin")),
    ("broot", compiled!("broot")),
    ("carapace", compiled!("carapace")),
    ("command-not-found", compiled!("command-not-found")),
    ("direnv", compiled!("direnv")),
    ("fnm", compiled!("fnm")),
    ("fzf", compiled!("fzf")),
    ("ghostty", compiled!("ghostty")),
    ("mcfly", compiled!("mcfly")),
    ("mise", compiled!("mise")),
    ("navi", compiled!("navi")),
    ("oh-my-posh", compiled!("oh-my-posh")),
    ("starship", compiled!("starship")),
    ("television", compiled!("television")),
    ("yazi", compiled!("yazi")),
    ("zoxide", compiled!("zoxide")),
];

/// The specs of `psh.complete` that ship in psh, by command.
const SPECS: [(&[u8], &str); 27] = [
    (b"apt", include_str!("../completions/apt.lua")),
    (b"bluetoothctl", include_str!("../completions/bluetoothctl.lua")),
    (b"bun", include_str!("../completions/node.lua")),
    (b"cargo", include_str!("../completions/cargo.lua")),
    (b"docker", include_str!("../completions/cobra.lua")),
    (b"flatpak", include_str!("../completions/flatpak.lua")),
    (b"gh", include_str!("../completions/cobra.lua")),
    (b"git", include_str!("../completions/git.lua")),
    (b"go", include_str!("../completions/go.lua")),
    (b"helm", include_str!("../completions/cobra.lua")),
    (b"journalctl", include_str!("../completions/journalctl.lua")),
    (b"just", include_str!("../completions/just.lua")),
    (b"kubectl", include_str!("../completions/cobra.lua")),
    (b"make", include_str!("../completions/make.lua")),
    (b"nix", include_str!("../completions/nix.lua")),
    (b"nmcli", include_str!("../completions/nmcli.lua")),
    (b"npm", include_str!("../completions/node.lua")),
    (b"pacman", include_str!("../completions/pacman.lua")),
    (b"paru", include_str!("../completions/paru.lua")),
    (b"pnpm", include_str!("../completions/node.lua")),
    (b"podman", include_str!("../completions/cobra.lua")),
    (b"rustup", include_str!("../completions/rustup.lua")),
    (b"ssh", include_str!("../completions/ssh.lua")),
    (b"sv", include_str!("../completions/sv.lua")),
    (b"systemctl", include_str!("../completions/systemctl.lua")),
    (b"yarn", include_str!("../completions/node.lua")),
    (b"yay", include_str!("../completions/yay.lua")),
];

/// Whether psh ships a spec for the command `name`.
pub(crate) fn has_spec(name: &[u8]) -> bool {
    SPECS.iter().any(|spec| spec.0 == name)
}

/// The place of `config.lua`.
pub(crate) fn config_path(sh: &Shell) -> Option<std::path::PathBuf> {
    Some(sh.xdg_dir(b"XDG_CONFIG_HOME", ".config")?.join("pumice/config.lua"))
}

/// Runs `config.lua`, then loads the plugins of it. A file that can not be read is passed over, as the
/// other startup files. Gives the error of the file, which is shown too.
pub(crate) fn config(sh: &mut Shell) -> Outcome<()> {
    let Some(path) = config_path(sh) else {
        return Ok(Ok(()));
    };
    let Ok(text) = sys::read_file(&path) else {
        return Ok(Ok(()));
    };
    // It sets `psh.plugin`, and `host.load` that loads the plugins.
    finish(sh, "psh.plugin", |lua, host| lua.load(PLUGIN).call::<()>(host).map(|()| 0))?;
    let name = format!("@{}", path.display());
    let ran = attempt(sh, &name, |lua, _| {
        lua.load(&text).set_name(&name).set_mode(ChunkMode::Text).exec()
    })?;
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
    #[cfg(feature = "data")]
    sh.data_commands.clear();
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
    finish(sh, name, |lua, _| {
        lua.load(chunk).set_name(name).set_mode(ChunkMode::Text).exec().map(|()| 0)
    })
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

/// Runs the function of the data command `name` of `psh.data.command` on `rows` and the operands
/// `args`. Gives the rows it returns, or the message of its error.
#[cfg(feature = "data")]
pub(crate) fn data(
    sh: &mut Shell,
    name: &[u8],
    rows: &serde_json::Value,
    args: &[Vec<u8>],
) -> Outcome<serde_json::Value> {
    let leave = Cell::new(None);
    let result = enter(sh, &leave, |lua, host| {
        let invoke: Function = host.raw_get("invoke_data")?;
        let rows = helper::from_json(lua, rows).map_err(Error::runtime)?;
        let args = lua.create_sequence_from(
            args.iter().map(|arg| lua.create_string(arg)).collect::<Result<Vec<_>>>()?,
        )?;
        let out: Value = invoke.call((lua.create_string(name)?, rows, args))?;
        helper::to_json(&out, 0).map_err(Error::runtime)
    });
    match leave.take() {
        Some(flow) => Err(flow),
        None => Ok(result.map_err(|err| message(&err))),
    }
}

/// The cells that the formatters of `psh.table.format` give for the rows of `value`: a list of
/// `[row, column, text, style]` with the row from 1, and the first problem. Null when no formatter is set.
#[cfg(feature = "data")]
pub(crate) fn format_cells(
    sh: &mut Shell,
    value: &serde_json::Value,
    count: usize,
) -> std::result::Result<(serde_json::Value, Option<String>), String> {
    if sh.lua.is_none() {
        return Ok((serde_json::Value::Null, None));
    }
    let mut skip = 0;
    loop {
        let leave = Cell::new(None);
        let result = enter(sh, &leave, |lua, host| {
            let formatters: Table = host.raw_get("formatters")?;
            if formatters.is_empty() {
                return Ok((serde_json::Value::Null, None));
            }
            let invoke: Function = host.raw_get("format_cells")?;
            let rows = if value.is_array() {
                helper::from_json(lua, value)
            } else {
                helper::from_json(lua, &serde_json::Value::Array(vec![value.clone()]))
            };
            let (cells, problem): (Value, Option<String>) =
                invoke.call((rows.map_err(Error::runtime)?, count, skip))?;
            Ok((helper::to_json(&cells, 0).map_err(Error::runtime)?, problem))
        });
        if leave.take().is_none() {
            return result.map_err(|err| message(&err));
        }
        // `os.exit` in a formatter does not end the shell: its cell stays raw, the next ones go on.
        let host = state(sh).and_then(|lua| lua.named_registry_value::<Table>(HOST));
        let next = host.and_then(|host| {
            if host.raw_get::<Option<String>>("problem")?.is_none() {
                let column: String = host.raw_get("column")?;
                host.raw_set("problem", format!("{column}: the shell can not end here"))?;
            }
            host.raw_get::<usize>("tried")
        });
        skip = next.map_err(|err| message(&err))?;
    }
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

/// The text of the diagnostic `text` as the shell writes it: with `--json-errors` its JSON line,
/// which has no `psh: ` and no newline of its own in the message.
pub(crate) fn diagnostic(text: &str) -> String {
    let message = text.strip_prefix("psh: ").unwrap_or(text);
    json_line("exec", (0, 0), "", 0, message).unwrap_or_else(|| {
        String::from_utf8_lossy(&lines_for(2, text.as_bytes())).into_owned() + "\n"
    })
}

/// Writes the message of an error. It has nowhere else to go when it can not be written.
pub(crate) fn warn(text: &str) {
    drop(io::stderr().write_all(diagnostic(text).as_bytes()));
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

/// The source of the spec file for the flags in the `--help` text `help`, or none when it has no flag.
pub(crate) fn help_spec(sh: &mut Shell, help: &[u8]) -> Outcome<Option<Vec<u8>>> {
    attempt(sh, "psh.manpage", |lua, _| {
        let module: Table = lua.load(MANPAGE).set_name("=psh.manpage").call(())?;
        let spec: Option<Table> =
            module.get::<Function>("parse_help")?.call(lua.create_string(help)?)?;
        let source: Option<LuaString> =
            spec.map(|spec| module.get::<Function>("write")?.call(spec)).transpose()?;
        Ok(source.map(|source| source.as_bytes().to_vec()))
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
    for (table, name) in [("os", "execute"), ("io", "popen")] {
        let table: Table = lua.globals().get(table)?;
        let real: Function = table.get(name)?;
        let run = move |_: &Lua, all: MultiValue| sys::as_program(|| real.call::<MultiValue>(all));
        table.set(name, lua.create_function(run)?)?;
    }
    let host = lua.create_table()?;
    timings::install(&lua, &host, &sh.timings)?;
    limit(&lua, &host)?;
    host.set("has_data", cfg!(feature = "data"))?;
    lua.load(PRELUDE).call::<()>(&host)?;
    lua.set_named_registry_value(HOST, host)?;
    sh.lua = Some(lua.clone());
    sh.timings.borrow_mut().step("lua prelude", since);
    Ok(lua)
}

/// `host.limited(fn, ...)`: `pcall` with the time limit of a hook, or nil when the time was
/// over. No Lua code runs between the end of `fn` and the end of the limit: it would be stopped.
fn limit(lua: &Lua, host: &Table) -> Result<()> {
    let pcall: Function = lua.globals().get("pcall")?;
    let limited = lua.create_function(move |lua, args: MultiValue| {
        // The limit of a hook holds for the hooks that it fires.
        if sys::deadline().is_some() {
            return pcall.call::<MultiValue>(args);
        }
        sys::set_deadline(Some(Instant::now() + sys::hook_limit()));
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
    host.set("limited", limited)?;
    // The reports of Lua code of psh itself; the `io.stderr` of the user is the user's output. With
    // `held`, the text can go through a file to the terminal, so its controls are always visible.
    host.set(
        "warn",
        lua.create_function(|_, (text, held): (String, bool)| {
            let safe = if held { shown(text.as_bytes(), "\n\t") } else { text.into_bytes() };
            warn(&format!("psh: {}", String::from_utf8_lossy(&safe)));
            Ok(())
        })?,
    )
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
        // `PS1` is marked, so that setting it later takes the prompt back.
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
        "filter" => lua.create_string(prompt::filter(sh, text(lua, key)?))?.into_lua_multi(lua),
        "spawn" => {
            let argv = strings(lua, key)?;
            lua.create_userdata(helper::start(sh, &argv)?)?.into_lua_multi(lua)
        }
        "theme" => set_theme(sh, &Table::from_lua(key, lua)?),
        #[cfg(feature = "data")]
        "table" => set_table_op(sh, lua, key, value),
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
        "loader" => lua.load(LOADER).into_function()?.into_lua_multi(lua),
        "integration" | "spec" | "generated" | "columns" | "jobs" | "json" => {
            info(sh, lua, op, key)
        }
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
        #[cfg(feature = "data")]
        "data command" => data_command(sh, &text(lua, key)?, !value.is_nil()),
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
            name => {
                let (field, same) = option_field(sh, name)?;
                (*field == same).into_lua_multi(lua)
            }
        },
        "set opt" => set_option(sh, lua, &text(lua, key)?, value),
        _ => {
            sh.prompt.changed = true;
            set_variable(sh, lua, &text(lua, key)?, value, op == "set env")
        }
    }
}

/// Adds the data command `name`, unless psh has one of that name. With `only_check` it adds
/// nothing.
#[cfg(feature = "data")]
fn data_command(sh: &mut Shell, name: &[u8], only_check: bool) -> Result<MultiValue> {
    if crate::data::is_builtin(name) {
        let name = String::from_utf8_lossy(name);
        return Err(Error::runtime(format!("{name}: a built-in data command")));
    }
    if !only_check {
        sh.data_commands.insert(name.to_vec());
    }
    Ok(MultiValue::new())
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
            found.map(|one| lua.create_string(one.1)).transpose()?.into_lua_multi(lua)
        }
        "spec" => {
            let name = text(lua, key)?;
            SPECS.iter().find(|spec| spec.0 == name).map(|spec| spec.1).into_lua_multi(lua)
        }
        "generated" => {
            let found = crate::completions::source(sh, &text(lua, key)?).ok();
            found.map(|bytes| lua.create_string(bytes)).transpose()?.into_lua_multi(lua)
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
        Err(Flow::Discard | Flow::TooDeep) => 1,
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

/// The field of a boolean `psh.opt` option, and whether it holds the option as it is. Each field
/// holds the opposite of its option, except `hist_reduce_blanks`.
fn option_field<'a>(sh: &'a mut Shell, name: &[u8]) -> Result<(&'a mut bool, bool)> {
    Ok(match name {
        b"ignore_dups" => (&mut sh.history.keep_dups, false),
        b"ignore_space" => (&mut sh.history.keep_spaced, false),
        b"hist_reduce_blanks" => (&mut sh.history.reduce_blanks, true),
        b"ipc" => (&mut sh.ipc.off, false),
        b"timings_warn" => (&mut sh.timings_quiet, false),
        _ => return Err(no_option(name)),
    })
}

/// `psh.opt`. The size is `HISTSIZE`, so that a shell startup file can override it.
fn set_option(sh: &mut Shell, lua: &Lua, name: &[u8], value: Value) -> Result<MultiValue> {
    if name == b"history_size" {
        let size = usize::from_lua(value, lua)?.into_lua(lua)?;
        return set_variable(sh, lua, b"HISTSIZE", size, false);
    }
    let (field, same) = option_field(sh, name)?;
    let Value::Boolean(on) = value else {
        let name = String::from_utf8_lossy(name);
        return Err(Error::runtime(format_args!("{name}: true or false expected")));
    };
    *field = on == same;
    if sh.ipc.off {
        ipc::close(sh);
    }
    Ok(MultiValue::new())
}

/// `psh.theme`: changes the colors that it names.
fn set_theme(sh: &mut Shell, theme: &Table) -> Result<MultiValue> {
    apply_styles(&mut sh.theme, theme)?;
    Ok(MultiValue::new())
}

fn apply_styles(colors: &mut Theme, theme: &Table) -> Result<()> {
    for pair in theme.pairs::<String, String>() {
        let (name, sgr) = pair?;
        let style = Style::named(&name)
            .ok_or_else(|| Error::runtime(format_args!("{name}: no such color")))?;
        if !is_sgr(&sgr) {
            return Err(Error::runtime(format_args!("{name}: not a color sequence")));
        }
        drop(colors.insert(style, sgr));
    }
    Ok(())
}

/// `psh.table`. With no `value` it sets the options in `key`. For `psh.table.theme`, `false` only checks
/// them, and a name keeps them as a theme.
#[cfg(feature = "data")]
fn set_table_op(sh: &mut Shell, lua: &Lua, key: Value, name: Value) -> Result<MultiValue> {
    let (table, theme) = (sh.table, sh.theme.clone());
    let done = set_table(sh, &Table::from_lua(key, lua)?);
    let theme_call = !name.is_nil();
    if done.is_ok() && name.is_string() {
        sh.table_themes.insert(String::from_lua(name, lua)?);
    }
    if done.is_err() || theme_call {
        (sh.table, sh.theme) = (table, theme);
    }
    done
}

/// The `styles` of a theme: only table styles.
#[cfg(feature = "data")]
fn table_styles(colors: &mut Theme, value: &Value) -> Result<()> {
    let styles = value.as_table().ok_or_else(|| Error::runtime("styles: a table expected"))?;
    for key in styles.pairs::<String, Value>() {
        let key = key?.0;
        if !key.starts_with("table_") {
            return Err(Error::runtime(format_args!("{key}: not a table style")));
        }
    }
    apply_styles(colors, styles)
}

/// `psh.table`: changes the options that it names, and `styles`, the table styles of a theme.
/// A wrong one changes none.
#[cfg(feature = "data")]
fn set_table(sh: &mut Shell, options: &Table) -> Result<MultiValue> {
    let mut table = sh.table;
    let mut colors = sh.theme.clone();
    for pair in options.pairs::<String, Value>() {
        let (name, value) = pair?;
        let flag = || {
            value
                .as_boolean()
                .ok_or_else(|| Error::runtime(format_args!("{name}: true or false expected")))
        };
        match name.as_str() {
            "border" => {
                let named = value.as_string().and_then(|s| s.to_str().ok());
                let named = named.and_then(|text| crate::data::Border::named(&text));
                table.border = named.ok_or_else(|| {
                    Error::runtime(
                        "border: no such border (rounded, light, heavy, ascii, markdown, none)",
                    )
                })?;
            }
            "index" => table.index = flag()?,
            "header_rule" => table.header_rule = flag()?,
            "padding" => {
                let padding = value.as_integer().filter(|n| (0..=4).contains(n));
                table.padding = padding
                    .and_then(|n| usize::try_from(n).ok())
                    .ok_or_else(|| Error::runtime("padding: 0 to 4 expected"))?;
            }
            "styles" => table_styles(&mut colors, &value)?,
            _ => return Err(Error::runtime(format_args!("{name}: no such option"))),
        }
    }
    (sh.table, sh.theme) = (table, colors);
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
