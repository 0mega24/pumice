# Write a plugin

A plugin is a folder: a manifest, Lua code, and if you like completion specs. This guide builds `todo`, a to-do
list with a command, a completion whose values come from the list, and a second Lua module. Then it adds a plugin
that brings a `|>` command, a table theme and a hook. At the end you publish it in git and install it on another
machine.

![The files of a todo plugin, then todo add, todo, Tab on todo and plugin list](../demo/features/plugin-local.gif)

## The folder

```text
~/src/todo/
├── plugin.lua               the manifest
├── lua/todo/init.lua        the code that runs when the plugin loads
├── lua/todo/store.lua       a module that init.lua requires
└── completions/todo.lua     the completion spec of the todo command
```

The folder under `lua/` has the name of the plugin. `require("todo.store")` finds `lua/todo/store.lua`.

## 1. The manifest

`plugin.lua` gives back a table. It runs in an empty Lua state, with no `psh` and no standard library, so it can
only describe the plugin:

```lua
return {
    name = "todo",
    lazy = { commands = { "todo" }, completions = { "todo" } },
}
```

`lazy` makes `todo` a stub: the code loads the first time you run `todo` or press Tab after it, so the plugin costs
nothing when the shell starts. The other keys are `psh` (the least version of psh), `requires` (programs that must
be on `PATH`) and `lazy.events` (load at the first hook event of that name). See
[the manifest](../config/plugins.md#the-manifest).

![25 lazy plugins: timings shows no plugin at start; p7 loads at its first run in under a millisecond](../demo/features/plugin-lazy.gif)

## 2. A module

`lua/todo/store.lua` reads and writes the list. It is plain Lua with `io`:

```lua
local M = {}
M.file = (psh.env.XDG_DATA_HOME or psh.env.HOME .. "/.local/share") .. "/todo.txt"

function M.load()
    local items = {}
    local f = io.open(M.file)
    if f then
        for line in f:lines() do items[#items + 1] = line end
        f:close()
    end
    return items
end

function M.save(items)
    local f = assert(io.open(M.file, "w"))
    for _, line in ipairs(items) do f:write(line, "\n") end
    f:close()
end

return M
```

## 3. The command

`lua/todo/init.lua` runs when the plugin loads. `psh.command` adds a shell command written in Lua. It reads its
arguments, prints with `print`, and its return value is the exit status:

```lua
local store = require("todo.store")

psh.command("todo", function(args)
    local verb = table.remove(args, 1) or "list"
    local items = store.load()
    if verb == "add" then
        items[#items + 1] = table.concat(args, " ")
        store.save(items)
    elseif verb == "done" then
        table.remove(items, tonumber(args[1]))
        store.save(items)
    elseif verb == "list" then
        for n, line in ipairs(items) do print(n .. ". " .. line) end
    else
        io.stderr:write("todo: add TEXT..., done N or list\n")
        return 2
    end
end, { desc = "a tiny to-do list" })
```

The command works in pipelines and with redirections (`todo | wc -l`), and `doc todo` shows its `desc`.

## 4. The completion

`completions/todo.lua` gives back a spec. Its values can come from the plugin's own modules, so `todo done <Tab>`
offers the numbers of the items, with the text of each:

```lua
local command = ...
return {
    desc = "the to-do list of " .. command,
    files = false,
    subcommands = {
        add = { desc = "add an item", files = false },
        done = {
            desc = "check an item off",
            files = false,
            args = function()
                local items = {}
                for n, line in ipairs(require("todo.store").load()) do
                    items[#items + 1] = { tostring(n), line }
                end
                return items, false
            end,
        },
        list = { desc = "show the items" },
    },
}
```

[Write a completion](completions.md) explains each key.

## 5. Load it

Add the folder to `config.lua` and open a new shell:

```lua
psh.plugin("~/src/todo")
```

```text
psh> todo <Tab>
add   (add an item)        done  (check an item off)  list  (show the items)
psh> todo add buy coffee
psh> todo add water the plants
psh> todo done <Tab>
1  (buy coffee)        2  (water the plants)
psh> todo done 1
psh> todo
1. water the plants
psh> plugin list
todo local ~/src/todo
```

When you change the code, start a new shell (`exec psh`), or reload the Lua of every open shell with
`psh --ctl --all reload lua` from another terminal.

## 6. Data commands, themes and hooks

A plugin can do anything that `config.lua` can. This one, `money`, has no `lazy` list, so it loads when the shell
starts. It adds a `|>` command and a table theme, and says hello from a `startup` hook:

```lua
-- ~/src/money/plugin.lua
return { name = "money", psh = "0.1.0" }
```

```lua
-- ~/src/money/lua/money/init.lua
if not psh.data then return end -- the minimal build has no |>

psh.data.command("cents", function(rows, args)
    local column = args[1] or "total"
    for _, row in ipairs(rows) do
        if type(row[column]) == "number" then row[column] = math.floor(row[column] * 100 + 0.5) end
    end
    return rows
end)

psh.table.theme("ledger", { border = "ascii", styles = { table_number = "\27[32m" } })

psh.hook("startup", function()
    io.stderr:write("money: |> cents and the ledger theme are ready\n")
end)
```

```text
money: |> cents and the ledger theme are ready
psh> open sales.csv |> cents total |> table -b ascii
+---+--------+-------+
| # | region | total |
+---+--------+-------+
| 0 | north  | 12050 |
| 1 | south  |  7500 |
+---+--------+-------+
```

`timings` shows what each plugin and each of its hooks cost at start:

```text
plugins
        ms     at_ms  plugin        trigger
      0.92      8.89  money         start
hooks
        ms  total_ms     count  event         from
      0.11      0.11         1  startup       plugin money:13
```

## 7. Publish and install

A plugin is a git repository with the folder at its root. Commit it, tag a version and push it:

```sh
cd ~/src/todo
git init -b main && git add . && git commit -m "todo 1.0"
git tag v1.0
git remote add origin git@github.com:you/todo.git && git push origin main v1.0
```

On another machine, name it in `config.lua` and install it once:

```lua
psh.plugin("github.com/you/todo", { tag = "v1.0" })
```

```sh
plugin add github.com/you/todo v1.0
```

`plugin add` clones it and writes the commit to `~/.config/pumice/plugins.lock`. Keep that file with your dotfiles:
every machine gets the same commit, and the home-manager module fetches it with no network at shell start.
`plugin update todo` moves to a newer commit, only when you ask. The shell never downloads by itself.

![A missing plugin is named at start; plugin add, plugin list, the lock file, and the plugin at work](../demo/features/plugin-git.gif)

## When something goes wrong

- A bad manifest stops only that plugin, with a line that names the file and the key.
- A plugin whose code fails gets none of its commands, so a half-loaded plugin does not stay.
- A hook that fails three times in a row is turned off, and one that runs over a second is stopped.
- `plugin list` shows what is installed, and `timings` what each plugin cost.

More: [Plugins](../config/plugins.md) and [the Lua API](../config/lua.md).
