# Cookbook

Short recipes for real jobs. Each one is complete: copy the code, run it, and you get the output shown. The other
chapters tell you why things work; this one gets you there fast.

Recipes with `|>` need the data build (a release package or `psh-full`).

## A zsh-like interactive setup

**Task:** a prompt that shows failures, a big history without secrets, abbreviations and one extra key.

Put this in `~/.config/pumice/config.lua`:

```lua
-- Keys: emacs, plus a zsh habit: Alt-E puts sudo in front of the line.
psh.editor { mode = "emacs" }
psh.bind("alt-e", function(line, cursor) return "sudo " .. line, cursor + 5 end)

-- History: big, shared by all terminals, and no secrets.
psh.opt.history_size = 50000
psh.opt.hist_reduce_blanks = true
psh.hook("history_add", function(line)
    return not line:find("TOKEN=")
end)

-- Abbreviations: you see the long form before it runs.
psh.abbr("g", "git")
psh.abbr("gst", "git status --short")
psh.abbr("L", "| less", { anywhere = true })

-- Prompt: the status of a failed command in red, then the folder.
local last = 0
psh.hook("prompt", function(status) last = status end)

local function where()
    local dir, home = psh.var.PWD, psh.var.HOME
    if dir:sub(1, #home) == home then dir = "~" .. dir:sub(#home + 1) end
    return dir
end

psh.prompt {
    left = function()
        local mark = last ~= 0 and ("\27[31m" .. last .. "\27[0m ") or ""
        return mark .. "\27[34m" .. where() .. "\27[0m % "
    end,
    right = function() return os.date("%H:%M") end,
    transient = "% ",
}
```

Open a new terminal:

```text
% ls /nope
ls: cannot access '/nope': No such file or directory
2 ~/src/app %                                                     16:40
```

After `Enter`, the full prompt shrinks to the short `transient` one, so your scrollback stays clean. The line
`echo TOKEN=abc` runs but does not go into history, because the hook returned `false`, and `echo two   spaces` is
kept as `echo two spaces`.

