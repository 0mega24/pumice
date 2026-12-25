# Getting started

One command gives you a working setup, and it never overwrites a file:

```console
$ psh --init-config
wrote /home/you/.config/pumice/config.lua
wrote /home/you/.pshrc
```

This chapter walks through both files.

## The three files

![Each startup file prints a line, so the order in each mode is visible; then timings](img/startup.gif)

pumice reads three startup files of yours, and a script never reads your interactive config. A login shell reads
the system's `/etc/profile` first, as sh, dash and bash do; on NixOS it sets the whole `PATH`.

| File | What goes in it | Read by |
|---|---|---|
| `/etc/profile` | The system login environment | Login shells only |
| `~/.profile` | Your POSIX login environment. Unchanged. | Login shells only |
| `~/.pshrc` | `export`, `alias`, functions and `PATH`, like `.zshrc` | Interactive shells; scripts up to the guard |
| `~/.config/pumice/config.lua` | Prompt, theme, keys, hooks, completions, plugins | Interactive shells only |

A login shell is one whose name starts with `-` (as `login` and greetd start it), or one started with `-l` or
`--login`. The order in an interactive login shell is `/etc/profile`, `.profile`, then `config.lua`, then `.pshrc`.
`.pshrc` comes last, so a setting in shell code wins over one in Lua.

| Mode | `/etc/profile`, then `~/.profile` | `config.lua` | `~/.pshrc` |
|---|---|---|---|
| Interactive login | first | second | last, whole file |
| Interactive | no | first | last, whole file |
| Script login (`-l -c`) | first | no | up to the guard |
| Script (`-c`, a file, a pipe) | no | no | up to the guard |
| `--pure`, `--agent`, restricted | no | no | no |

`ssh host cmd` runs `psh -c cmd`, which is not a login shell: it reads `.pshrc` up to the guard, as bash reads
`.bashrc` there. Put what such commands need above the guard.

## The starter `.pshrc`

`psh --init-config` writes this file. Scripts and agents get the lines above the guard:

```sh
# Environment: scripts and agents get this too.
export PATH="$HOME/.local/bin:$PATH"
export EDITOR=vi

# Everything below is for people at a prompt, so scripts stop here.
case $- in *i*) ;; *) return ;; esac

alias ll='ls -lh'
alias la='ls -lAh'
alias ..='cd ..'

# A function: make a folder and go in.
mkcd() {
    mkdir -p -- "$1" && cd -- "$1"
}
```

The guard is a top-level `return`, as in a POSIX dot script. `$-` has `i` only in an interactive shell, and
`is-interactive || return` says the same. Put secrets and `PATH` above the guard and everything about the prompt
below it. If you come from zsh, this is the layout of a `.zshrc`.

```sh
$ psh -c 'echo $EDITOR; alias ll'
vi
psh: line 1: alias: ll not found
```

A script sees `EDITOR` but not the alias, because it stopped at the guard.

## The starter `config.lua`

Every line is optional. The file is plain Lua, and an error in it prints the file and line, then the shell starts
with defaults.

```lua
-- Editor: "emacs" (default) or "vi".
psh.editor { mode = "emacs" }

-- Keys: an action name, or a function that gets the line and the cursor
-- and gives both back.
psh.bind("ctrl-o", "UnixLineDiscard")

-- Colors: SGR sequences. The names are command, unknown, keyword, string,
-- variable, comment, suggestion, ...
psh.theme { suggestion = "\27[90m" }

-- An abbreviation expands when you type a space after it.
psh.abbr("gco", "git checkout")
psh.abbr("gst", "git status")

-- A hook: tell me when a command took more than 10 seconds.
psh.hook("post_exec", function(_, _, seconds)
    if seconds > 10 then
        io.stderr:write(string.format("took %.0f s\n", seconds))
    end
end)

-- Tables of the |> pipeline (only in the -full build). "heavy" is one of
-- the border styles.
if psh.table then
    psh.table { border = "heavy" }
end
```

Read it from the top: `psh.editor` picks the keys, `psh.bind` adds one, `psh.theme` changes a color, `psh.abbr`
adds an abbreviation, `psh.hook` runs a function on an event, and `psh.table` is there only when the build has the
data feature. The [Lua API](config/lua.md) lists them all.

The file `config-batteries.lua` in the examples turns on the integrations. Each one needs its program on `PATH`
and does nothing without it:

```lua
psh.use("starship") -- the prompt
psh.use("zoxide")   -- `z` and `zi` jump to folders you used
psh.use("fzf")      -- Ctrl-R history, Ctrl-T files, Alt-C folders
```

## Try it without your files

`--pure` reads no startup file, whatever the mode. Use it to see if a problem is in your config, or to run a tool
that must not get your environment:

```sh
$ env -u EDITOR psh -c 'echo ${EDITOR:-unset}'
vi
$ env -u EDITOR psh --pure -c 'echo ${EDITOR:-unset}'
unset
```

## Check how long the start takes

The `timings` builtin shows where the time of the start went:

```text
$ timings
start
        ms   percent  step
      1.33    100.00  first prompt
      0.51     38.17  config.lua
      0.42     31.64  .pshrc
      0.28     21.35  lua prelude
plugins
hooks
segments
```

(The numbers are from one run on a small machine.) A hook that takes long warns once. `timings --json` gives the same
as data and `timings --reset` clears it.
