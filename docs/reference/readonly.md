# readonly

`readonly [-p] [name[=value]...]`

Makes the variables read-only: no assignment or `unset` changes them after it.

| Option | Meaning |
|---|---|
| `-p` | Shows the read-only variables as `readonly` commands. |

## Examples

```console
$ readonly A=1; readonly -p | grep A
readonly A='1'
```
