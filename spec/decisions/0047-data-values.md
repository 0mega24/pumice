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

## CSV, SSV and TSV

Dependency:

- The crate `csv` reads and writes CSV. RFC 4180 quoting, quoted newlines and a header are easy to get wrong in a
  reader of our own. TSV and SSV have no quoting, and `psh` reads and writes them itself. The crate is optional and
  only in the `data` feature.
- It adds three crates to the `data` build: `csv`, `csv-core` and `ryu` (`cargo tree -e normal -p psh --features data`).
  Their other dependencies are in that build already. The minimal build does not change.

Readers:

- `from csv`: the first record is the header; each other record is one object, with the keys in header order. A record
  with fewer fields than the header gives `null` for the missing ones. More fields is an error with the line of the
  record. An empty header name becomes `column<N>`, where N is the column from 1. A repeated name gets `_<N>`, more than
  one time when that name is also taken, so no column is lost. Empty lines are skipped. A quote that is open at the end
  of the input is an error with the line of the quote.
- `from tsv` has the header, record and name rules of `from csv`, but no quoting: a quote is text. Each line is one
  record and a tab ends a field; a CR before the newline is dropped. `\t`, `\n`, `\r` and `\\` in a field, also in
  the header, are a tab, a newline, a CR and a backslash; another backslash stays. An empty line is a record with one
  empty field, so a table of one column keeps its empty rows.
- `from ssv`, for text in columns as `ps aux` writes: the first line is the header, split on runs of ASCII white space.
  Each other line is split at most (header count - 1) times, so the last column keeps its spaces. White space at the
  ends of a line is dropped, blank lines are skipped, and the header names follow the CSV rule. There are no options.
- The input is UTF-8. A field that is not is an error with its line.

Numbers, one rule for the three readers:

- A whole decimal integer (digits, with or without `-`) that fits `i64` is an integer.
- An integer with a leading zero (`007`, `-01`; not `0`) is a string, and so is one that does not fit `i64`: codes and
  long identifiers keep all of their digits.
- Another field in plain decimal or exponent form that is a finite `f64` is a float.
- All other fields are strings: also the empty field, `NaN`, `0x10`, `1_000`, a number with a leading `+` and a number
  with white space around it.

Writers:

- `to csv` and `to tsv`: the header has the keys of all objects in the order of their first appearance, and the column
  `value` for what is not an object, as the table has. No keys and no values give no output.
- A missing key and `null` are an empty field. A string is written as it is. A number or a boolean is its JSON text, an
  array or an object its compact JSON text.
- `to csv` quotes a field when RFC 4180 needs it. `to tsv` quotes nothing and writes a tab, a newline, a CR and a
  backslash in a field as `\t`, `\n`, `\r` and `\\`.
- `to tsv |> from tsv` gives each key and each text as it was. Types are not kept: `null` comes back as an empty string,
  a text that the number rule takes as a number, and a nested value as its JSON text. An empty key comes back as
  `column<N>`.
- Lines end with a newline.

## Consequences

- Data of any size is in memory, as text and as values.
- The commands before a data stage are not one job: job control acts on them as on a command substitution.
- CSV, SSV and TSV are text: a reader finds the types again from the text.
