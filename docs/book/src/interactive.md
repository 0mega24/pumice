# The interactive shell

Type, and the line colors itself; history offers the rest; Tab opens a menu. psh has its own line editor, and it
needs no plugin.

![psh at a prompt: a marked typo, a suggestion from history, Tab completion, job control and a history
search](img/interactive.gif)

## What you see while you type

- **Highlighting.** The line is colored as you type it, by the same parser that runs it. A command that does not exist
  is marked as unknown before you press Enter. Keywords, strings, variables, operators and comments have their own
  colors. Change them with `psh.theme`.
- **Suggestions.** The rest of a line that history knows is shown dim after the cursor. `Right` takes all of it, and `Alt-F` takes one word.
- **Paste.** A paste goes into the line as text, also when it has several lines, and nothing runs until you press
  `Enter`. This needs a terminal that sends bracketed paste; in a search, a new line becomes a space.
- **Completion.** `Tab` completes a command, a folder, a file or a variable. When more than one match is left, you
  get a menu, as in fish: one entry for each flag, the matching part marked, and a description in parentheses. In the
  menu, `Tab`, `Down` and `Ctrl-N` choose the next entry, and `Shift-Tab`, `Up` and `Ctrl-P` the one before. `Right` and
  `Left` move one column. The chosen entry shows in the line at once. `Enter` keeps it and does not run the line; `Esc`
  and `Ctrl-C` put back the word you typed; any other key keeps the entry and goes on from it, so `Tab` after a folder
  lists what is in it. `Ctrl-S` starts a search: the text you type filters the entries (any case), `Backspace` widens
  the filter, and the arrows and `Enter` work as before. The argument of `cd`, `pushd` and `z` completes folders only.
- **Multi-line input.** An unfinished command, such as an open quote or `if` with no `fi`, continues on the next line
  (`PS2`). `Up` and `Down` move inside a recalled multi-line command.

Completions come from four places, in this order: your own specs (`psh.complete`), the specs of plugins and the ones
that ship in psh (apt, bluetoothctl, bun, cargo, docker, flatpak, gh, git, go, helm, journalctl, just, kubectl, make,
nix, nmcli, npm, pacman, paru, pnpm, podman, rustup, ssh, sv, systemctl, yarn, yay), the bash-completion files and
`complete` specs of your shell startup files, and last the specs that `psh --update-completions` wrote from the man pages
of the commands on `PATH` (flags only). Where no spec says more, files complete. The shipped specs read their
values from the system at each Tab: units, services, connections, devices, packages, containers, scripts and the like.

## Emacs keys

The default mode is emacs. These keys always work.

| Key | Action |
|---|---|
| `Ctrl-A`, `Home` / `Ctrl-E`, `End` | Start / end of the line |
| `Ctrl-B`, `Ctrl-F`, `Left`, `Right` | One character back / forward |
| `Alt-B`, `Alt-F`, `Ctrl-Left`, `Ctrl-Right` | One word back / forward |
| `Ctrl-P`, `Up` / `Ctrl-N`, `Down` | Older / newer history line (with text typed, only the lines that hold it) |
| `Ctrl-H`, `Backspace` / `Delete` | Delete before / under the cursor |
| `Ctrl-K` | Cut to the end of the line |
| `Ctrl-U` | Cut the whole line before the cursor |
| `Ctrl-W`, `Alt-Backspace` | Cut the word before the cursor |
| `Alt-D` | Cut the word after the cursor |
| `Ctrl-Y` | Paste what you cut |
| `Ctrl-T` | Swap two characters |
| `Ctrl-L` | Clear the screen |
| `Ctrl-D` | End of file on an empty line (exit) |
| `Ctrl-C` | Drop the line |
| `Ctrl-R` | Search history |

`Ctrl-R` opens a search of history. Type some text, and the newest line that holds it shows. `Ctrl-R` again goes to
an older one, `Enter` runs the line, and `Ctrl-G` leaves the search.

## vi mode

![set -o vi, then b, cw, ~, k, x and u](img/features/vi-mode.gif)

Choose it in `config.lua` with `psh.editor { mode = "vi" }`, or in a session with `set -o vi` (`set -o emacs` goes
back). You start in insert mode, and `Esc` goes to command mode.

