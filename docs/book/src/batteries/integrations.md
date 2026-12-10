# Integrations

An integration is a small piece of Lua that comes with `psh`. You turn it on with `psh.use("name")`, and it
wires one tool into the shell: its history on Ctrl-R, its folder jump, its prompt, or its environment.

```lua
psh.use("fzf")
```

`psh.use` works in two steps. It checks that the program is on `PATH`, and only then it sets up the tool. The
check runs after `.pshrc`, so a `PATH` that `.pshrc` sets counts. A missing program means nothing happens and no
error shows. Two integrations have no program check: `ghostty` (which looks at the terminal) and
`command-not-found` (which does nothing without `pkgfile` or `nix-locate`, see below). An unknown name is an
error.

When two integrations bind the same key, the last `psh.use` wins. That affects three keys:

| Key | Integrations | Put the one you want last |
|---|---|---|
| Ctrl-R | `fzf`, `atuin`, `mcfly` | the history search you like |
| Ctrl-T | `fzf`, `television` | the file picker you like |

`navi` binds Ctrl-G, and no other integration uses that key.

The sections below follow the same order for each tool: what it gives, the program it needs, its keys or
commands, and the variables it reads. Where a tool reads no variable, the section says so.

## Find things

### fzf

Gives fuzzy search of the history on Ctrl-R, of the files on Ctrl-T and of the folders on Alt-C.

- Needs: `fzf`.
- Keys: Ctrl-R, the history with the line you typed as the query; Ctrl-T, a file, which is put in the line
  at the cursor; Alt-C, a folder, to which `cd` goes. Esc keeps the line as it was.
- Reads: `FZF_CTRL_T_COMMAND` is the command that lists the files for Ctrl-T. `FZF_ALT_C_COMMAND` is the
  command that lists the folders for Alt-C. Without it, Alt-C walks the folders itself, and includes hidden ones.

### television

Gives a picker that starts with the word before the cursor as its query.

- Needs: `tv`, the program of television.
- Keys: Ctrl-T. The choice replaces the word before the cursor, quoted.
- Reads: nothing.
- Note: with `fzf` on too, Ctrl-T goes to whichever you `psh.use` last.

### zoxide

Remembers the folders that you visit, and jumps to them by a part of the name.

- Needs: `zoxide`.
- Commands: `z` goes to the best match, `zi` shows the matches to choose from. `z` with no word goes home,
  `z -` goes back, and `z DIR` goes to `DIR` when it exists.
- Reads: nothing. Each `cd` adds the folder to the database of zoxide.

### yazi

Gives a file manager that changes the folder of the shell when you leave it.

- Needs: `yazi`.
- Command: `y`. It starts yazi with its arguments. When you leave in another folder, the shell goes there.
- Reads: nothing.

### broot

Gives a tree browser that can run a command for you.

- Needs: `broot`.
- Command: `br`. It starts broot with its arguments. When broot gives a command for the choice, such as a `cd`,
  the shell runs it.
- Reads: nothing.

### navi

Asks [navi](https://github.com/denisidoro/navi) for a snippet.

- Needs: `navi`.
- Keys: Ctrl-G. The line is the query. The snippet replaces the line, and Esc keeps the line.
- Reads: nothing.

## History

### atuin

Stores every command in atuin, and searches it on Ctrl-R.

- Needs: `atuin`.
- Keys: Ctrl-R, the atuin search. Its choice goes in the line.
- Reads: nothing. Each command is recorded with its exit code and its time, in the background.

### mcfly

Stores every command in mcfly, and searches it on Ctrl-R. A choice goes in the line, and Enter runs it.

- Needs: `mcfly`.
- Keys: Ctrl-R.
- Reads: nothing. It sets `MCFLY_HISTORY` and `MCFLY_SESSION_ID` for the shell, so that mcfly can read them.
  The history file is in the temporary folder, and it stays there after the shell ends.

## Prompt

### starship

Draws the prompt with [starship](https://starship.rs). The prompt parts that the program writes come in
the background, so a slow starship never holds a key.

- Needs: `starship`.
- Keys: none.
- Reads: starship reads its own settings, such as `starship.toml`. psh sets `STARSHIP_SHELL` to `sh`.
  It gives the status of the last command, the time it took, the number of jobs and the width of the
  terminal to starship.

### oh-my-posh

Draws the prompt with [oh-my-posh](https://ohmyposh.dev). It works like `starship`: the parts come in the
background.

- Needs: `oh-my-posh`.
- Keys: none.
- Reads: nothing from the environment. It gets the same facts as starship, and the folder from `PWD`.

Use one of them. Each one sets the whole prompt, so the last `psh.use` of the two wins.

## Environment

### direnv

Loads the `.envrc` of a folder when the prompt shows. It sets the variables that direnv gives, and unsets the
ones that it removes.

- Needs: `direnv`.
- Keys: none.
- Reads: nothing. The check runs at every prompt, in the background, so the next command sees the new variables.

### mise

Sets the variables of [mise](https://mise.jdx.dev) when you enter a folder and after a `mise` command.

- Needs: `mise`.
- Keys: none.
- Reads: nothing. It keeps the old value of each variable, and puts it back when mise stops to set it. The
  shims of mise on `PATH` cost nothing, so use them if this is too slow for you.

### fnm

Puts the Node of [fnm](https://github.com/Schniz/fnm) first on `PATH`. A folder with a `.node-version` or an
`.nvmrc` file gets its Node when you enter it.

- Needs: `fnm`.
- Keys: none.
- Reads: nothing. It runs `fnm env --json` at start, and `fnm use` at each `cd` to a folder with such a file.

## Terminal and system

### ghostty

Adds what the [Ghostty](https://ghostty.org) integration does and psh does not do itself. It works only when
the terminal is Ghostty. It changes three things:

- The cursor is a bar at the prompt. It goes back to the default while a command runs.
- `ghostty +ssh-cache` is found on `PATH`.
- `sudo` keeps `TERMINFO`, and `ssh` uses `xterm-ghostty` for a host whose terminfo is there.

- Needs: nothing, but the terminal must be Ghostty.
- Keys: none.
- Reads: `TERM_PROGRAM`, `TERM`, `GHOSTTY_RESOURCES_DIR` and `GHOSTTY_BIN_DIR`, to see Ghostty and to find its
  folder.

### command-not-found

When a command is not found, it names the package that has it. `pkgfile` comes first. When it finds nothing,
`nix-locate` gives a `nix shell` line instead.

- Needs: `pkgfile` (Arch) or `nix-locate` (from nix-index).
- Keys: none.
- Reads: nothing. It runs with no check of its program, so it is on even when neither tool is installed. It then
  prints nothing.

### carapace

Gives completions from [carapace](https://carapace.sh) for every command that has no other spec.

- Needs: `carapace`.
- Keys: none. Tab asks carapace, and the files come when it has no answer.
- Reads: nothing. Each Tab runs `carapace` once.

For the order of the completion sources, see [Completions](completions.md#other-sources).

