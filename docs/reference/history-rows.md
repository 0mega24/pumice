# history

`history`

The history entries as rows: `cmd`, `cwd`, `exit`, `when` and `ms`.

## Examples

```console
$ mkdir pumice; echo '{"cmd":"make test","cwd":"/src","exit":0,"t":1000,"dur_ms":5}' > pumice/history; XDG_DATA_HOME=$PWD history |> to jsonl
{"cmd":"make test","cwd":"/src","exit":0,"when":1,"ms":5}
```
