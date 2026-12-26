# ls

`ls [-a] [path...]`

The entries of each directory as rows: a source of data.

| Option | Meaning |
|---|---|
| `-a` | Also the names that start with a dot. |

## Examples

```console
$ touch f; ls |> get name |> to jsonl
"f"
```
