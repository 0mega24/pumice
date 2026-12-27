# 0012: Agent mode

Status: accepted, 2026-11-15. Changed 2026-11-26: what the timeouts, `--rlimit` and `--max-output` do not cover.
Changed 2026-12-26: limits of processes and file size by default, `--limits`, and more names of `--rlimit` (0064).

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
  - `--max-output BYTES` for each command that runs a program. A builtin, a function, `exec` and the process of
    `$!` are not capped. An interactive shell refuses the option.
  - Only output that goes to the standard output that the shell got is counted: not output to another file, to
    a pipe to the next stage of a pipeline or to a command substitution. A command that redirects its own
    descriptor 1 is not capped, also with `>&3` back to the old output; the same holds for each program of a
    compound command or a function call with such a redirection. Standard error is not capped, also not with
    `2>&1`: the error lines go there.
  - The shell copies the output of the program from a pipe, so the program does not see a terminal. After
    `BYTES` bytes, when more output comes, the shell closes the pipe, adds a newline if the output did not end
    with one, and the line `psh: output cut at BYTES bytes`. The program gets `SIGPIPE` on its next write; the
    status is its own (141 for `SIGPIPE`).
  - The error of a cut has the kind `limit` and comes when the program ends, with its status.
  - When the program ends, the shell copies what the pipe holds and closes it: a process that the program
    left behind gets `SIGPIPE` on a later write.
  - The command timeout and the run timeout end this copy too, also when the reader of the output stalls. The
    output that is left is dropped, and the command has timed out (status 124).
  - `--limits`, with `pids=4096,file_size=64G` by default (0064).
  - `--rlimit cpu=N,as=N,nofile=N,data=N,fsize=N,nproc=N` through `setrlimit`. The soft and the hard limit are both `N`, so Linux
    ends a process that is over its `cpu` limit with `SIGKILL` (status 137), not `SIGXCPU`.
- Environment: inherited by default. `--clean-env` keeps only `PATH`, `HOME`, `LANG`, `TERM` and the variables
  given with `--env NAME`. The shell and its children lose the other variables; `/proc/<pid>/environ` of the shell still shows
  the old ones. `--clean-env` is not a sandbox: restricted mode (0013) is.

## Consequences

- Plain `psh -c` keeps POSIX defaults. Agent mode is opt-in.
- The JSON schemas are a contract. A change needs a new decision record.
