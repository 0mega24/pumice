# to csv

`to csv`

Writes the rows as comma-separated text, with a line of the column names first.

## Examples

```console
$ echo '[{"a":1,"b":"x"}]' |> from json |> to csv
a,b
1,x
```
