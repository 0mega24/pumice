# Example configs

`psh` ships starter files. Each one is a working example, with a comment on each line. Copy the lines you
want, and leave the rest.

The fastest start is to let `psh` write the two starter files for you. It keeps any file that exists:

```console
$ psh --init-config
```

This writes `~/.config/pumice/config.lua` and `~/.pshrc`. The installed packages also put the examples in
`/usr/share/pumice/examples/`.

## config.lua

`examples/config.lua` is the starter `config.lua`. It shows the calls that most people use:

| Line | What it does |
|---|---|
| `psh.editor { mode = "emacs" }` | Keeps the emacs keys. Use `"vi"` for the vi keys |
| `psh.bind("ctrl-o", "UnixLineDiscard")` | Binds Ctrl-O to an action |
| `psh.theme { suggestion = "\27[90m" }` | Makes the suggestion gray |
| `psh.abbr("gst", "git status")` | Expands `gst` to `git status` when you type a space after it |
| `psh.hook("post_exec", ...)` | Prints the time of each command that takes more than 10 seconds |
| `psh.table { border = "heavy" }` | Sets the border of the `\|>` tables (only where table support is built in) |

It has no `psh.use` line, so no integration is on. The comment at its end points to `config-batteries.lua`.

## config-batteries.lua

`examples/config-batteries.lua` turns on five integrations:

```lua
psh.use("starship") -- the prompt
psh.use("zoxide")   -- `z` and `zi` jump to folders you used
psh.use("fzf")      -- Ctrl-R history, Ctrl-T files, Alt-C folders
psh.use("atuin")    -- shared history; its Ctrl-R wins over fzf's
psh.use("direnv")   -- loads .envrc when you enter a folder
```

| Integration | Program | What you get |
|---|---|---|
| `starship` | `starship` | The prompt |
| `zoxide` | `zoxide` | `z` and `zi` for the folders you used |
| `fzf` | `fzf` | Ctrl-R, Ctrl-T and Alt-C |
| `atuin` | `atuin` | Your history in atuin, and its Ctrl-R. It replaces the Ctrl-R of `fzf` |
| `direnv` | `direnv` | The `.envrc` of a folder, loaded at each prompt |

The file ends with a comment for plugins, which is described in the [plugins chapter](../config/plugins.md). Each
integration does nothing when its program is not on `PATH`, so the file is safe on any machine.

## pshrc

`examples/pshrc` is the starter `~/.pshrc`. It has shell code, as a `.zshrc` does. It sets:

- `PATH`, with `~/.local/bin` first, and `EDITOR=vi`. Scripts and agents get these too.
- Three aliases for people at a prompt: `ll`, `la` and `..`.
- A function, `mkcd`, which makes a folder and goes into it.

The file stops early for scripts with `case $- in *i*) ;; *) return ;; esac`. Everything below that line runs
only at a prompt.

## restricted.toml

`examples/restricted.toml` is an example for an administrator, not for a person. It is a restricted profile for
the user `backup`:

```toml
[profile.backup]
match = { user = ["backup"] }
commands = [{ path = "/usr/bin/rsync", args = ["*"] }]
paths = { read = ["/srv/backup", "/usr/lib"], write = ["/srv/backup"] }
layers = { landlock = "required" }
```

The `backup` user can run `rsync` with any arguments, and can write only in `/srv/backup`. `/usr/lib` has the libraries
of `rsync`; no program there can run. The shell does not start without Landlock. Put the file in `/etc/pumice/restricted.d/`, owned by root. The
[restricted profiles](../restricted.md) chapter explains each key.

## Try a config without yours

`--pure` starts `psh` without any startup file, so none of your own settings apply. It is useful when a
problem might come from your config:

```console
$ psh --pure -c 'echo ok'
ok
```

To try an example alone, point `HOME` at an empty folder, and copy the example into its config folder.
