# 0034: Brace expansion and `**` are on by default

Status: accepted, 2026-11-24.

## Context

0008 says an L2 or L3 feature must not change the result of a valid POSIX script. Brace expansion
(`{a,b}`, L2) and the recursive glob `**` (L2 `globstar`, L3) break that rule: `echo {a,b}` prints
`{a,b}` in POSIX and `a b` in bash and zsh, and `**` matches like `*` in POSIX. A login shell that
replaces zsh needs both on, because the scripts and the interactive habits of its users depend on them.

## Decision

- Brace expansion and `**` are on by default, as in bash and zsh. They, `&>` and `echo -e` (0035) are the only L2 or L3
  features that change the result of a valid POSIX script.
- They are off when `--posix` is given, when `set -o posix` is on, and when the base name of argv0
  is `sh`. `set +o posix` turns them on again. All other L2 and L3 features also stay off in
  this mode (0008), but they change no valid POSIX script.
- The POSIX suites run psh in its default mode, because that is the daily shell. A case that fails
  only because of brace expansion or `**` goes in `tests/posix/skip.txt` with the reason "0034", and
  must pass with `--posix`.
- The mode when a complete command is parsed decides how `((` is read: in posix mode it is two
  subshells. A `(( ))` that was read in the default mode and runs in posix mode (the same line as
  `set -o posix`, a function defined before) is the error "is off in posix mode". After
  `set +o posix` on the same line, `((` is still two subshells.
- The switch is the field `posix` of `sh.options`. B3 (brace expansion) and Z1 (`**`) read it, and
  each one has a suite case for the off state.

## Consequences

- A valid POSIX script that has `{a,b}` or `**` in a word runs differently in the default mode. A
  script that needs POSIX behavior has `#!/bin/sh` with psh as `sh`, or runs `psh --posix`.
- The brace and `**` cases of the POSIX suites need a skip line each, and a `--posix` run that proves
  them.
- `docs/v1-checklist.md` lists the off state of each feature that `--posix` turns off.