| Keys | Action |
|---|---|
| `i` `a` `I` `A` | Insert before / after the cursor, at the start / end of the line |
| `h` `l` `0` `$` | Move one character, to the start, to the end |
| `w` `b` | Next / previous word |
| `x` `r` `~` | Delete a character, replace one, change its case |
| `dw` `cw` | Delete or change a word |
| `u` `.` | Undo, repeat the last change |
| `p` | Put what you deleted |
| `k` `j` | Older / newer history line |
| `/` `n` `N` | Search history, next, previous |
| `v` | Edit the line in an editor |

A count before a command repeats it: `3w`, `2x`, `d2w`.

## Your own keys

`psh.bind` gives a key an action, or a function:

```lua
psh.bind("ctrl-o", "UnixLineDiscard")
psh.bind("alt-u", function(line, cursor) return line:upper(), cursor end)
```

The [Lua API](config/lua.md#editor-and-keys) lists the key names and the action names.

## Abbreviations

An abbreviation is a word that grows into a longer text when you type a space or press Enter. You see the long form
before the command runs, and history keeps it.

```lua
psh.abbr("gco", "git checkout")
```

After `gco ` the line reads `git checkout `. Abbreviations expand only in command position, so `echo gco` stays as it
is. Pass `{ anywhere = true }` to expand a word at any place.

## History

![Up visiting only echo lines, then a Ctrl-R search](img/features/history-search.gif)

The history file keeps metadata for each command. Sessions share it: a line that you run in one
terminal is there in the next `Up` of another. A line that starts with a space is not kept (`ignore_space`), and a
repeat of the last line is not kept (`ignore_dups`). Change these with `psh.opt`.

`fc -l` lists the history, and `history import zsh|bash|fish [file]` reads the file of the old shell without adding
a line twice.

## Job control

![Two jobs: one stopped with Ctrl-Z and sent to the background, one brought back and stopped with Ctrl-C](img/features/job-control.gif)

An interactive shell has job control, with process groups:

- `Ctrl-Z` stops the command, `jobs` lists it, `fg` and `bg` bring it back.
- `Ctrl-C` interrupts the command in front and nothing else.
- A job that ends while you type is reported at the next prompt. `set -b` reports it at once.
- `exit` with a stopped job warns you once.

## Look at the time

`timings` shows where the start and each hook spent time, and warns once about a slow hook. See
[Getting started](getting-started.md#check-how-long-the-start-takes). A hook that runs over one second is stopped, and
one that fails three times in a row is turned off, so a broken config never hangs the prompt.

## Hooks from bash and zsh

A line that a tool gives you for bash or zsh works in `~/.pshrc`, below the guard:

```sh
eval "$(zoxide init bash)"
eval "$(direnv hook bash)"
```

The hooks behind such lines are yours to use too. They run at the prompt only, never in a script:

| Hook | When |
|---|---|
| `PROMPT_COMMAND` | Before each prompt: a string, or an array whose items run in order |
| `precmd`, `precmd_functions` | Before each prompt, after `PROMPT_COMMAND` |
| `preexec`, `preexec_functions` | Before a command; `$1` is the line that you typed |
| `chpwd`, `chpwd_functions` | After a `cd`, also in a subshell and for the same folder, as in zsh; not after `cd -q` |

```sh
chpwd() { ls; }
PROMPT_COMMAND='jobs'
```

- The function runs first, then the functions that the array names. A Lua hook of the same moment runs before them.
- `$?` in a hook is the status of your last command, and your next command still sees that status.
- An error ends that hook only. `exit` ends the shell. Ctrl-C ends the hook, and you get the prompt.
- There is no limit of one second here. `timings` lists these hooks, and a slow one warns once.
- psh takes none of these variables from the environment, so set them in `~/.pshrc`.

`trap DEBUG`, `PS0` and `add-zsh-hook` do not work. For starship and atuin use [`psh.use`](config/lua.md#pshusename): their own lines for bash
and zsh need more than psh has.

## The terminal

psh asks the terminal for the kitty keyboard protocol and falls back to the legacy keys when `TERM=dumb` or the
terminal does not answer. It writes the semantic marks (OSC 133) and the current folder (OSC 7), so terminals that
read them can jump between prompts and open new tabs in the same folder. The terminal returns to its normal mode on
exit, on suspend and before each command.

In Ghostty, set `shell-integration = none` and add `psh.use("ghostty")` to `config.lua`: it gives the bar cursor, `sudo` and
`ssh` that keep the terminal setup, and Ghostty's folder on `PATH`.
