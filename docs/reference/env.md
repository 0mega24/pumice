# env

`env`

The exported variables as rows of `name` and `value`.

## Examples

```console
$ export PSH_DOC_A=1; env |> where name == PSH_DOC_A |> get value |> to jsonl
"1"
```
