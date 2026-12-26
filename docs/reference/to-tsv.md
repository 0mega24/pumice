# to tsv

`to tsv`

Writes the rows as tab-separated text, with a line of the column names first.

## Examples

```console
$ echo '[{"a":1,"b":"x"}]' |> from json |> to tsv
a	b
1	x
```
