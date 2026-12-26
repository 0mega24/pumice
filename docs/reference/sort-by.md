# sort-by

`sort-by column [-r]`

Sorts the rows by `column`.

| Option | Meaning |
|---|---|
| `-r` | Reverse order. |

## Examples

```console
$ echo '[{"a":1},{"a":2}]' |> from json |> sort-by a -r |> to jsonl
{"a":2}
{"a":1}
```
