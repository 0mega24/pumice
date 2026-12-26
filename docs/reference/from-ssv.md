# from ssv

`from ssv [-m count] [-a] [-n]`

Reads text in columns separated by spaces; the first line names the columns.

| Option | Meaning |
|---|---|
| `-m count` | The spaces between two columns, 2 by default. |
| `-a` | Cuts the columns at the positions of the header. |
| `-n` | No header line: the columns are `column0`, `column1` and so on. |

## Examples

```console
$ printf 'a  b\n1  2\n' |> from ssv |> to jsonl
{"a":1,"b":2}
```
