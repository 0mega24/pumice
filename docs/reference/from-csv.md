# from csv

`from csv`

Reads comma-separated text; the first line names the columns.

## Examples

```console
$ printf 'a,b\n1,2\n' |> from csv |> to jsonl
{"a":1,"b":2}
```
