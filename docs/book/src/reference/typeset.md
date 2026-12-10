# typeset

`typeset [-aAfFgiprx] [name[=value]...]`

The same as `declare`: sets variables and their attributes, or shows them.

| Option | Meaning |
|---|---|
| `-a` | An indexed array. |
| `-A` | An associative array. |
| `-f` | Shows functions with their bodies. |
| `-F` | Shows the names of functions. |
| `-g` | A global variable in a function. |
| `-i` | An integer: each value is an arithmetic expression. |
| `-p` | Shows the variables as `declare` commands. |
| `-r` | Read-only. |
| `-x` | Exported. |

## Examples

```console
$ typeset -i n=7*6; echo $n
42
```
