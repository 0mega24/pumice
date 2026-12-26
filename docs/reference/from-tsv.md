# from tsv

`from tsv`

Reads tab-separated text; the first line names the columns.

## Examples

```console
$ printf 'a\tb\n1\t2\n' |> from tsv |> to jsonl
{"a":1,"b":2}
```
