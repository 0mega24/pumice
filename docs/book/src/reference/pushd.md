# pushd

`pushd [dir|+N|-N]`

Puts the working directory on the directory stack, makes `dir` the working directory, and shows the stack; with no operand, the two top entries change places. The zsh options `pushdsilent`, `pushdtohome`, `pushdminus` and `pushdignoredups` change what it does.

| Option | Meaning |
|---|---|
| `+N` | Rotates the stack so that entry `N` of `dirs`, counted from 0 at the left, is the working directory. |
| `-N` | The same, with `N` counted from the right. |

## Examples

```console
$ mkdir a; pushd a
~/a ~
```
