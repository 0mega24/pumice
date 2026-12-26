# continue

`continue [n]`

Starts the next pass of the innermost loop, or of the `n`th loop out.

## Examples

```console
$ for i in 1 2 3; do [ $i = 2 ] && continue; echo $i; done
1
3
```
