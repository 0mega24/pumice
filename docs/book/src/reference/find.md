# find

`find [-s] text`

Keeps the rows that have a string or number cell with `text`; the table marks it.

| Option | Meaning |
|---|---|
| `-s` | Matches the case of `text`. |

## Examples

```console
$ echo '[{"a":"xy"},{"a":"z"}]' |> from json |> find x |> to jsonl
{"a":"xy"}
```
