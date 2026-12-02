# 0002: One binary, three runtime modes

Status: accepted, 2026-11-15. Changed 2026-11-15: restricted mode has profiles (0013). Changed 2026-12-02: a policy
`match` does not start restricted mode (0041).

## Context

The shell must work for a person at a terminal, for scripts and LLM agents, and as a locked-down shell for ssh
forced commands, agent sandboxes, kiosk users and guests.

## Decision

All modes share one parser and one executor. The mode only controls which features are on.

| Mode | Selected by | Features |
|---|---|---|
| Interactive | stdin is a terminal and no script, or `-i` | Line editor, `config.lua`, plugins, completions, hints, job control. |
| Script | `-c`, a script file, stdin not a terminal, or `--script` | No prompt and no line editor. POSIX defaults. |
| Agent | `--agent` | Script mode with strict defaults, JSON errors, trace and limits (0012). |
| Restricted | `--restricted`, `--profile`, or started as `rpsh` (0013); a policy `match` only selects the profile (0041) | One profile from the policy file. |

Restricted mode:

- Reads only `/etc/pumice/restricted.toml` and `/etc/pumice/restricted.d/*.toml`. Each file must be owned by
  root and not writable by group or others. If not, the shell exits with an error.
- Does not read `~/.pshrc`, `config.lua`, plugins or any user file.
- The policy has profiles. The invocation selects one profile (0013). Each profile sets:
  - The allowlist: commands, argument patterns, paths, environment.
  - The layers: Landlock, seccomp, namespaces (network off, private `/tmp`). Each layer is on or off.
  - Interactive or command-only.
- Without a matching profile, the shell refuses to start.
- The mode can not be turned off after start (`set +r` is an error).

## Consequences

- Mode detection happens once, at start, before any file is read.
- The policy schema is a contract. A change needs a new decision record.
