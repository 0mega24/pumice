# 0054: syntax from the trial: builtin, @ operators, ${+name}, always

Status: accepted, 2026-12-02.

## Context

The trial found four forms of a daily `.zshrc` and of `zoxide init` and `starship init` that psh did not read. Each
adds syntax or a built-in, so AGENTS.md asks for a record.

## Decision

- `builtin NAME ARGS` (bash, zsh): runs the built-in NAME, never a function or alias. No such built-in: an error and
  status 1. Off in posix mode, like the other extensions.
- `${v@X}` (bash 5): `Q` quote for reuse (`$'..'` with a control character), `E` escapes (as `echo -e`), `A` an
  assignment, `a` attributes, `U` `u` `L` case, `K` `k` keys and values of an array (`K` as one word of `key "value"`
  pairs, `k` as separate words). Any other letter is a syntax-tree node that fails when it runs, so that code in a
  branch that does not run still parses. Off in posix mode.
- `${+name}` and `${+name[key]}` (zsh): 1 when the parameter or element is set, else 0. psh has no zsh special arrays
  such as `functions`, `aliases` or `commands`: `${+functions[f]}` gives 0. The only special arrays are `FUNCNAME` and
  `BASH_SOURCE`. Off in posix mode.
- `{ list } always { list }` (zsh): the second list runs after the first, also after a failure, `return`, `break` or
  `continue`. The status is the first list's. `exit` leaves the shell with no cleanup, as zsh does. The `always`
  must be on the line of the closing `}`. Not read in posix mode.

## Left out

- `@P`: it needs the prompt escapes of bash (`\u`, `\h`, `\w`). psh has the `%` escapes of zsh only. It fails when it
  runs.
- `@A` and `@a` of a whole associative array without a key (bash gives an odd result there).
- zsh's `{ list }` without a `;` before `}`.
