# 0031: A syntax error in eval or dot text ends a non-interactive shell

Status: accepted, 2026-11-23.

## Context

`psh -c 'command eval fi; echo survived'` printed `survived`, as dash and bash do. POSIX.1-2024 says
otherwise:

- XCU 2.8.1, table: "Shell language syntax error | shall exit" (non-interactive). Note 1, which lets
  `command` keep the shell, is only on the row "Special built-in utility error".
- `eval`, EXIT STATUS: "a non-zero exit status if the concatenation could not be parsed as a command
  and the shell is interactive (and therefore did not abort)".
- `.`, EXIT STATUS: "if the commands in the file could not be parsed, and the shell is interactive
  (and therefore does not abort)".

yash agrees with the text; dash and bash differ.

## Decision

- A syntax error in the text of `eval` or in a file of `.` is `Flow::Fatal(2)`, with or without
  `command`. A non-interactive shell exits; an interactive shell goes on with status 2.
- This is a deviation from dash on purpose. The own cases `2.14/eval-syntax-error*` and
  `2.14/dot-syntax-error*` are recorded from yash.

## Consequences

- `Flow::Error` is now only for errors of special built-ins.
- A script that relied on `command eval` to survive a syntax error stops.
