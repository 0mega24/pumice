# get

`get column`

The cells of `column`: a list for a list of rows, one value for one row.

## Examples

```console
$ echo '[{"a":1},{"a":2}]' |> from json |> get a |> to jsonl
1
2
```
