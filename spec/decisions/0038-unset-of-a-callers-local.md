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
- In posix mode nothing changes: the local stays.
- Only the `unset` built-in does this. `getopts`, which clears `OPTARG`, and Lua keep the local.
- `localvar_unset` stays a fixed name of `shopt`, off (0037).

## Consequences

- A script that has `local` and unsets a caller's local runs as in bash and yash, not as in dash.
