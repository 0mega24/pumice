# where

`where column ==|!=|<|>|<=|>= value`

Keeps the rows whose `column` compares to `value`; numbers compare as numbers.

## Examples

```console
$ echo '[{"a":1},{"a":2}]' |> from json |> where a > 1 |> to json
[{"a":2}]
```
