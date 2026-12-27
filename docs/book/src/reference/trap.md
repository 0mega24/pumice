# trap

`trap [-p] [action condition...]`

Sets the commands that run when the shell gets a signal or, for `EXIT`, exits, or shows the traps; an action of `-` resets the conditions and an empty one ignores them. A condition can start with `SIG`, except in posix mode.

| Option | Meaning |
|---|---|
| `-p` | Shows the traps of the conditions as `trap` commands; with none, of all, also the default ones (bash). |

## Examples

```console
$ trap 'echo bye' EXIT; echo hi
hi
bye
```

```console
$ trap 'echo int' INT; trap
trap -- 'echo int' INT
```
