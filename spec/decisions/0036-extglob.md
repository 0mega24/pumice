# 0036: Extended patterns are read in every mode but posix

Status: accepted, 2026-11-24.

## Context

bash has the extended patterns `?(a|b)`, `*(a|b)`, `+(a|b)`, `@(a|b)` and `!(a|b)`. `shopt -s extglob` turns them on, and bash
reads the words of later commands differently after it: a file that sets the option and uses a pattern on one line does not parse.
In `[[ a == @(b|c) ]]` they are always on. bash-completion 2.16 needs them (0019). Z1 gives `*(.)` the meaning of a zsh glob
qualifier.

## Decision

- Outside posix mode the parser reads `X(...)`, with X one of `? * + @ !`, as a part of the word, with the option on or off. In
  POSIX this text is a syntax error, so no valid POSIX script changes. At the start of a command `!(` is `!` and a
  subshell, and an empty `X()` is the name of a function definition.
- The option `extglob` (off at the start, as in bash) decides what the pattern means when it is used: with the option it is an
  extended pattern, and a `*(...)` or `?(...)` at the end of a glob is not a zsh qualifier. Without the option its
  characters are the plain pattern characters of now, and Z1 qualifiers work. In `[[ ]]` the right side of `==`, `=` and `!=` is always an
  extended pattern. bash gives a syntax error for the form without the option; psh does not.
- In posix mode (`--posix`, `set -o posix`, run as `sh`) the parser does not read the form, and the option has no effect (0034).

## Consequences

- A script can set the option and use a pattern on the same line or in a function body.
- `!(a)` at the start of a command is not a pattern, also with the option on.
