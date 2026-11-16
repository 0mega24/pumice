# 0016: Built-in integrations

Status: accepted, 2026-11-15

## Context

The user's current setup uses starship, zoxide, fzf, direnv-style env and atuin-style history. Each tool has an
init script for each shell, but none for psh.

## Decision

Built-in Lua plugins, embedded in the binary, turned on with `psh.use("<name>")` in `config.lua`:

| Name | What it does |
|---|---|
| `starship` | The prompt calls `starship prompt` with the status, duration and job count. |
| `zoxide` | The `cd` hook calls `zoxide add`; commands `z` and `zi` use `zoxide query`. |
| `fzf` | Ctrl-R (history), Ctrl-T (files), Alt-C (cd). |
| `direnv` | At each prompt, `direnv export json`, then the env changes are applied. |
| `atuin` | `pre_exec`/`post_exec` record to atuin; Ctrl-R opens atuin search. |

- If the program is not on `PATH`, the integration does nothing and gives no error.
- Tests use small fake programs on `PATH`.

## Consequences

- Native autosuggestions and highlighting replace the zsh plugins.
