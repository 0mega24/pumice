# 0048: The data commands

Status: accepted, 2026-12-01.

## Context

0004 gives examples such as `ps aux |> from ssv |> where cpu > 10 |> sort-by mem`. In POSIX syntax `> 10` is a
redirection. The commands that filter, pick, order and count the values of 0047, and the one that opens a data file,
need a syntax and compare rules.

## Decision

The `where` syntax:

- The user's choice: the parser reads the comparison of `where` as words, so the examples work with no quotes.
- This applies to a simple command after `|>` whose first word is the literal, unquoted word `where`. In the rest of
  that command, `<`, `>`, `<=` and `>=` are plain words, and each of them needs a value after it, as a redirection
  needs a target: input that ends after the operator is incomplete. A digit before them is part of a word, not a file
  descriptor number. The command ends as each simple command does.
- Each other redirection operator there (`>>`, `<<`, `<<-`, `<<<`, `<&`, `>&`, `<>`, `>|`, `&>`, `&>>`) is a syntax
  error. `<(...)` and `>(...)` stay process substitutions. A redirection before the word `where` is a redirection. To
  write the rows to a file, add a stage: `|> where a > 1 |> to json > f`.
- `\where`, `'where'` and `$w` do not change the syntax: after them, `>` is a redirection.
- Posix mode has no `|>` join, so it has none of this. The parser of the minimal build does the same as that of the
  `data` build: `psh-syntax` has no feature, and the minimal build runs no pipeline with `|>`.

The commands:

| Command | Result |
|---|---|
| `where <column> <op> <value>` | The rows for which the comparison holds. `<op>` is `==`, `!=`, `<`, `>`, `<=` or `>=`. One condition. |
| `select <column>...` | Each row with only those keys, in the given order. A missing key is `null`. |
| `sort-by <column> [-r]` | The rows in the order of the column; `-r` reverses it. The sort is stable. |
| `find [-s] <text>` | The rows (or plain values) where a string or number cell holds the text; ASCII case does not count unless `-s`. No regex; nested values are not searched. It does not change the rows: it only tells a table on a terminal which text to mark (`table_match`, 0052). |
| `first [count]`, `last [count]` | The first or last rows, one without a count. The result is a list, also of one row. |
| `get <column>` | The values of the column, one for each row; for an object, its value. A missing key is `null`. No paths with dots. |
| `length` | The number of elements of a list; 1 for another value. |
| `open <file>` | The values of the file, read as `from` reads its extension: `.json`, `.jsonl`, `.ndjson`, `.csv`, `.tsv`. |

- The input of each command but `open` is data: text needs `from` first. A value that is not a list is one row, and
  `where`, `select`, `sort-by`, `first` and `last` give a list.
- A row of `where`, `select` or `get` that is not an object is an error. For `sort-by` it has no column.
- An error is `<command>: <message>` with status 1; wrong operands give status 2.

Comparisons, one rule for `where` and `sort-by`:

- `<value>` is a number by the number rule of 0047. A number cell and a number value compare as numbers. All other
  pairs compare as text, byte by byte: a string as it is, another value as its JSON text.
- A missing column or a `null` cell: `!=` is true, each other operator is false.
- `sort-by` puts numbers, by value, before all other cells, by their text. `null` and missing cells come last, also
  with `-r`.

`open`:

- It is a data command after `|>`, as the others, and as the first command of a pipeline whose first join is `|>`, so
  `open x.csv |> ...` works. There the name is the word `open` as written, with quotes removed and no expansion.
- Everywhere else, also in `open x | cat`, `open` is the function, builtin or program of that name. `command open`
  reaches the program before a `|>`.
- It reads its file and no input.
- Restricted mode reads only a file that the profile lists in `paths.read`, as for an input redirection.

## Consequences

- `|> where a >out` compares with `out` and writes no file, also for a program `where` that is not found as a data
  command, such as one in the minimal build.
- A comparison of a number cell with text that is not a number compares text: `where n < x` is true for digits.
