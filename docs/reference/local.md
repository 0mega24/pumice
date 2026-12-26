# local

`local [-aAfFgiprx] [name[=value]...]`

Sets variables that only the function and the functions that it calls see, with the options of `declare`; only in a function.

| Option | Meaning |
|---|---|
| `-a` | An indexed array. |
| `-A` | An associative array. |
| `-f` | Shows functions with their bodies. |
| `-F` | Shows the names of functions. |
| `-g` | A global variable, as with `declare -g`. |
| `-i` | An integer: each value is an arithmetic expression. |
| `-p` | Shows the local variables as `declare` commands. |
| `-r` | Read-only. |
| `-x` | Exported. |

## Examples

```console
$ f() { local x=1; echo $x; }; x=0; f; echo $x
1
0
```
