# Write a completion

This guide builds a completion for a made-up `deploy` tool, one step at a time: flags, subcommands, fixed values,
values from a command, and values that depend on what you typed. At the end it moves into a file that a plugin can
ship.

![psh.complete with subcommands, flags and values, shown in the Tab menu](../demo/features/completion-specs.gif)

Put each step in `~/.config/pumice/config.lua` and open a new shell to try it, or run
`psh --ctl --all reload lua` from another terminal to reload the shells that are open.

## 1. Flags

A spec is a Lua table. `flags` lists the flags, each with a short form, a long form or both, and a description for
the menu:

```lua
psh.complete("deploy", {
    flags = {
        { short = "n", long = "dry-run", desc = "show what would happen" },
        { short = "v", long = "verbose", desc = "say more" },
    },
})
```

```text
psh> deploy -<Tab>
-n  --dry-run  (show what would happen)
-v  --verbose  (say more)
```

## 2. Subcommands

`subcommands` maps a name to a spec of the same shape, so each subcommand can have its own flags and values.
`files = false` stops the file names that Tab offers by default:

```lua
psh.complete("deploy", {
    files = false,
    flags = {
        { short = "n", long = "dry-run", desc = "show what would happen" },
    },
    subcommands = {
        up = { desc = "start the service" },
        down = { desc = "stop the service" },
        logs = { desc = "show the logs" },
    },
})
```

```text
psh> deploy <Tab>
down  (stop the service)   logs  (show the logs)      up    (start the service)
```

## 3. Fixed values

A flag that takes a value lists the values in `arg`. An item is a word, or a word and its description. Give the flag
`files = false` too, or file names show up next to the values:

```lua
psh.complete("deploy", {
    files = false,
    flags = {
        { long = "env", desc = "where to deploy", files = false,
          arg = { { "staging", "the test servers" }, { "production", "the real ones" } } },
    },
    subcommands = {
        logs = { desc = "show the logs", files = false, args = { "web", "db" } },
    },
})
```

`args` does the same for the words after a command or a subcommand.

## 4. Values from a command

`psh.args.from(code)` runs shell code at each Tab and offers each line of its output. A tab in a line splits the
word from its description:

```lua
psh.complete("deploy", {
    flags = {
        { short = "C", long = "dir", desc = "the project folder", arg = psh.args.from("ls -d */") },
    },
    subcommands = {
        logs = { desc = "show the logs", files = false,
                 args = psh.args.from("ls logs | sed 's/\\.log$//'") },
    },
})
```

The command runs when you press Tab, so a new log file is in the menu at once.

## 5. Values that depend on the line

`args` can be a function. It gets the words typed so far and the word under the cursor, and gives back a list. A
second result of `false` stops file names. `psh.args.flag` reads the value of a flag from the words, so this spec
lists the logs of the folder that `-C` names:

```lua
psh.complete("deploy", {
    files = false,
    flags = {
        { short = "C", long = "dir", desc = "the project folder", arg = psh.args.from("ls -d */") },
    },
    subcommands = {
        logs = {
            desc = "show the logs",
            files = false,
            args = function(words, current)
                local dir = psh.args.flag(words, "C", "dir") or "."
                local list = {}
                for name in io.popen("ls " .. psh.quote(dir) .. "/logs"):lines() do
                    list[#list + 1] = { (name:gsub("%.log$", "")), "a log file" }
                end
                return list, false
            end,
        },
    },
})
```

```text
psh> deploy logs <Tab>
db   (a log file)  web  (a log file)
psh> deploy -C api logs <Tab>
psh> deploy -C api logs worker
```

`psh.quote` keeps a folder name with spaces or quotes in one word. One item completes at once, with no menu.

## 6. More keys

| Key | Use it for |
|---|---|
| `wraps = "git"` | A command that takes the arguments of another one, such as an alias of `git`. |
| `condition = function(words) ... end` | A part of the spec that applies only when the function says so. |
| `old = "verbose"` in a flag | A flag with one dash and a long name, as `find -name`. |
| `psh.complete("*", fn)` | A spec for every command that has none: `fn(words, current)` gives a spec or `nil`. |

The [Lua API](../config/lua.md#completions) lists every key.

## 7. Ship it in a plugin

A plugin keeps each spec in `completions/<command>.lua`, a file that gives back the spec. It loads at the first Tab
on that command, so a big spec costs nothing at start. The file gets the command name as `...`, so one file can
serve several names:

```lua
-- completions/deploy.lua
local command = ...
return {
    desc = "the deploy tool, as " .. command,
    files = false,
    subcommands = {
        up = { desc = "start the service" },
        down = { desc = "stop the service" },
    },
}
```

[Write a plugin](plugins.md) shows the whole folder.

## No time to write one?

For a tool with a good `--help` text, `complete --from-help deploy` writes a flags-only spec from it, and
`psh --update-completions` does the same from the man pages of every program on `PATH`. A spec that you write wins
over both. See [Completions](../batteries/completions.md#other-sources).

![complete --from-help makes a spec from the help text of a program](../demo/features/complete-from-help.gif)
