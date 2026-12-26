# from json

`from json`

Reads the text as one JSON value: a list gives one row for each item.

## Examples

```console
$ echo '[{"a":1}]' |> from json |> to jsonl
{"a":1}
```
