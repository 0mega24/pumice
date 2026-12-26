# export

`export [-p] [name[=value]...]`

Puts variables in the environment of the commands that the shell starts.

| Option | Meaning |
|---|---|
| `-p` | Shows the exported variables as `export` commands. |

## Examples

```console
$ export A=1; printenv A
1
```
