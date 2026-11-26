# 0039: Float numbers in arithmetic, as zsh has them

Status: accepted, 2026-11-26.

## Context

The user's `.zshrc` has a `timer` function: `local start=$EPOCHREALTIME; "$@"; printf "Runtime: %.6f seconds\n" $(( EPOCHREALTIME - start ))`.
zsh has float numbers in arithmetic; bash has none and gives a syntax error for `1.5`; POSIX arithmetic is integer only (XCU 2.6.4).

## Decision

- Outside posix mode, arithmetic (`$(( ))`, `(( ))`, `let`, the subscripts of arrays) reads a number with a `.` or an exponent (`1.5`, `1.`,
  `2e3`) as a float, as zsh does. An operation with a float operand gives a float; integers stay integers (`10/4` is 2, `10/4.` is 2.5).
  A float prints as zsh prints it (`2.5`, `3.`, `0.33333333333333331`). The operators and their errors follow zsh; compare each one.
- A variable that holds float text (`x=1.5`) is a float in arithmetic.
- In posix mode a `.` in arithmetic stays an error, as now.
- `EPOCHREALTIME` (seconds with 6 decimals) and `EPOCHSECONDS` are computed when read, as `FUNCNAME` is (0037); not in posix mode.
  zsh needs `zmodload zsh/datetime` for them; psh has them at once.
- `printf` gets `%f`, `%e`, `%g` (and `%F`, `%E`, `%G`) with width, precision and flags, in every mode (POSIX leaves them to the implementation;
  dash, bash and zsh have them).

## Consequences

- The user's `timer` runs unmodified. Integer arithmetic does not get slower: an expression with no float stays on the integer path.
- A bash script that relies on `1.5` being an error behaves differently outside posix mode.
