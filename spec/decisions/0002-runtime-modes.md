# 0002: One binary, three runtime modes

Status: accepted, 2026-11-15

## Context

The shell must work for a person at a terminal, for scripts and LLM agents, and as a locked-down login shell
(as in binwiederhier/rrsh).

## Decision

All modes share one parser and one executor. The mode only controls which features are on.

| Mode | Selected by | Features |
|---|---|---|
| Interactive | stdin is a terminal and no script, or `-i` | Line editor, `config.lua`, completions, hints, job control. |
| Script | `-c`, a script file, stdin not a terminal, or `--script` | No prompt and no line editor. Deterministic output. Optional `--json-errors`. |
| Restricted | `--restricted`, or started as `rpsh` (argv[0]) | Allowlist policy only. |

Restricted mode:

- Reads only `/etc/pumice/restricted.toml`. The file must be owned by root and not writable by group or others.
  If not, the shell exits with an error.
- Does not read `~/.pshrc`, `config.lua` or any user file.
- Runs only commands in the allowlist. No redirections, no `exec`, no `cd` out of the allowed paths, no change
  to `PATH`, `ENV`, `SHELL` or `LD_*`, no subshells, no functions, no Lua.
- Can not be turned off after start (`set +r` is an error).
- Later: add `landlock` as a second layer.

## Consequences

- Mode detection happens once, at start, before any startup file is read.
- The policy format is a contract. A change needs a new decision record.
