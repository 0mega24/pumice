# 0012: Agent mode

Status: accepted, 2026-11-15. Changed 2026-11-26: what the timeouts and `--rlimit` do not cover.

## Context

LLM agents and tools need a shell that is reproducible, strict, machine-readable and limited.

## Decision

`psh --agent` is script mode with these defaults:

- No startup files (as `--pure`) and no plugins.
- `errexit`, `nounset` and `pipefail` are on. A script can turn them off with `set +e`, and so on.
- `--json-errors`: errors go to stderr as JSON lines:
  `{"type": "error", "kind": "parse|exec|status|timeout|limit", "line": n, "col": n, "command": "...",
  "status": n, "message": "..."}`.
  `status` is 0 when the exit status is not known at the report; the kind `status` line has the exit status.
  `col` and `line` are 0 for an error of the command line.
- Trace: `--trace FILE` or `--trace-fd N` writes one JSON line for each command:
  `{"type": "cmd", "argv": [...], "cwd": "...", "start": <unix ms>, "dur_ms": n, "status": n}`.
  A command that replaces the shell (`exec`) or runs in the background has status 0 and `dur_ms` 0: no process
  is left to wait for it. On a pipe, a line longer than `PIPE_BUF` can mix with a line of another process.
- Limits:
  - `--timeout SECS` for the whole run, `--cmd-timeout SECS` for each command. On timeout, the process group
    gets `SIGTERM`, then `SIGKILL` after 2 seconds. Exit status 124, as `timeout(1)`.
  - With `--timeout`, the script runs in a child of the shell that leads a new process group, so `$$` is the
    ID of that child and `$PPID` that of the shell. After the end of the run, a command gets no group and no
    command timeout: the `SIGKILL` of the run ends it. A job that has its own group (`set -m`) runs on. A
    command that the shell itself runs in the foreground when the run ends has no trace line.
  - A builtin, a function, `exec` and the process of `$!` have no command timeout.
  - A program in the group of a timeout is not in the foreground of the terminal: one that reads the terminal
    stops until the timeout. An interactive shell refuses both options.
  - `--max-output BYTES` for each command. The output is cut, a marker line is added, and an error is
    written.
  - `--rlimit cpu=N,as=N,nofile=N` through `setrlimit`. The soft and the hard limit are both `N`, so Linux
    ends a process that is over its `cpu` limit with `SIGKILL` (status 137), not `SIGXCPU`.
- Environment: inherited by default. `--clean-env` keeps only `PATH`, `HOME`, `LANG`, `TERM` and the variables
  given with `--env NAME`. The shell and its children lose the other variables; `/proc/<pid>/environ` of the shell still shows
  the old ones. `--clean-env` is not a sandbox: restricted mode (0013) is.

## Consequences

- Plain `psh -c` keeps POSIX defaults. Agent mode is opt-in.
- The JSON schemas are a contract. A change needs a new decision record.
