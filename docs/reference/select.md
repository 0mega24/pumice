# select

`select column...`

Keeps the columns given, in that order.

## Examples

```console
$ echo '[{"a":1,"b":2}]' |> from json |> select b |> to json
[{"b":2}]
```
