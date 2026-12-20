# 0003: Startup files and the interactive guard

Status: accepted, 2026-11-15

## Context

Non-interactive shells (scripts, editors, LLM agents) need `PATH`, environment and secrets. The user puts these
at the top of `.zshrc` and stops early in non-interactive shells. Prompt and keybind config has no use outside
interactive mode.

## Decision

| File | Language | Content |
|---|---|---|
| `~/.profile` | POSIX sh | Login environment. |
| `~/.config/pumice/config.lua` | Lua | Prompt, keybinds, colors, completions, hooks, plugins. |
| `~/.pshrc` | Shell commands | `export`, `alias`, functions, `PATH`. Same use as `.zshrc`. |

Load order and use per mode:

| Mode | `~/.profile` | `config.lua` | `~/.pshrc` |
|---|---|---|---|
| Interactive login | yes, first (after `/etc/profile`, 0060) | yes, second | yes, last (whole file) |
| Interactive | no | yes, first | yes, last (whole file) |
| Script login (`-l`, 0060) | yes, first (after `/etc/profile`) | no | yes, until the guard |
| Script (`-c`, file) | no | no | yes, until the guard |
| `--pure` | no | no | no |
| Restricted | no | no | no |

The guard. `.pshrc` stops at a top-level `return`, as a POSIX dot script does:

```sh
export PATH="$HOME/.local/bin:$PATH"
. ~/.config/secrets.env
[[ $- == *i* ]] || return     # or: is-interactive || return
alias ll='ls -l'
```

- `$-` contains `i` only in interactive mode.
- The builtin `is-interactive` returns 0 in interactive mode, else 1.
- `.pshrc` loads after `config.lua`, so shell settings override Lua settings.
- Lua calls shell code with `psh.run("...")`. Shell code calls Lua with the `lua '...'` builtin.

## Consequences

- LLM agent tools should use `--pure` so that they do not get the user's secrets.
- `config.lua` errors must not stop the shell. The shell shows the error and continues with defaults.

## Starter files

- `psh --init-config` writes the starter `config.lua` and `~/.pshrc` from the examples that the binary embeds. It never
  overwrites a file that exists. It prints one line per file and takes no other option.
- An interactive start where neither file exists prints one hint line on standard error, before the first prompt.
- Script mode, `--agent`, `--pure` and restricted mode never print the hint and never write.
