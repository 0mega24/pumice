# 0010: Lua API and completion specs

Status: accepted, 2026-11-15

## Context

`config.lua` must control everything a shell user configures. Completions use our own Lua format, with the
features of fish's `complete`.

## Decision

One global table `psh`, with a version `psh.api` (semver). A breaking change needs a new decision record.

| Area | API |
|---|---|
| Prompt and theme | `psh.prompt { left, right, transient }`, segments (sync or async), `psh.theme { ... }` |
| Editor | `psh.bind(key, action or function)`, `psh.editor { mode = "vi" or "emacs", ... }` |
| Hooks | `psh.hook(event, fn)`. Events: `startup`, `prompt`, `pre_exec`, `post_exec`, `cd`, `history_add`, `exit`, plus IPC events (0014). |
| Commands | `psh.command(name, fn, opts)`: a builtin written in Lua, with argv, stdin, stdout and an exit status. |
| Aliases and abbreviations | `psh.alias(name, text)`, `psh.abbr(name, text, opts)` (expands in place at Space or Enter). |
| Options | `psh.opt.<name>` for shell options (`auto_pushd`, `auto_cd`, history options). |
| Variables | `psh.var`, `psh.env`. |
| Running code | `psh.run(code)` returns status, stdout and stderr. `psh.spawn(argv, opts)` starts a helper with a JSON-lines channel (0015). |
| History | `psh.history.search`, `psh.history.add`, history options (0011). |
| Completions | `psh.complete(command, spec)` |
| Plugins | `psh.plugin(source, opts)`, `psh.use(integration)` (0015, 0016). |
| Data | `psh.data` (feature `data`, 0004). |

Completion spec, with the features of fish's `complete`:

```lua
psh.complete("git", {
  flags = { { short = "v", long = "verbose", desc = "Be verbose" } },
  subcommands = {
    checkout = { desc = "Switch branches", args = psh.args.from("git branch --format=%(refname:short)") },
  },
})
```

- Short, long and old-style (`-name`) flags; flags with a required argument; argument lists (static, a command,
  or a Lua function); conditions; descriptions; "no file completion"; `wraps` (use the spec of another
  command).
- With no spec, completion offers files.

Errors:

- An error in `config.lua` or in a hook shows a message with the file and line. The shell continues with
  defaults. A hook that fails 3 times in a row is turned off for the session.
- `os.exit` is replaced: it ends the shell through the normal exit path.

## Consequences

- The Lua API is only available in interactive mode (0003).
- Completion specs for common commands ship in the binary as Lua files.