**Why it works:** the `prompt` hook gets the status before each prompt, and the prompt function reads it. Hooks,
options and keys are on the [Lua API](config/lua.md) page; abbreviations and history are in
[The interactive shell](interactive.md#abbreviations).

## A git-aware prompt

**Task:** show the branch, and a `*` when the work tree has changes, without a slow prompt.

```lua
local function branch(out, status)
    if status ~= 0 then return "" end -- not in a git repository
    local name = (out:match("^## (%S+)") or "?"):gsub("%.%.%..*", "")
    local dirty = out:find("\n.") and "*" or ""
    return " \27[35m(" .. name .. dirty .. ")\27[0m"
end

psh.prompt {
    left = {
        function() return (psh.var.PWD:match("[^/]*$")) end,
        { async = { "git", "status", "--porcelain", "--branch" },
          placeholder = "",
          render = branch },
        " % ",
    },
}
```

```text
app (main) % touch new.txt
app (main*) % git switch -qc feature
app (feature*) % cd ..
src %
```

**Why it works:** the `async` segment runs `git` outside the prompt. The prompt shows the `placeholder` at once
and redraws when `git` ends, so a big repository never makes you wait for a key. See
[`psh.prompt`](config/lua.md#pshpromptparts).

**Prefer a ready-made prompt?** One line each:

```lua
psh.use("starship")    -- or:
psh.use("oh-my-posh")
```

Each one does nothing when its program is not on `PATH`, so the same `config.lua` works on every machine. You
configure them as usual, in `starship.toml` or your oh-my-posh theme.

## fzf and zoxide: search history, pick files, jump to folders

**Task:** fuzzy history, a file picker on `Ctrl-T`, and `z` to jump to a folder you used before.

```lua
psh.use("starship") -- the prompt
psh.use("zoxide")   -- z and zi: jump to folders you used
psh.use("fzf")      -- Ctrl-R history, Ctrl-T files, Alt-C folders
```

zoxide learns each folder that you `cd` into. After that, part of the name is enough:

```text

~
❯ cd src/api/handlers

src/api/handlers
❯ cd ~/notes

~/notes
❯ z handl

src/api/handlers
❯ z no

~/notes
❯
```

With fzf, type `wc -l `, press `Ctrl-T`, type `READ` and press `Enter`. The file goes into the line, quoted:

```text
% wc -l 'README.md'
0 README.md
```

`Ctrl-R` opens fzf on your history. The line you choose goes into the buffer, and `Enter` runs it.

**Why it works:** `psh.use` turns on an integration that is built into psh, but only when its program is on `PATH`.
When two integrations want the same key, the last `psh.use` gets it. The list of names is in
[`psh.use`](config/lua.md#pshusename).

## Move from zsh

**Task:** bring over a typical `.zshrc`. This is a generic one:

```sh
export EDITOR=nvim
export PATH="$HOME/.local/bin:$PATH"
typeset -U path
HISTSIZE=50000
setopt autocd extended_glob share_history
autoload -Uz compinit && compinit
zstyle ':completion:*' menu select
bindkey '^R' history-incremental-search-backward
alias ll='ls -lh'
alias -g G='| grep'
mkcd() { mkdir -p -- "$1" && cd -- "$1"; }
PROMPT='%~ %# '
```

Copy it to `~/.pshrc` as it is, and psh starts and tells you which lines to change:

```text
psh: line 3: typeset: Illegal option -U
psh: line 5: setopt: no such option: extended_glob
psh: line 6: autoload: not found
psh: line 7: zstyle: not found
psh: line 8: bindkey: not found
psh: line 10: alias: -g not found
```

Everything else ran: the exports, `setopt autocd`, the alias and the function. Here is where each of those six lines
goes:

| zsh | psh |
|---|---|
| `typeset -U path` | Not needed for one `PATH` line. |
| `HISTSIZE`, `share_history` | `psh.opt.history_size`. History is always shared. |
| `extended_glob` | `shopt -s extglob` |
| `compinit`, `zstyle` | Delete. Completion and its menu are on by default. |
| `bindkey` | `psh.bind`. `Ctrl-R` already searches history. |
| `alias -g G='\| grep'` | `psh.abbr("G", "\| grep", { anywhere = true })` |
| `precmd`, `preexec`, `chpwd` | The same, with their arrays. In place of `add-zsh-hook precmd f`: `precmd_functions+=(f)`. |
| `PROMPT='%~ %# '` | `PS1='%~ %# '`: `PS1` takes the zsh escapes. Or `psh.prompt`, or `psh.use("starship")`. |

The new `~/.pshrc`:

```sh
export EDITOR=nvim
export PATH="$HOME/.local/bin:$PATH"

case $- in *i*) ;; *) return ;; esac

setopt autocd
alias ll='ls -lh'
mkcd() { mkdir -p -- "$1" && cd -- "$1"; }
PS1='%~ %# '
```

And `~/.config/pumice/config.lua`:

```lua
psh.opt.history_size = 50000
psh.abbr("G", "| grep", { anywhere = true })
```

```text
~ % mkcd demo
~/demo % cd ..
~ % src
~/src % ls | grep ap
api
app
```

You typed `ls G ap`; the abbreviation grew into `ls | grep ap` before it ran.

Last, bring your history: `history import zsh` reads `~/.zsh_history` and skips lines that are already there.

**Why it works:** the `case $- ...` line stops scripts there, so a script gets your `PATH` but not your aliases. See
[The three files](getting-started.md#the-three-files). What psh does not take from zsh is listed in
[What does not work](scripting.md#what-does-not-work).

## JSON from a web API: filter, select, sort, to CSV

![JSON from an API filtered and sorted, saved as CSV, then summed by language with SQL](img/features/wf-api-report.gif)

**Task:** get a list from an API, keep the active users, and sort them by commits. The examples read this
`users.json`:

```json
[
  {"id": 1, "name": "ada", "team": "core", "commits": 42, "active": true},
  {"id": 2, "name": "brook", "team": "docs", "commits": 7, "active": true},
  {"id": 3, "name": "cyd", "team": "core", "commits": 19, "active": false},
  {"id": 4, "name": "dee", "team": "infra", "commits": 31, "active": true},
  {"id": 5, "name": "eli", "team": "core", "commits": 3, "active": true}
]
```

Put your API URL where this one reads the local file:

```console
$ curl -s file://$PWD/users.json |> from json |> where active == true \
  |> select name team commits |> sort-by commits -r
╭───┬───────┬───────┬─────────╮
│ # │ name  │ team  │ commits │
├───┼───────┼───────┼─────────┤
│ 0 │ ada   │ core  │      42 │
│ 1 │ dee   │ infra │      31 │
│ 2 │ brook │ docs  │       7 │
│ 3 │ eli   │ core  │       3 │
╰───┴───────┴───────┴─────────╯
```

The same pipeline with `to csv` gives a file for a spreadsheet:

```console
$ open users.json |> where active == true |> select name team commits \
  |> sort-by commits -r |> to csv > active.csv
$ cat active.csv
name,team,commits
ada,core,42
dee,infra,31
brook,docs,7
eli,core,3
```

**Why it works:** `curl` writes bytes, and `from json` turns them into rows. A file needs only `open`. On a terminal
the result is a table; into a file or a pipe it is text. See [Data and SQL](data.md).

## A CSV report with SQL

**Task:** revenue for each customer from an order list. `orders.csv`:

```text
date,customer,product,qty,price
2026-11-02,acme,widget,3,4.50
2026-11-02,globex,gadget,1,19.00
2026-11-03,acme,gadget,2,19.00
2026-11-04,initech,widget,10,4.50
2026-11-05,globex,widget,4,4.50
2026-11-05,acme,gizmo,1,32.00
```

```console
$ open orders.csv |> sql "select customer, count(*) as orders,
  sum(qty * price) as revenue from it group by customer
  order by revenue desc"
╭───┬──────────┬────────┬─────────╮
│ # │ customer │ orders │ revenue │
├───┼──────────┼────────┼─────────┤
│ 0 │ acme     │      3 │    83.5 │
│ 1 │ initech  │      1 │    45.0 │
│ 2 │ globex   │      2 │    37.0 │
╰───┴──────────┴────────┴─────────╯
```

Units for each product, saved as a new CSV file:

```console
$ open orders.csv |> sql "select product, sum(qty) as units from it
  group by 1 order by 2 desc" |> to csv > units.csv
$ cat units.csv
product,units
widget,17
gadget,3
gizmo,1
```

**Why it works:** `sql` loads the rows into an in-memory SQLite table called `it`, so you have all of SQLite. The
query can only read. See [SQL](data.md#sql) and the [`sql` reference](reference/sql.md).

## Find large files and old processes

![The biggest files of a folder, then the files older than 30 days](img/features/wf-files.gif)

**Task:** which files fill this folder, and which ones are old?

```console
$ ls |> where size > 1000000 |> sort-by size -r |> select name size
╭───┬───────────┬────────────╮
│ # │ name      │ size       │
├───┼───────────┼────────────┤
│ 0 │ disk.img  │ 2500000000 │
│ 1 │ movie.mkv │  734003200 │
╰───┴───────────┴────────────╯
$ ls |> where modified < $(date -d "30 days ago" +%s) |> select name modified
╭───┬───────────┬────────────╮
│ # │ name      │ modified   │
├───┼───────────┼────────────┤
│ 0 │ disk.img  │ 2026-06-01 │
│ 1 │ notes.pdf │ 2026-06-01 │
╰───┴───────────┴────────────╯
```

**Task:** which processes have run for a long time? The `ps` source has no start time, but the `ps` program does.
`command` runs the program, and `from ssv -a` reads its columns:

```sh
sleep 600 & a=$!
sleep 600 & b=$!
sleep 4
ps |> where ppid == $$ |> select pid name rss
command ps -o pid,etimes,comm -p $a,$b |> from ssv -a |> where ELAPSED > 3
kill $a $b
```

```text
╭───┬─────────┬───────┬─────────╮
│ # │ pid     │ name  │ rss     │
├───┼─────────┼───────┼─────────┤
│ 0 │ 2800646 │ sleep │ 5304320 │
│ 1 │ 2800647 │ sleep │ 5337088 │
╰───┴─────────┴───────┴─────────╯
╭───┬─────────┬─────────┬─────────╮
│ # │ PID     │ ELAPSED │ COMMAND │
├───┼─────────┼─────────┼─────────┤
│ 0 │ 2800646 │       4 │ sleep   │
│ 1 │ 2800647 │       4 │ sleep   │
╰───┴─────────┴─────────┴─────────╯
```

For the whole system, use `-e` in place of `-p $a,$b` and a real limit, such as `where ELAPSED > 86400` for one day.

**Why it works:** `ls` and `ps` before `|>` give rows, not text, and the table shows `modified` as a date. Without
`|>`, `ls` and `ps` are your usual programs. See [Sources](data.md#sources).

## A POSIX script that runs the same in dash and psh

**Task:** a script that you can give to anyone with a `/bin/sh`. `sizes.sh`:

```sh
#!/bin/sh
# Print each file of a folder with its size in KiB, biggest first.
set -eu
dir=${1:-.}
for f in "$dir"/*; do
    [ -f "$f" ] || continue
    size=$(wc -c < "$f")
    printf '%s %s\n' "$(( (size + 1023) / 1024 ))" "${f##*/}"
done | sort -rn
```

```console
$ dash sizes.sh proj
9 b.log
2 a.txt
1 c.md
$ psh sizes.sh proj
9 b.log
2 a.txt
1 c.md
```

**When you need bash:** arrays and `[[ =~ ]]` make some jobs much shorter. `tags.sh`:

```sh
#!/usr/bin/env psh
tags=(v1.2.0 v1.10.1 v2.0.0-rc1 v2.0.0)
for t in "${tags[@]}"; do
    if [[ $t =~ ^v([0-9]+)\.([0-9]+)\.([0-9]+)$ ]]; then
        echo "release ${BASH_REMATCH[1]}.${BASH_REMATCH[2]}: $t"
    else
        echo "skip $t"
    fi
done
```

```console
$ psh tags.sh
release 1.2: v1.2.0
release 1.10: v1.10.1
skip v2.0.0-rc1
release 2.0: v2.0.0
$ psh --pure --posix tags.sh
psh: line 2: arrays and `+=` are off in posix mode
```

**Why it works:** psh gives a POSIX script the same result as dash, and its bash extensions never change what such a
script does. `--posix` turns the extensions off, so it shows you at once when a script needs more than `sh`. See
[POSIX first](scripting.md#posix-first) and [bash](scripting.md#bash).

## An agent script with limits and a trace

![An agent runs check.sh with limits; |> reads its errors and its trace](img/features/agent-script.gif)

**Task:** let a program run a script, stop it when it runs away, and see what happened. `check.sh`:

```sh
echo "sources: $(ls src | wc -l)"
seq 100000
grep -q TODO src/main.c
echo "no TODO left"
```

```console
$ psh --agent --timeout 60 --cmd-timeout 10 --max-output 20 \
  --trace trace.jsonl check.sh 2> errors.jsonl; echo "exit $?"
sources: 2
1
2
3
4
5
6
7
8
9
10
psh: output cut at 20 bytes
exit 141
```

The errors are JSON lines, so `|>` reads them, and the trace has one line for each command:

```console
$ open errors.jsonl |> select kind status command
╭───┬────────┬────────┬────────────╮
│ # │ kind   │ status │ command    │
├───┼────────┼────────┼────────────┤
│ 0 │ limit  │    141 │ seq 100000 │
│ 1 │ status │    141 │ seq 100000 │
╰───┴────────┴────────┴────────────╯
$ open trace.jsonl |> sql "select argv, status from it"
╭───┬───────────────────────┬────────╮
│ # │ argv                  │ status │
├───┼───────────────────────┼────────┤
│ 0 │ ["ls","src"]          │      0 │
│ 1 │ ["wc","-l"]           │      0 │
│ 2 │ ["echo","sources: 2"] │      0 │
│ 3 │ ["seq","100000"]      │    141 │
╰───┴───────────────────────┴────────╯
```

Take out the `seq` line and run it again. Now `grep` fails, and the script stops there:

```console
$ psh --agent check.sh 2> errors.jsonl; echo "exit $?"
sources: 2
exit 1
$ open errors.jsonl |> select kind line command
╭───┬────────┬──────┬─────────────────────────╮
│ # │ kind   │ line │ command                 │
├───┼────────┼──────┼─────────────────────────┤
│ 0 │ status │    2 │ grep -q TODO src/main.c │
╰───┴────────┴──────┴─────────────────────────╯
```

**Why it works:** `--agent` turns on `errexit`, `nounset` and `pipefail`, reads no startup file, and writes each
error as JSON. A program reads `kind` and `status`, not the message. See [Agent mode](agent.md) and its
[Limits](agent.md#limits).

## A profile that reads one folder and nothing else

![The profile, then ls and grep work, and cat /etc/passwd and ls .. are refused by the kernel](img/features/restricted-profile.gif)

**Task:** let a tool or a guest run `ls`, `cat` and `grep` in `/srv/docs`, and nothing more. As root, write
`/etc/pumice/restricted.toml`:

```toml
[profile.docs]
commands = [
  { path = "/usr/bin/grep", args = ["*"] },
  { path = "/usr/bin/cat", args = ["*"] },
  { path = "/usr/bin/ls", args = ["*"] },
]
paths = { read = ["/srv/docs", "/usr"] }
layers = { landlock = "required" }
```

The file must be owned by root and writable by nobody else. `/usr` is there because the
libraries of the programs live in it. That gives no right to execute: only the three programs run. Then, in `/srv/docs`:

```console
$ psh --profile docs -c 'ls'
notes.txt
todo.txt
$ psh --profile docs -c 'grep -r fix .'
./notes.txt:fix: the parser
$ psh --profile docs -c 'cat /etc/passwd'
cat: /etc/passwd: Permission denied
$ psh --profile docs -c 'ls ..'
ls: cannot open directory '..': Permission denied
$ psh --profile docs -c 'rm notes.txt'
psh: restricted: rm is not allowed
$ psh --profile docs -c 'cat notes.txt > copy.txt'
psh: restricted: a redirection of copy.txt is not allowed
$ psh --profile docs -c 'grep fix notes.txt | cat'
psh: restricted: a pipeline is not allowed
$ psh --profile docs -c 'cd /etc'
psh: restricted: cd to /etc is not allowed
```

This output is from NixOS, where the programs are in `/run/current-system/sw/bin` and the libraries in
`/nix/store`, so the profile listed those. Note that on NixOS many files of `/etc` are links into `/nix/store`, so
a profile that reads `/nix/store` can read them too.

**Why it works:** `cat /etc/passwd` passed the check of the shell (`cat` may take any argument), and the kernel
refused it: Landlock lets the shell and its children touch only the paths of the profile. The keys you leave out
take the strictest value. See [Restricted profiles](restricted.md).

## Write a small plugin and load it

![The files of a todo plugin, then todo add, todo, Tab on todo and plugin list](img/features/plugin-local.gif)

**Task:** a `todo` command with its own completion, loaded only when you first use it. Three files in
`~/src/todo`:

```text
plugin.lua               the manifest
lua/todo/init.lua        the code
completions/todo.lua     the completion spec
```

`plugin.lua`:

```lua
return {
    name = "todo",
    lazy = { commands = { "todo" }, completions = { "todo" } },
}
```

`lua/todo/init.lua`:

```lua
local dir = psh.env.XDG_DATA_HOME or psh.env.HOME .. "/.local/share"
local file = dir .. "/todo.txt"

local function list()
    local n = 0
    for line in io.lines(file) do
        n = n + 1
        print(n .. ". " .. line)
    end
end

psh.command("todo", function(args)
    local verb = table.remove(args, 1)
    if verb == "add" then
        local f = assert(io.open(file, "a"))
        f:write(table.concat(args, " "), "\n")
        f:close()
    elseif verb == "list" or verb == nil then
        if io.open(file) then list() end
    else
        io.stderr:write("todo: add TEXT... or list\n")
        return 2
    end
end, { desc = "a tiny to-do list" })
```

`completions/todo.lua` gives back a spec:

```lua
return {
    files = false,
    subcommands = {
        add = { desc = "add an item", files = false },
        list = { desc = "show the items" },
    },
}
```

Load it in `config.lua`:

```lua
psh.plugin("~/src/todo")
```

Open a new shell:

```text
% todo add buy coffee
% todo add water the plants
% todo
1. buy coffee
2. water the plants
% todo nope
todo: add TEXT... or list
% todo <Tab>
add   (add an item)     list  (show the items)
```

**Why it works:** `lazy` makes `todo` a stub, so the plugin costs nothing at start and loads at the first run or the
first `Tab`. The command is plain Lua with `print` and `io`, so it works in pipelines. See
[Plugins](config/plugins.md) and [the manifest](config/plugins.md#the-manifest).

## Reload your config from your editor

**Task:** save `config.lua`, and every open shell has the change at once. For Neovim, put this in your `init.lua`:

```lua
vim.api.nvim_create_autocmd("BufWritePost", {
    pattern = "*/pumice/*.lua",
    command = "silent !psh --ctl --all reload lua",
})
```

A shell had the prompt `old> `. The file was changed to `new> ` and saved in Neovim, and the waiting shell drew its
new prompt with no key:

```text
old> echo one
one
old>
new> echo two
two
```

From any terminal, the same works by hand, and `query` tells you what a shell is doing:

```console
$ psh --ctl --all reload lua
{"id":1,"ok":true,"pid":2869419}
$ psh --ctl query |> from json |> get ok |> select pid status job tty
╭───┬─────────┬────────┬─────┬────────────╮
│ # │ pid     │ status │ job │ tty        │
├───┼─────────┼────────┼─────┼────────────┤
│ 0 │ 2869419 │      0 │     │ /dev/pts/2 │
╰───┴─────────┴────────┴─────┴────────────╯
```

The reply is JSON, so `|>` reads it like any other data.

**Why it works:** each interactive psh listens on a socket that only your user can open, and does the request at the
next prompt. `set` and `event` let a script change a variable or call your own Lua hook. See
[Control a running shell](ipc.md).
