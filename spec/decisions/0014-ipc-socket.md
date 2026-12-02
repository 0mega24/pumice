# 0014: IPC control socket

Status: accepted, 2026-11-15. Changed 2026-12-02: `--ctl` replies name the shell (`pid`).

## Context

Running interactive shells must reload config, take variable changes and events, and report their state.

## Decision

- Only interactive shells listen. `psh.opt.ipc = false` turns it off.
- Socket: `$XDG_RUNTIME_DIR/pumice/<pid>.sock`. The folder has mode 0700 and the socket 0600.
- Each connection is checked with `SO_PEERCRED`. A peer with another uid is refused.
- Protocol: JSON lines. Request `{"id": n, "op": "...", "args": {...}}`, reply `{"id": n, "ok": ..., "error":
  "..."}`.
- Operations:
  - `reload` (`lua`, `rc` or `all`).
  - `set` (`var` or `env`, name, value).
  - `event` (name, data): calls the hooks of the Lua event `ipc` with the name and the data (0044).
  - `query`: pid, tty, cwd, running job, last status.
- `psh --ctl` writes each reply as one JSON line with the `pid` of the shell that answered, so a reply of `--all`
  names its shell.
- `reload`, `set` and `event` run at the next prompt, never during a command. `query` replies at the next wait for
  a key (0044).
- `psh --ctl [--pid N | --all] <op> ...` is the client (0044). It is an option: a command `psh ctl` would
  clash with a script file of the name `ctl`.
- At start, the shell removes stale sockets in the folder: only sockets owned by the same uid that refuse a
  connection.

## Consequences

- The socket is not used in script, agent or restricted mode.
