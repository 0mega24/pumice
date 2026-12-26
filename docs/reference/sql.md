# sql

`sql statement`

Runs an SQLite statement on the rows, as the table `it`.

## Examples

```console
$ echo '[{"a":1},{"a":2}]' |> from json |> sql 'select sum(a) as s from it' |> to jsonl
{"s":3}
```
