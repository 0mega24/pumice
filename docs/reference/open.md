# open

`open file`

Reads a `.json`, `.jsonl`, `.ndjson`, `.csv` or `.tsv` file as values.

## Examples

```console
$ echo '[{"a":1}]' > x.json; open x.json |> to jsonl
{"a":1}
```
