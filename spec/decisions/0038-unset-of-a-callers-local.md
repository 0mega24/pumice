# 0038: `unset` of a local of a caller

Status: accepted, 2026-11-26.

## Context

`unset` of a variable that a caller of the function made local can do two things. dash and psh before this record keep the local with no
value, so a later assignment ends with the caller's function. bash removes that local: the variable that it hid is seen again, and a later
assignment goes there. yash does the same. bash-completion 2.16 returns every value to its caller this way (`_comp_upvars`,
`_comp_unlocal`), so without it no completion gives words (0019). POSIX has no `local`.

## Decision

- Outside posix mode, `unset` of a local of a caller removes that local, as bash does with `localvar_unset` off.
- In the function that declared the local, `unset` keeps it local with no value.
- The assignments before a function or a regular built-in (`x=1 f`) are a scope of their own between the caller and the command.
  `unset` in a function that the command calls removes that scope, and the caller's variable is seen again, as in bash. The scope is
  no function: `local`, `declare` and `FUNCNAME` do not see it. A special built-in has no such scope: its assignments stay (XCU
  2.9.1.1).
- `local` of a variable that such a scope holds (`x=t local x`) makes the local in the function, with the value and the export of the
  assignment. The scope then puts nothing back, as in bash.
- The place of `getopts` goes with a caller's local `OPTIND` that `unset` removes.
- In posix mode nothing changes: the local stays.
- Only the `unset` built-in does this. `getopts`, which clears `OPTARG`, and Lua keep the local.
- `localvar_unset` stays a fixed name of `shopt`, off (0037).

## Consequences

- A script that has `local` and unsets a caller's local runs as in bash and yash, not as in dash.
