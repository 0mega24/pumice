# Plugins

A plugin is a folder of Lua files, usually a git repository. It adds commands, completions or hooks to your shell.
Because it is only Lua, it has no ABI to break and it works the same in the static binaries.
To write one step by step, see [Write a plugin](../guides/plugins.md).

Three rules hold for every plugin:

- Plugins load **only in an interactive shell**. A script, `psh -c`, `--agent` and a restricted profile never load one.
- A plugin is trusted like your own `config.lua`: its Lua can run programs. Read what you install.
- pumice never runs a binary that came with a plugin download. A plugin that needs a helper program names it in
  `requires`, and the helper must already be on your `PATH`.

## Built-in integrations: `psh.use`

The integrations come inside the binary and use the same format as a plugin. `psh.use("zoxide")` turns one on when
its program is on `PATH`, and does nothing when it is not:

```lua
psh.use("starship")
psh.use("zoxide")
```

[`psh.use`](lua.md#integrations-and-plugins) lists the names.

## Your own plugin

![The files of a todo plugin, then todo add, todo, Tab on todo and plugin list](../demo/features/plugin-local.gif)

`share/pumice/examples/plugin/` of the package is the smallest useful plugin. It has two files:

```text
plugin.lua            the manifest
lua/hello/init.lua    the code; the folder has the name of the plugin
```

The manifest is a Lua file that returns a table:

```lua
return { name = "hello", lazy = { commands = { "hello" } } }
```

The code defines one command:

```lua
psh.command("hello", function(args)
    print("hello, " .. (args[1] or "world"))
end, { desc = "say hello" })
```

Point `config.lua` at the folder:

```lua
psh.plugin("/home/you/src/hello")
```

Start a new shell and use it:

```console
$ hello pumice
hello, pumice
$ plugin list
hello local /home/you/src/hello
```

The code did not run when the shell started. `hello` is a stub until the first time you run it, and then the plugin
loads. That is the `lazy` key at work.

## The manifest

`plugin.lua` runs in an empty Lua state, with no standard library and no `psh`. It must give back a table with these
keys. A key that is not here is ignored.

| Key | Meaning |
|---|---|
| `name` | Required. Lower-case letters, digits, `_` and `-`. It is also the folder under `lua/`. |
| `psh` | The least psh version that the plugin needs, such as `"0.3.0"`. An older shell refuses to load it. |
| `requires` | A list of programs that must be on `PATH`. A missing one gives a warning when the plugin loads. |
| `lazy.commands` | Load at the first run of one of these commands. |
| `lazy.completions` | Load at the first completion of one of these commands. |
| `lazy.events` | Load at the first time one of these [hook events](lua.md#hooks-and-async) fires. |

With no `lazy` list the plugin loads at once, after your startup files. A command name that psh already has as a
built-in is an error.

A plugin may also bring `completions/<command>.lua`, a completion spec that loads when you complete that command, and
it may `require` its other files under `lua/`.

## Plugins from git

![A missing plugin is named at start; plugin add, plugin list, the lock file, and the plugin at work](../demo/features/plugin-git.gif)

`psh.plugin` takes a git address as well. `options.tag` pins a tag:

```lua
psh.plugin("github.com/owner/repo", { tag = "v1.2" })
```

The `plugin` command manages the downloads. It uses the `git` program:

| Command | What it does |
|---|---|
| `plugin add SOURCE [TAG]` | Clone the repository and write it to the lock file. |
| `plugin update [NAME...]` | Move the plugins to the newest commit (or the pinned tag). Always explicit. |
| `plugin remove NAME...` | Delete the clone and its lock entry. |
| `plugin list` | Show the name, the short commit and the source of each plugin. |

A shell never downloads by itself. A plugin that is in `config.lua` but not installed gives one line that names the
fix, and the shell starts anyway:

```console
psh: plugin repo is not installed: plugin add github.com/owner/repo v1.2
```

A clone that is at another commit than its lock entry does not load either, and the line names the fix:

```console
psh: plugin repo is at 1a2b3c4, the lock says 5d6e7f8: plugin update repo, or git -C DIR checkout 5d6e7f8
```

The check reads only the commit, so a changed file in the clone is not found: the pin gives a repeatable setup, not
a security wall, because whoever can write the clone can also write `config.lua`.

This run used a local repository, so it needs no network:

```console
$ plugin add file:///home/you/src/hello
hello 1a9be53 file:///home/you/src/hello
```

Files go to these places:

| File | Content |
|---|---|
| `$XDG_DATA_HOME/pumice/plugins/NAME/` | The clone (default `~/.local/share/pumice/plugins`). |
| `$XDG_CONFIG_HOME/pumice/plugins.lock` | The lock file: JSON with the URL, the commit and the tag of each plugin. |

Keep `plugins.lock` in your dotfiles. The keys are sorted, so a change is a small diff, and the home-manager module
reads it to fetch the same commits with no network at shell start:

```json
{
  "plugins": {
    "hello": {
      "commit": "1a9be5320c39881fcb7c1292c5474491906060b0",
      "url": "file:///home/you/src/hello"
    }
  },
  "version": 1
}
```

## When a plugin is wrong

A manifest with a bad name stops that plugin and nothing else:

```console
psh: plugin /home/you/src/hello: plugin.lua: name: a-z, 0-9, _ and - expected
```

A plugin whose code fails has none of its commands, so a half-loaded plugin does not stay. `timings` shows how long each
plugin took to load.
