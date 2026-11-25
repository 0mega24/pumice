# 0035: `&>` and `&>>` are on by default

Status: accepted, 2026-11-24.

## Context

`cmd &>file` sends standard output and standard error to the file in bash and zsh. In POSIX it is `cmd &` and then `>file`, so
an L2 feature would change the result of a valid POSIX script. 0008 allows that only for `|>` (0004), brace expansion and `**`
(0034). The compat corpus of 0019 uses the form: nvm's bash completion once, and bash-completion in many places.

## Decision

- `&>word` is `>word 2>&1` and `&>>word` is `>>word 2>&1`, in the default mode.
- With `--posix`, after `set -o posix`, and when the base name of argv0 is `sh`, `&>` is `&` and then `>`, as in dash. The mode
  when a complete command is parsed decides (0034).
- `test a == b` and `[ a == b ]` are `=` in the default mode and an error in posix mode. POSIX leaves an unknown operator
  unspecified, so this changes no valid POSIX script.
- 0034 and 0008 name the exceptions: `&>` is one more.

## Consequences

- A script that runs a command in the background and then truncates a file with no space between (`cmd &>file`) gives a different
  result in psh. `cmd & >file` is not changed.
- Each POSIX suite case that has `&>` with the POSIX meaning runs with `--posix` (as 0034 does for brace expansion).
