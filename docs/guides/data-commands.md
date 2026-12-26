# Write a data command

The commands after `|>` (`where`, `sort-by`, `sql` and the rest) are built in, but you can add your own in Lua. A
data command gets the rows and its arguments, and gives rows back. It then works like any other: in a pipeline, as a
table on a terminal, and as JSON lines in a pipe.

This guide adds two commands and a table look to `config.lua`. All of it needs the build with data commands (`-full`),
so it sits inside `if psh.data then`.

![A data command written in Lua, in a pipeline](../demo/features/data-lua.gif)

## 1. The rows with the biggest values

`psh.data.command(name, fn)` adds a command. `fn(rows, args)` gets the rows as a list of Lua tables, one per row,
and the words after the name as a list of strings:

```lua
if psh.data then
    -- top N COLUMN: the N rows with the biggest COLUMN.
    psh.data.command("top", function(rows, args)
        local n, column = tonumber(args[1]) or 3, args[2] or "size"
        table.sort(rows, function(a, b) return (a[column] or 0) > (b[column] or 0) end)
        return { table.unpack(rows, 1, n) }
    end)
end
```

## 2. Change the values

A command can change the rows it gets. This one writes byte counts as KiB, MiB and GiB:

```lua
    -- human: sizes in KiB, MiB and GiB.
    psh.data.command("human", function(rows, args)
        local column = args[1] or "size"
        for _, row in ipairs(rows) do
            local v, unit = row[column], "B"
            for _, u in ipairs({ "KiB", "MiB", "GiB" }) do
                if type(v) ~= "number" or v < 1024 then break end
                v, unit = v / 1024, u
            end
            if type(v) == "number" then row[column] = string.format("%.1f %s", v, unit) end
        end
        return rows
    end)
```

## 3. Use them

With a `files.jsonl` of three rows:

```console
$ open files.jsonl |> top 2 size |> human
╭───┬───────┬─────────╮
│ # │ name  │ size    │
├───┼───────┼─────────┤
│ 0 │ b.iso │ 2.9 MiB │
│ 1 │ a.log │ 4.9 KiB │
╰───┴───────┴─────────╯
$ open files.jsonl |> top 2 size |> human | cat
{"name":"b.iso","size":"2.9 MiB"}
{"name":"a.log","size":"4.9 KiB"}
```

They mix with the built-in commands, `sql` included: `ls |> top 5 size |> human |> select name size`.

## 4. Show a column your way

`human` changes the data. To change only how a column looks on a terminal, and keep the number for the next command,
use `psh.table.format`:

```lua
    psh.table.format("total", function(v) return string.format("$%.2f", v) end)
```

```console
$ open bill.csv |> table
╭───┬───────┬───────╮
│ # │ item  │ total │
├───┼───────┼───────┤
│ 0 │ tea   │ $4.50 │
│ 1 │ bread │ $3.00 │
╰───┴───────┴───────╯
$ open bill.csv |> to csv
item,total
tea,4.5
bread,3
```

## 5. A table theme

`psh.table.theme` saves a look under a name, and `psh.table { theme = ... }` uses it:

```lua
    psh.table.theme("paper", { border = "light", index = false,
        styles = { table_header = "\27[1m", table_number = "\27[36m" } })
    psh.table { theme = "paper" }
```

```console
$ open bill.csv |> table
┌───────┬───────┐
│ item  │ total │
├───────┼───────┤
│ tea   │ $4.50 │
│ bread │ $3.00 │
└───────┴───────┘
```

`ls |> table --themes` lists the theme names.

## 6. Share them

Put the same code in a plugin's `init.lua`, and every shell that loads the plugin gets the commands. The `money`
plugin in [Write a plugin](plugins.md#6-data-commands-themes-and-hooks) does this.

More: [Data commands](../data.md) and [Tables](../config/lua.md#tables).
