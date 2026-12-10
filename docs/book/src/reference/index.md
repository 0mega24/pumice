# Command reference

## Special built-ins

| Command | Summary |
|---|---|
| [.](dot.md) | Runs the commands of `file` in the current shell; a `file` with no `/` is searched in `PATH`. The arguments, a bash form, are the positional parameters while it runs. |
| [:](colon.md) | Expands the arguments, does nothing else and exits 0. |
| [break](break.md) | Leaves the innermost loop, or `n` loops. |
| [continue](continue.md) | Starts the next pass of the innermost loop, or of the `n`th loop out. |
| [eval](eval.md) | Joins the arguments with spaces and runs the result as commands in the current shell. |
| [exec](exec.md) | Replaces the shell with `command`; with no command, its redirections stay for the shell. |
| [exit](exit.md) | Exits the shell with status `n`, or with the status of the last command. |
| [export](export.md) | Puts variables in the environment of the commands that the shell starts. |
| [readonly](readonly.md) | Makes the variables read-only: no assignment or `unset` changes them after it. |
| [return](return.md) | Ends a function, or a file that `.` runs, with status `n` or the status of the last command. |
| [set](set.md) | Turns shell options on with `-` or off with `+`, and makes the arguments the positional parameters; with no argument, shows the variables. |
| [shift](shift.md) | Removes the first `n` positional parameters, 1 by default. |
| [times](times.md) | Shows the user and system CPU time of the shell on one line, then of its children. |
| [trap](trap.md) | Sets the commands that run when the shell gets a signal or, for `EXIT`, exits, or shows the traps; an action of `-` resets the conditions and an empty one ignores them. |
| [unset](unset.md) | Removes each variable `name`, or with `-f` each function; `name[subscript]` removes an element of an array (bash). |

## POSIX built-ins

| Command | Summary |
|---|---|
| [\[](bracket.md) | The same as `test expression`, with `]` as the last argument. |
| [alias](alias.md) | Sets each alias `name` to `value`, or shows the aliases as `name=value` lines. |
| [bg](bg.md) | Continues each job, the current one by default, in the background; it needs job control (`set -m`). |
| [cd](cd.md) | Changes the working directory to `dir`, or to `HOME` without one. |
| [command](command.md) | Runs the built-in or program `name` with no search for a function or alias, or says how `name` is read. |
| [echo](echo.md) | Writes the strings with a space between them and a newline at the end; backslash escapes such as `\t` are read, as in dash. |
| [false](false.md) | Does nothing and exits 1. |
| [fc](fc.md) | Lists commands of the history, or edits them and runs them again; only an interactive shell keeps a history. `first` and `last` are numbers, negative from the end, or the start of a command. |
| [fg](fg.md) | Continues a job, the current one by default, in the foreground and waits for it; it needs job control (`set -m`). |
| [getopts](getopts.md) | Puts the next option of the arguments, or of the positional parameters, in `name`, and its value in `OPTARG`; exits 1 after the last option. A letter in `optstring` with `:` after it takes a value; a `:` first makes errors silent. |
| [hash](hash.md) | Remembers the path of each command `name`, or shows the remembered paths. |
| [jobs](jobs.md) | Shows the state of each job, or of the jobs named. |
| [kill](kill.md) | Sends a signal, `TERM` by default, to processes or jobs. |
| [printf](printf.md) | Writes the arguments in the form of `format`, as C `printf` does, with `%b` for a string with escapes and `%q` for a quoted string (bash). The format is used again until no argument is left. |
| [pwd](pwd.md) | Shows the working directory. |
| [read](read.md) | Reads a line from standard input and splits it at `IFS` into the variables, with the rest of the line in the last one; exits 1 at the end of the input. |
| [test](test.md) | Exits 0 when `expression` is true, 1 when it is false and 2 for an error. |
| [true](true.md) | Does nothing and exits 0. |
| [type](type.md) | Says how each `name` is read: as an alias, keyword, function, built-in or program. The options are those of bash, not in posix mode. |
| [ulimit](ulimit.md) | Sets or shows a resource limit of the shell and its children; `-f` by default. |
| [umask](umask.md) | Sets the file mode creation mask to `mode`, octal or symbolic as for `chmod`, or shows it. |
| [unalias](unalias.md) | Removes each alias `name`. |
| [wait](wait.md) | Waits for each background job, or for the ones named, and exits with the status of the last one named, or 0. |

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
| [from json](from-json.md) | Reads the text as one JSON value: a list gives one row for each item. |
| [from jsonl](from-jsonl.md) | Reads one JSON value for each line that is not blank. |
| [from csv](from-csv.md) | Reads comma-separated text; the first line names the columns. |
| [from tsv](from-tsv.md) | Reads tab-separated text; the first line names the columns. |
| [to json](to-json.md) | Writes the rows as one JSON value, on one line. |
| [to jsonl](to-jsonl.md) | Writes one JSON value for each row, each on a line. |
| [to csv](to-csv.md) | Writes the rows as comma-separated text, with a line of the column names first. |
| [to tsv](to-tsv.md) | Writes the rows as tab-separated text, with a line of the column names first. |
| [to md](to-md.md) | Writes the rows as a Markdown table. |
| [find](find.md) | Keeps the rows that have a string or number cell with `text`; the table marks it. |
| [length](length.md) | Counts the rows. |
| [ps](ps.md) | The processes as rows: `pid`, `ppid`, `name`, `state`, `rss` and `cpu`. |
| [history](history.md) | The history entries as rows: `cmd`, `cwd`, `exit`, `when` and `ms`. |
| [env](env.md) | The exported variables as rows of `name` and `value`. |
