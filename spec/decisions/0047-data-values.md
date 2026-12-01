# 0047: The values of the `|>` pipeline

Status: accepted, 2026-12-01.

## Context

0004 gives `|>` and says that values move in memory between data stages. It does not say what a value is, how the
stages run beside byte commands, or what the parser does in a build with no data commands.

## Decision

Value model:

- A value is a `serde_json::Value`. A table is an array of objects. A list is an array.
- The `data` feature of `psh` turns on `serde_json/preserve_order`, so an object keeps the order of its keys. Table
  columns and JSON output have the order of the input. The feature compiles the crate `indexmap` and the crates that it
  needs, in the `data` build only.
- The code writes the keys of its own JSON (errors, traces, history, IPC) in alphabetical order, so both builds write
  the same bytes.
- This is enough up to SQL and Lua: the data commands work on objects, SQL maps each row to an object, and Lua gets the
  same values as tables. No typed value of our own is necessary.
- A typed value is worth its cost when a command needs a type that JSON does not have (a date, a size, a duration, an
  exact integer over 64 bits: such a number becomes a float), or when copies of large tables show in a profile.

How stages run:

- A data stage is a command after `|>` whose first word expands to the name of a data command. It runs in the shell
  process as a builtin, so its assignments, redirections, trace and restricted policy are those of a builtin. A
  redirection of its standard input replaces what the stage before gave. Another command after `|>` runs as in a byte
  pipeline.
- The shell expands the first word of each command after `|>` before the first stage starts, one time. An assignment
  that this expansion makes stays in the shell, and an error of it ends the whole pipeline.
- The other commands run as in a byte pipeline. When a data stage follows them, the shell reads their output to its end
  first. Stages do not stream: `tail -f log |> from jsonl` gives nothing until `tail` ends.
- A command after a data stage reads, from a file with no name, JSON lines, or the text of a `to` command.
- The status of the pipeline is that of its last stage; `pipefail` and `set -e` act as for a byte pipeline. A data
  command that fails writes `from json: <message>` (the command and its format) as an error of the shell, has status 1,
  and gives no values to the next stage.

Output of the last data stage:

- A terminal: a table, cut to the terminal width. The columns are the keys in the order of their first appearance.
  Values that are not objects are in one column, `value`. Control characters are shown as escapes, so data can not
  drive the terminal.
- A pipe or a file: one JSON value per line, one line for each element of an array.
- `to json` writes one JSON document, indented on a terminal. `to jsonl` always writes JSON lines.

Syntax:

- `|>` is one operator in both builds. In posix mode it is `|` and then `>`, the POSIX meaning: `a |> b` writes the
  file `b`.
- The tree has one pipeline type, with the kind of each join.

Minimal build:

- A pipeline with `|>` runs no command: `structured pipelines need a psh built with data`, status 2. This changes 0004,
  where such a build has no `|>` token: a script for the `data` build must fail, not create files.

## Consequences

- Data of any size is in memory, as text and as values.
- The commands before a data stage are not one job: job control acts on them as on a command substitution.
- CSV, SSV and TSV need their own readers and writers on the same values.
