# Data and SQL

Ask your files and your system questions, and get tables back:

```console
$ open sales.csv |> where total > 100 |> sort-by total -r
╭───┬────────┬───────┬───────╮
│ # │ region │ total │ units │
├───┼────────┼───────┼───────┤
│ 0 │ east   │   310 │     9 │
│ 1 │ north  │   120 │     4 │
╰───┴────────┴───────┴───────╯
```

> [!NOTE]
> This page needs the data build: a release package or the `psh-full` Nix package. The minimal build gives
> `structured pipelines need a psh built with data` for `|>`.

Some shells change `|` so that it moves tables. pumice does not. **`|` is always a POSIX byte pipe**, so `sort` is
still `/usr/bin/sort` and an old script means what it always did. Structured data has its own operator, `|>`.

Between two `|>` stages, values move in memory as rows. At the end, the result depends on where it goes: a table on a
terminal, JSON lines into a file or a `|`.

The examples use this `sales.csv`:

```console
$ cat sales.csv
region,total,units
north,120,4
south,75,3
east,310,9
north,95,2
```

## Your first pipeline

`open` reads a file by its extension (`.json`, `.jsonl`, `.ndjson`, `.csv`, `.tsv`). `where`, `sort-by` and the other
commands work on the rows:

```console
$ open sales.csv |> sort-by total -r
╭───┬────────┬───────┬───────╮
│ # │ region │ total │ units │
├───┼────────┼───────┼───────┤
│ 0 │ east   │   310 │     9 │
│ 1 │ north  │   120 │     4 │
│ 2 │ north  │    95 │     2 │
│ 3 │ south  │    75 │     3 │
╰───┴────────┴───────┴───────╯
```

Send the same result to a file or a pipe and it becomes JSON lines, one object for each row:

```console
$ open sales.csv |> where total > 100 |> sort-by total -r
{"region":"east","total":310,"units":9}
{"region":"north","total":120,"units":4}
```

Note the `>` in `where total > 100`: it is not a redirection. After `|>`, the word `where` reads `<`, `>`, `<=` and
`>=` as plain words, so you need no quotes. A data command name never hides a program of the same name, because it is
only looked up after `|>`.

## Sources

![ls sorted by size, env filtered, the last two history entries, and this shell in ps](demo/features/data-sources.gif)

Four commands start a pipeline with rows, so you need no `open` or `from`:

| Source | Rows |
|---|---|
| `ls [-a] [PATH...]` | `name`, `type` (`file`, `dir`, `link`, `other`), `size` (bytes), `modified` (Unix seconds), `mode` (`rwxr-xr-x`). Sorted by name; `-a` adds names that start with `.`. |
| `ps` | `pid`, `ppid`, `name`, `state`, `rss` (bytes), `cpu` (seconds). Linux only. |
| `history` | `cmd`, `cwd`, `exit`, `when` (Unix seconds), `ms`. Oldest first. |
| `env` | `name`, `value` of the exported variables, sorted by name. |

A table shows a whole number in `modified` or `when` as an age (`now`, `2 min ago`, `3 days ago`, or a UTC date after 30 days); the value stays Unix seconds.

```console
$ ls |> sort-by size -r |> first 3
╭───┬───────────┬──────┬─────────┬────────────┬───────────╮
│ # │ name      │ type │ size    │ modified   │ mode      │
├───┼───────────┼──────┼─────────┼────────────┼───────────┤
│ 0 │ big.bin   │ file │ 5000000 │ 1796250078 │ rw-r--r-- │
│ 1 │ mid.bin   │ file │     300 │ 1796250078 │ rw-r--r-- │
│ 2 │ small.txt │ file │       3 │ 1796250078 │ rw-r--r-- │
╰───┴───────────┴──────┴─────────┴────────────┴───────────╯
```

`ps` with two `sleep 300 &` jobs in the background:

```console
$ ps |> where name == sleep
╭───┬─────────┬─────────┬───────┬───────┬─────────┬─────╮
│ # │ pid     │ ppid    │ name  │ state │ rss     │ cpu │
├───┼─────────┼─────────┼───────┼───────┼─────────┼─────┤
│ 0 │ 2707646 │ 2707644 │ sleep │ S     │ 5361664 │ 0.0 │
│ 1 │ 2707647 │ 2707644 │ sleep │ S     │ 5017600 │ 0.0 │
╰───┴─────────┴─────────┴───────┴───────┴─────────┴─────╯
```

A source name wins over an alias or a function of the same name only when `|>` follows it. `ls` alone still runs
your own `ls`. To pipe the bytes of the program into `|>`, write `command ls |> from ssv`. In restricted mode `ls`
reads only the paths that the profile lists, `history` has no file, and `ps` and `env` are refused.

## The commands

