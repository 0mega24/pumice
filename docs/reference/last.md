# last

`last [count]`

Keeps the last `count` rows, 1 by default.

## Examples

```console
$ echo '[1,2,3]' |> from json |> last |> to jsonl
3
```
