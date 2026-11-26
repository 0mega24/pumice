# 0037: `;;&`, the call stack variables and the fixed names of `shopt`

Status: accepted, 2026-11-24. `lastpipe` and `shopt -o` added 2026-11-26.

## Context

bash-completion 2.16 does not parse in psh (`;;&`) and uses `FUNCNAME`, `BASH_SOURCE`, `printf -v`, `printf %q` and `shopt` names that psh
does not have (0019). Some of these names turn on behavior that psh does not have.

## Decision

- `case` items can end with `;;&` outside posix mode: the next items are tested too. In POSIX this text is a syntax error, so no valid
  script changes.
- `FUNCNAME` and `BASH_SOURCE` are computed from the call stack when they are read. They are not stored, not exported and not
  in posix mode. An assignment to them has no effect, as in bash for `FUNCNAME`.
- `shopt` has the names that psh can do (`dotglob`, `extglob`, `failglob`, `globstar`, `lastpipe`, `nocaseglob`, `nocasematch`,
  `nullglob`) and names with a fixed value: `progcomp` on; `cdable_vars`, `hostcomplete`, `localvar_unset`, `no_empty_cmd_completion`
  off. A change of a fixed name to its own value succeeds. A change to the other value is an error that says so: a script must not believe that it has an
  effect.
- With `lastpipe` on and job control off (`set +m`), the shell runs the last command of a pipeline itself, as bash does, with the pipe
  as descriptor 0. It is off at the start. In posix mode it has no effect (bash keeps it there): every command of a pipeline runs in a
  child, as 0022 says.
- `shopt -o` reads and sets the options that `set -o` lists, in the output form of bash. An unknown name gives status 1 also with `-s`
  and `-u` (bash 5.3 writes the error and gives 0). A name that `set -o` lists and psh does not have is off, and `-so` of it fails.

## Consequences

- A script can ask for each name without an error, and the answer is true.
- A name that psh starts to support moves from the fixed list to the options; scripts do not change.