| Command | Result |
|---|---|
| `open FILE` | The rows of a data file. |
| `from FORMAT` | Turn text on standard input into rows. FORMAT: `json`, `jsonl`, `csv`, `tsv`, `ssv` (`-a` reads aligned columns). |
| `to FORMAT` | Turn rows into text. FORMAT: `json`, `jsonl`, `csv`, `tsv`. |
| `where COLUMN OP VALUE` | Keep the rows where the test holds. OP: `==`, `!=`, `<`, `>`, `<=`, `>=`. |
| `select COLUMN...` | Keep only these columns, in this order. |
| `sort-by COLUMN [-r]` | Sort the rows; `-r` reverses. Numbers sort before text. |
| `find [-s] TEXT` | Keep the rows with a string or number cell that holds `TEXT` (ASCII case ignored; `-s` or `--case-sensitive` counts it). No regex; nested values are not searched. The rows do not change. On a terminal, a table shows the match in the style `table_match` (bold red). |
| `first [N]`, `last [N]` | The first or last rows. |
| `get COLUMN` | The values of one column. |
| `length` | The number of rows. |
| `sql "SELECT ..."` | Run a query. See below. |

The input of a data command is data, so text needs `from` first. `ssv` is columns split by two or more spaces, which
is what most command output looks like. For output with single spaces between aligned columns, such as `df -h`,
use `from ssv -a`: it reads the column positions from the header, and `Mounted on` stays one name. `-n` means no
header, and `-m count` sets the least number of spaces.

```console
$ printf "name  size\nfoo  3\nbar  10\n" |> from ssv |> to json
[{"name":"foo","size":3},{"name":"bar","size":10}]
$ df -h |> from ssv -a |> select Filesystem Use% "Mounted on" |> first 2 \
  |> to json
[{"Filesystem":"/dev/sda2","Use%":"47%","Mounted on":"/"},{"Filesystem":"tmpfs","Use%":"1%","Mounted on":"/run"}]
$ ps -eo pid,comm,rss |> from ssv -a |> first 2 |> to json
[{"PID":1,"COMMAND":"systemd","RSS":16960},{"PID":2,"COMMAND":"kthreadd","RSS":0}]
$ cat sales.csv |> from csv |> get region
"north"
"south"
"east"
"north"
```

`to csv` ends the pipeline in text, so you can hand the result to a byte pipe:

```sh
cat log.json |> from jsonl |> select ts level |> to csv | gzip > out.gz
```

An error names the command and exits with status 1:

```console
$ echo 5 |> where x > 1
psh: line 1: where: the input is not data; read it with `from` first
```

## SQL

![open users.json, then where, select and sort-by, then SQL with GROUP BY](demo/features/sql-json.gif)

`sql` puts its input in an in-memory SQLite table called `it`, runs one statement and gives the result rows back. You
have the whole SQLite dialect, `json_extract` and window functions included:

```console
$ open sales.csv |> sql "select region, sum(total) as total from it
  group by 1 order by 2 desc"
╭───┬────────┬───────╮
│ # │ region │ total │
├───┼────────┼───────┤
│ 0 │ east   │   310 │
│ 1 │ north  │   215 │
│ 2 │ south  │    75 │
╰───┴────────┴───────╯
$ open sales.csv |> sql "select region, sum(total) as total from it
  group by 1" |> to csv
region,total
east,310
north,215
south,75
```

The statement cannot touch the outside. It must be read-only and a single statement, a pragma cannot change the state
of the process, and no file loads:

```console
$ open sales.csv |> sql "drop table it"
psh: line 1: sql: not authorized
```

Data commands also work in script mode, so this runs from any shell: `psh -c 'open sales.csv |> sql "..."'`. With
`--posix`, `|>` is off and has its POSIX meaning again (a pipe into an empty command).

## Table looks

![table --themes, ascii and markdown borders, and a theme from config.lua](demo/features/table-themes.gif)

`psh.table` in `config.lua` sets how a table prints on a terminal. The keys are `border` (`"rounded"`, `"light"`,
`"heavy"`, `"ascii"`, `"markdown"` or `"none"`), `index` (the `#` column), `header_rule` and `padding`:

```lua
if psh.table then
    psh.table { border = "markdown", index = false }
end
```

The same `open sales.csv |> first 2` then prints:

```console
$ open sales.csv |> first 2
| region | total | units |
|--------|------:|------:|
| north  |   120 |     4 |
| south  |    75 |     3 |
```

`psh.table.theme(name, options)` saves a look under a name, `psh.table { theme = name }` applies it, and `psh.table.format`
turns the values of one column into text (sizes, dates). The [Lua API](config/lua.md#tables) has each call with an
example. The colors come from the `table_*` styles of `psh.theme`, and `NO_COLOR` turns them off. Script mode reads no
`config.lua`, so a script always gets the default look.

## Your own data command

`psh.data.command` adds a command after `|>` in Lua. It gets the rows as a list of tables and gives rows back:

```lua
if psh.data then
    psh.data.command("top", function(rows, args)
        return { table.unpack(rows, 1, tonumber(args[1]) or 5) }
    end)
end
```

A plugin can bring its own commands and themes the same way, so one repository can add `|>` features to a shell.
