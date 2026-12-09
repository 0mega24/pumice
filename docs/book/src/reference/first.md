# first

`first [count]`

Keeps the first `count` rows, 1 by default.

## Examples

```console
$ echo '[1,2,3]' |> from json |> first 2 |> to jsonl
1
2
```
