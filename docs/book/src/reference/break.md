# break

`break [n]`

Leaves the innermost loop, or `n` loops.

## Examples

```console
$ for i in 1 2 3; do [ $i = 2 ] && break; echo $i; done
1
```
