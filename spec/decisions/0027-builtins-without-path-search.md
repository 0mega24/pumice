# 0027: Built-ins without a PATH search

Status: accepted, 2026-11-22.

## Context

XCU 2.9.1.4: only an intrinsic utility is found without a search of `PATH`. A utility that is not
intrinsic (`echo`, `printf`, `pwd`, `test`, `[`) is found by the `PATH` search, and the shell can run
its built-in version at that point. With `PATH=` the command is then not found (status 127). yash
does this. dash does not: it runs its built-in `echo` with any `PATH`.

## Decision

- psh runs `echo`, `printf`, `pwd`, `test` and `[` as built-ins with no `PATH` search, as dash does.
  This is a deviation from XCU 2.9.1.4.
- Reasons: scripts and our own cases depend on it (27 own cases set `PATH=/nonexistent`), and a
  `PATH` lookup for each call costs a system call for no gain.
- The yash cases `simple-p` 172 and 207 test the POSIX rule. They have entries in `skip.txt` that name
  this record.

## Consequences

- A script that needs the rule can call `command -p` or set no `PATH` and use a path with a slash.
