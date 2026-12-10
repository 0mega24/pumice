# Command reference

## Special built-ins

| Command | Summary |
|---|---|
| [export](export.md) | Puts variables in the environment of the commands that the shell starts. |

## POSIX built-ins

| Command | Summary |
|---|---|
| [cd](cd.md) | Changes the working directory to `dir`, or to `HOME` without one. |
| [hash](hash.md) | Remembers the path of each command `name`, or shows the remembered paths. |
| [kill](kill.md) | Sends a signal, `TERM` by default, to processes or jobs. |
| [pwd](pwd.md) | Shows the working directory. |
| [ulimit](ulimit.md) | Sets or shows a resource limit of the shell and its children; `-f` by default. |

## Bash built-ins

| Command | Summary |
|---|---|
| [bind](bind.md) | Shows the settings of the line editor in the form of readline. |
| [complete](complete.md) | Sets or shows the completion of a command in the form of bash. The form `complete [--from-help c]` writes a generated spec of the flags in the output of `c --help`. |
| [declare](declare.md) | Sets variables and their attributes, or shows them. |
| [help](help.md) | Shows the usage of each command `name`, then its summary and options. |

## Data commands

| Command | Summary |
|---|---|
| [where](where.md) | Keeps the rows whose `column` compares to `value`; numbers compare as numbers. |
| [select](select.md) | Keeps the columns given, in that order. |
| [sort-by](sort-by.md) | Sorts the rows by `column`. |
| [first](first.md) | Keeps the first `count` rows, 1 by default. |
| [last](last.md) | Keeps the last `count` rows, 1 by default. |
| [get](get.md) | The cells of `column`: a list for a list of rows, one value for one row. |
| [sql](sql.md) | Runs an SQLite statement on the rows, as the table `it`. |
| [open](open.md) | Reads a `.json`, `.jsonl`, `.ndjson`, `.csv` or `.tsv` file as values. |
| [ls](ls.md) | The entries of each directory as rows: a source of data. |
| [from ssv](from-ssv.md) | Reads text in columns separated by spaces; the first line names the columns. |
| [table](table.md) | Draws the values as a table, with the options of `psh.table` for this call. |
