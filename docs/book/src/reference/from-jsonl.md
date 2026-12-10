# from jsonl

`from jsonl`

Reads one JSON value for each line that is not blank.

## Examples

```console
$ printf '1\n2\n' |> from jsonl |> last |> to jsonl
2
```
