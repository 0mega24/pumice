# 0051: Data commands written in Lua

Status: accepted, 2026-12-01.

## Context

0004 and 0010 promise `psh.data`: Lua sees the values of a data pipeline. The user chose the scope: data commands
written in Lua. A user can then add a stage such as `top` to `|>` without Rust.

## Decision

- API: `psh.data.command(name, fn)`, in the `data` build only. In the minimal build, `psh.data` is `nil`. In
  `config.lua` a call registers at once, as `psh.command` does. While a plugin loads, it is staged, as `psh.command` is,
  so a plugin that fails leaves no command; the name check runs at the call, inside the plugin. The name of a built-in data command (`from`, `where`, `sql` and the others) is an error.
- Where: only in interactive mode, because Lua runs only there (0003). After `|>`, a command whose first word is the
  name of a Lua data command is a data stage, as a built-in one is. The names live on `Shell`, next to `commands`. In
  script mode and `--agent` there are no such names, so the word runs as a normal command.
- Call: `fn(rows, args)`. `rows` is the input converted with `helper::from_json` (a list is an array of records, JSON
  `null` is `nil`); with no input it is an empty table. `args` is the list of operand strings.
- Result: the return value is converted with `helper::to_json`. `nil` is no rows (an empty list). A Lua error, or a
  value that cannot be JSON (a function, deep nesting), is the error of a data command (0048): `<name>: <message>`,
  status 1, no values to the next stage. A value that is not a list (or `nil`) is an error too: `<name>: a list expected`. The items
  of the list can be any value, as for `get`.
- Column order: a Lua table has no key order. In each output record, the keys that the input columns have come first, in
  the input order; the other keys follow, sorted by name. So rows that come back with changed values show the same columns.
- Highlight: the name of a Lua data command after `|>` is a data command for the highlight.
- `to csv` and `to tsv` escape DEL, C1 and C0 controls on a terminal, as the table and the terminal JSON do (0047), and
  keep the bytes for a pipe or a file.

## Why

- Reusing the two JSON converters of `psh.spawn` keeps one rule for values between Lua and the shell.
- A table has no key order; a fixed rule gives the same columns on each run.
- Not in this decision (YAGNI): `psh.data.from` and `psh.data.to`, a time limit for the function, streaming, data commands
  from plugins other than through the staged path.
