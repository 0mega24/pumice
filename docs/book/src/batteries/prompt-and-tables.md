# Prompt and tables

Two things on screen are yours to shape: the prompt, and the tables that `|>` prints. Both take a Lua call in
`config.lua`. Both have a default, so you can skip this page until you want a change.

## The prompt

`psh.prompt` takes three parts. `left` is the prompt before your line, `right` is on the right edge of the same
line, and `transient` replaces the prompt after you press Enter, so the old lines stay short.

Each part is a segment, and a segment is one of these:

| Segment | What it does |
|---|---|
| a string | Shows the text as it is |
| a function | Shows the text it returns. It sees `$?` as the status of the last command |
| a list | Joins the segments in it, in order |
| `{ async = argv, render = fn, placeholder = text }` | Runs `argv` in the background and shows `placeholder` at once. When the program ends, it shows `render(output, status)` |

The async form keeps a slow command off the prompt. Use it for anything that reads the network, the disk or a
large repository.

```lua
psh.prompt {
    left = {
        function() return os.date("%H:%M ") end,
        { async = { "git", "branch", "--show-current" },
          placeholder = "",
          render = function(out) return (out:gsub("\n", " ")) end },
        "$ ",
    },
    transient = "> ",
}
```

The last `psh.prompt` call wins. Setting `PS1` later takes the prompt back. If a function fails, psh prints its
error once and falls back to `PS1`. A program that writes more than 64 KiB fails the same way. `PS1` and `PS2`
get the POSIX expansions (parameters, `$(...)`, arithmetic), then the `%` escapes of zsh, as `print -P` writes
them: `PS1='%F{blue}%~%f %# '` shows the folder in blue. A `%` with no escape after it stays, and `%%` is one `%`.
The `\w` escapes of bash are not read, and `--posix` turns the `%` escapes off. For more, use a `psh.prompt`
function.

A folder name can hold control codes. When the current folder, the previous one or one on the folder stack has such a
name, the prompt keeps only its colors and newlines, ends with a color reset, and shows every other control character as
text, such as `\u{1b}`. A window title or a link in your own prompt then shows as text too. The name itself can still color
its prompt or start a new row through `$PWD`; `%~` shows all of it as text. In all other folders the prompt works as you
wrote it.

### The prompt tools

The integrations [starship](integrations.md#starship) and
[oh-my-posh](integrations.md#oh-my-posh) set both `left` and `right` with async segments. Each one
gives the status, the time of the last command, the number of jobs and the width of the terminal to its
program. Turn on one of them, and leave the other off.

```lua
psh.use("starship")
```

## Tables

The `|>` pipeline prints its results as a table. On a terminal the table has colors, and the columns fit the
width of the window. Into a pipe or a file, the same table has no colors and no width limit. `psh.table` sets how
the tables look. Table support is not in every build of `psh`, so guard the
call:

```lua
if psh.table then
    psh.table {
        border = "heavy",
        padding = 2,
        styles = { table_header = "\27[1;36m" },
    }
end
```

The options:

| Option | Values | Default |
|---|---|---|
| `border` | `rounded`, `light`, `heavy`, `ascii`, `markdown`, `none` | `rounded` |
| `index` | `true` or `false`: a number for each row | on |
| `header_rule` | `true` or `false`: a line under the header | on |
| `padding` | `0` to `4`: the spaces at each side of a cell | `1` |
| `styles` | a table of `table_*` colors, as in `psh.theme` | the defaults |
| `theme` | the name of a saved theme | none |

The colors are the `table_*` names of `psh.theme`: `table_border`, `table_index`, `table_header`, `table_number`,
`table_string`, `table_bool`, `table_nested` and `table_match` (the part of a cell that `find` matched). `NO_COLOR`
turns them off.

### Saved themes

A theme is a set of table options with a name. Save one with `psh.table.theme`, and use it with `theme =`. The
keys of the same call win over the theme, so you can change one thing at a time:

```lua
if psh.table then
    psh.table.theme("dusk", { border = "heavy", header_rule = false })
    psh.table { theme = "dusk", padding = 0 }
end
```

Pipe any data into `table --themes` to list the themes that you can use. It starts with `default`, which psh
always has, and then the names that you saved:

```console
$ ls |> table --themes
default
dusk
```

psh ships no other theme. A theme is a small table of options, so making one takes one call. `"default"` is
the name that you cannot save over.

### Formatting a column

`psh.table.format` turns the values of one column into text. A column named `size` with bytes, for example,
can show kibibytes:

```lua
if psh.table then
    psh.table.format("size", function(n)
        return string.format("%.1f KiB", n / 1024)
    end)
end
```

Pass `nil` as the function to remove the format. The [Lua API](../config/lua.md) has every call of `psh.table`.
