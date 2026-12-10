# ps

`ps`

The processes as rows: `pid`, `ppid`, `name`, `state`, `rss` and `cpu`.

## Examples

```console
$ ps |> where pid == $$ |> get name |> to jsonl
"psh"
```
