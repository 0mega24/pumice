# Features

Every feature of psh, each with a short recording of the real shell. The recordings come from the tapes in
`docs/demo/features/` of the repository, and `make demos` records them again, so what you see is what this
version does.

## Scripts that run everywhere

### POSIX expansions

Parameter, arithmetic and command expansions, with field splitting by `IFS`, as POSIX describes them.

![psh expanding ${f%%.*}, ${x:-fallback}, $((6 * 7)) and a nested $(...)](img/features/posix-expansions.gif)

### Control flow, functions and traps

`if`, `case`, `for`, `while`, functions and an `EXIT` trap in a script file.

![A script with a trap, a function, loops and a case, run by psh](img/features/posix-control.gif)

### Redirections and here-documents

Here-documents, `set -C` with `>|`, and descriptor copies such as `2>&1 >/dev/null`.

![A here-document letter, noclobber refusing an overwrite, and a descriptor copy](img/features/posix-redirections.gif)

### `set` options

`-e`, `-u`, `-x` and `pipefail` work as in other shells.

![set -e stopping a script, set -u naming the unset variable, an xtrace and pipefail](img/features/set-options.gif)

### The same result as dash

A valid POSIX script prints the same in dash and in psh. The test suites of yash and smoosh check this on every change.

![One script run by dash and by psh, with the same output](img/features/same-as-dash.gif)

### `--posix`

`psh --posix` turns every extension off, so a script that needs bash fails as it would in dash.
[Modes](modes.md) says when you want that.

![Brace expansion and arrays work by default, and --posix turns them off](img/features/posix-mode.gif)

More: [Scripting](scripting.md#posix-first).

## Your bash and zsh habits

### bash arrays

Indexed and associative arrays, `+=`, negative indexes, slices and `mapfile`.

![bash arrays, an associative array and mapfile in psh](img/features/bash-arrays.gif)

### `[[ ]]`, `(( ))` and C-style `for`

![A [[ ]] test with globs, a =~ match with BASH_REMATCH, and a for ((;;)) loop](img/features/bash-tests.gif)

### bash string tools

`${v//a/b}`, `${v^^}`, `${v@Q}`, `printf -v`, `$'...'`, here-strings, brace expansion and process substitution.

![bash parameter operators, printf -v, a here-string, brace expansion and diff of two process substitutions](img/features/bash-strings.gif)

### More of bash

`extglob`, `function name { }`, `case` with `;;&` and `FUNCNAME`.

![extglob, a function keyword, case fall-through and FUNCNAME](img/features/bash-extras.gif)

### zsh globs and qualifiers

`**/` and the qualifiers `(.)`, `(/)`, `om` and `[1,5]`.

![A recursive glob, a glob of folders and the two newest files](img/features/zsh-globs.gif)

### zsh parameter flags and arithmetic

`${(U)v}`, `${(j:,:)a}`, float arithmetic, `print -l`, `${+name}` and `always`.

![zsh parameter flags, float arithmetic, print and always](img/features/zsh-params.gif)

### Directory stack and named folders

`pushd`, `popd`, `dirs -v` and `hash -d`.

![pushd and dirs -v, and a named folder ~logs](img/features/zsh-dirs.gif)

### `AUTO_CD`

![setopt autocd, then a folder name alone changes to it](img/features/autocd.gif)

### `zle -U`

A function types text at the next prompt, for you to edit and run.

![A function puts git commit --amend at the next prompt](img/features/zle-u.gif)

### The tools you source today

nvm, asdf, sdkman, the conda hook and bash-completion load with no change.

![nvm.sh and bash_completion loaded in psh](img/features/compat-tools.gif)

More: [Scripting](scripting.md#bash) and [zsh](scripting.md#zsh).

## At the prompt

### Syntax highlighting

An unknown command is marked as you type it, and the mark goes when you fix it.

![ehco is marked, then echo is not; keywords, strings and comments have colors](img/features/highlight.gif)

### Autosuggestions

A suggestion from history appears as you type. Right takes all of it, Alt-F one word.

![A grey suggestion from history, taken with Right and word by word with Alt-F](img/features/suggestions.gif)

### Tab completion with menus

Folders, variables, and menus with descriptions from the completion specs that ship with psh.

![Tab completing a folder, a variable, git switch branches and ls flags with descriptions](img/features/completion.gif)

### History search

Up with typed text visits only the lines that hold it. Ctrl-R searches all of history.

![Up visiting only echo lines, then a Ctrl-R search](img/features/history-search.gif)

### History import

`history import zsh`, `bash` or `fish` brings your old history along, so suggestions work from the first day.

![history import zsh, then a suggestion from the imported history](img/features/history-import.gif)

### vi keys

![set -o vi, then b, cw, ~, k, x and u](img/features/vi-mode.gif)

### emacs keys

![Ctrl-W, Ctrl-A, Alt-F, Ctrl-Y and Ctrl-T editing a line](img/features/emacs-keys.gif)

### Multi-line commands

A command over several lines comes back whole with Up.

![A for loop typed over three lines, then recalled with Up](img/features/multiline.gif)

### Job control

`&`, Ctrl-Z, `jobs`, `bg`, `fg`, Ctrl-C and `kill %n`.

![Two jobs: one stopped with Ctrl-Z and sent to the background, one brought back and stopped with Ctrl-C](img/features/job-control.gif)

### Did you mean

A command that is one or two typing mistakes away from a real one gets a hint.

![A mistyped git gives: did you mean git](img/features/did-you-mean.gif)

### Self-documenting functions

A `## name: text` comment over a function, and `doc` lists them. `help` shows any built-in.

![doc lists mkcd and serve from .pshrc; help cd](img/features/self-documenting.gif)

### The footgun guard

An interactive shell refuses commands such as `rm -rf /`. `unguarded` runs one anyway when you mean it.

![Agent mode errors, rm -rf / refused at the prompt, and a restricted profile](img/locked-down.gif)

More: [The interactive shell](interactive.md).

## Startup files and modes

### Which file runs when

`~/.profile` for login shells, `config.lua` for people at a prompt, `.pshrc` up to its guard for scripts too, and
nothing at all for `--pure` and `--agent`. `timings` shows where the start time went.

![Each startup file prints a line, so the order in each mode is visible; then timings](img/startup.gif)

### Five modes

![The same shell as a script, in posix mode, as an agent, restricted and interactive](img/features/modes.gif)

More: [Getting started](getting-started.md#the-three-files) and [Modes](modes.md).

## Fast, and it stays fast

The time from the start of an interactive shell to its first prompt, each with the same aliases and history
options and the usual extras of its kind (`make bench` measures it on your machine; these are from one machine):

| Shell and config | First prompt |
|---|---|
| psh | 4.2 ms |
| psh with starship, zoxide, fzf, five plugins, abbreviations and completion specs | 10.6 ms |
| fish | 46.9 ms |
| zsh with compinit, autosuggestions, zoxide, fzf and syntax highlighting | 119.2 ms |

A key press redraws the line in under 0.1 ms. (The recordings on this page run six at a time in a browser
terminal, so the times they show are higher.) Three rules keep it that way when your config grows.

### Slow prompt parts run beside you

A prompt part that runs a program each time (git status in a big repository) holds every prompt back. With
`async`, the prompt draws at once with a placeholder, you type, and the part fills in when the program ends. psh
also names a slow part, with its file and line.

![A prompt part that takes 1.5 s: first it holds every prompt, then as async the prompt and the typing never wait](img/features/async-prompt.gif)

### Plugins load when you use them

A lazy plugin costs nothing at start: its command is a stub until you run it, and `timings` shows the load.

![25 lazy plugins: timings shows no plugin at start; p7 loads at its first run in under a millisecond](img/features/plugin-lazy.gif)

### A slow hook cannot hold you

A hook that runs over one second is stopped, and one that fails three times in a row is turned off.

![A hook that hangs is stopped after one second, turned off after three times, and the shell is fast again](img/features/slow-hook.gif)

## Config in Lua

### Prompt

`psh.prompt` takes strings, functions and async segments, a right prompt, and a transient prompt that keeps old
lines short.

![A prompt with the folder and an async git branch, a clock on the right, and a short transient prompt](img/features/lua-prompt.gif)

### Theme

![psh.theme with colors for commands, unknown words, strings and suggestions](img/features/lua-theme.gif)

### Keys

![Ctrl-O adds | wc -l to the line, Alt-U makes the last word upper case, Ctrl-X drops the line](img/features/lua-keys.gif)

### Hooks

`cd`, `pre_exec`, `post_exec`, `not_found`, `history_add`, `prompt`, `startup`, `exit` and `ipc`.

![A cd hook, a slow command report, a hint for a missing command and a line kept out of history](img/features/lua-hooks.gif)

### Commands, aliases, abbreviations and variables

![A Lua command in a pipeline, an alias, an abbreviation that expands at Space, a variable from Lua and doc](img/features/lua-commands.gif)

### A mistake does not lock you out

An error names the file and line, and the shell starts with everything set before it.

![config.lua with a typo: the error names line 2, and the alias of line 1 works](img/features/lua-errors.gif)

### Completion specs

![psh.complete with subcommands, flags and values, shown in the Tab menu](img/features/completion-specs.gif)

### Completions from `--help`

![complete --from-help makes a spec from the help text of a program](img/features/complete-from-help.gif)

### Integrations

starship, zoxide, fzf, atuin, direnv, mise, carapace and more, each with one `psh.use` line.

![A starship prompt, a zoxide jump, an abbreviation and a git branch menu](img/configured.gif)

More: [The Lua API](config/lua.md) and [Integrations](batteries/integrations.md).

## Plugins

### A plugin of your own

A folder with a manifest and Lua code. With `lazy` it loads at its first use.

![The files of a todo plugin, then todo add, todo, Tab on todo and plugin list](img/features/plugin-local.gif)

### Plugins from git, pinned

`plugin add` clones and writes the commit to `plugins.lock`. The shell never downloads by itself.

![A missing plugin is named at start; plugin add, plugin list, the lock file, and the plugin at work](img/features/plugin-git.gif)

More: [Plugins](config/plugins.md), and to write one: [Write a plugin](guides/plugins.md).

## Control a running shell

`psh --ctl` reads the state of your shells as JSON and changes them: reload the config, set a variable, fire an event.

![psh --ctl query as a table, then a reload that changes the prompt, then a variable set from outside](img/features/control.gif)

More: [Control a running shell](ipc.md).

## Data and SQL

### A table on the terminal, JSON lines in a pipe

The same pipeline draws a table for you and gives JSON lines to a pipe or a file, so scripts and people both get
what they need.

![One pipeline as a table, then as JSON lines through cat and into a file, then as TSV](img/features/data-output.gif)

### JSON

![open users.json, then where, select and sort-by, then SQL with GROUP BY](img/features/sql-json.gif)

### CSV

![open sales.csv, then SQL totals, then the report as Markdown and as CSV](img/features/sql-csv.gif)

### Logs in JSON lines

![Errors from app.jsonl, a count by level, and the slow requests](img/features/sql-logs.gif)

### The output of any command

`from ssv` reads columns, and the row sources `ls` and `ps` give rows directly.

![SQL on df, on the files of a folder, and on the processes of this shell](img/features/sql-commands.gif)

### XML

psh reads JSON, CSV and TSV itself. For XML, a converter such as `yq` hands JSON to `|>`.

![yq turns an XML feed into JSON, and SQL picks the popular items](img/features/sql-xml.gif)

### SQLite databases

`sqlite3 -json` reads a database, and `|>` groups, sorts and writes CSV.

![Orders from a SQLite file, totals by customer, and the big orders as CSV](img/features/sql-sqlite.gif)

### Row sources

`ls`, `ps`, `env` and `history` after `|>` give rows, not text.

![ls sorted by size, env filtered, the last two history entries, and this shell in ps](img/features/data-sources.gif)

### Text into rows

![from ssv, from csv and from json reading the output of printf and echo](img/features/data-text.gif)

### `find`, `get` and `length`

![find marks Oslo, length counts the rows, get gives a list](img/features/data-find.gif)

### Table looks

![table --themes, ascii and markdown borders, and a theme from config.lua](img/features/table-themes.gif)

### Data commands in Lua

![A top command written in Lua and a money format for one column](img/features/data-lua.gif)

More: [Data and SQL](data.md).

## Agent mode

### Errors as JSON

![psh --agent stops at the first failure and writes one JSON line for each error](img/features/agent-errors.gif)

### A trace of every command

![psh --agent --trace writes JSON lines, and |> reads them](img/features/agent-trace.gif)

### Limits

![A run timeout, a command timeout and an output cap](img/features/agent-limits.gif)

### A clean environment

![--clean-env keeps PATH, HOME, LANG and TERM, and --env adds one name](img/features/agent-clean-env.gif)

### One line at a time

![psh --agent --repl keeps variables and the folder between lines, and goes on after a failure](img/features/agent-repl.gif)

More: [Agent mode](agent.md).

## Restricted profiles

### A profile

A list of programs, the folders they may read, and Landlock so that the kernel holds the programs to it too.
A file that the user can read or write is not a program for that reason: only the list and `paths.exec` say what may execute.

![The profile, then ls and grep work, and cat /etc/passwd and ls .. are refused by the kernel](img/features/restricted-profile.gif)

### What the shell refuses

![Other programs, redirections, pipes, cd, command substitution, PATH and functions are refused](img/features/restricted-refusals.gif)

### Drop-in files

One file per profile in `restricted.d/`. A file that others can write, or a profile defined twice, stops the start.

![A drop-in profile works; a group-writable file and a duplicate profile stop the start](img/features/restricted-dropins.gif)

### Kernel layers

![No network, a private /tmp, and Landlock refusing /etc/passwd](img/features/restricted-layers.gif)

### ssh forced commands

`command="psh --restricted"` in `authorized_keys`. psh checks `SSH_ORIGINAL_COMMAND` as plain words before anything
runs. The recording sets the two variables that sshd sets.

![The authorized_keys line and the profile; ls and cat work, other commands and operators are refused](img/features/restricted-ssh.gif)

### `rpsh-NAME`

A link called `rpsh-NAME` is a shell restricted to the profile `NAME`, for a login shell set with `chsh`.

![rpsh-docs runs cat and refuses rm](img/features/rpsh.gif)

More: [Restricted profiles](restricted.md).

## Workflows

### An API report

![JSON from an API filtered and sorted, saved as CSV, then summed by language with SQL](img/features/wf-api-report.gif)

### Big and old files

![The biggest files of a folder, then the files older than 30 days](img/features/wf-files.gif)

### An agent script with limits

![An agent runs check.sh with limits; |> reads its errors and its trace](img/features/agent-script.gif)

More: [Cookbook](cookbook.md).

## Without a recording

These work but show nothing that a recording can catch:

- The kitty keyboard protocol, with a fallback for other terminals.
- OSC 133 marks for prompts and commands, and OSC 7 for the folder, so a terminal can jump between prompts and open
  a new tab in the same folder.
- A warning when a hook is slow, a one-second limit for hooks that block, and `psh.async` for the slow parts.
- A syslog line for each command of a restricted shell.
- The control socket refuses other users (`SO_PEERCRED`).
- Packages: deb, rpm, the AUR, static tarballs, Nix, and modules for NixOS and home-manager. See [Install](install.md).
- The man page, `man psh`.
