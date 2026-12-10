# exec

`exec [command [argument...]]`

Replaces the shell with `command`; with no command, its redirections stay for the shell.

## Examples

```console
$ exec echo done; echo never
done
```

```console
$ exec 3>f; echo hi >&3; cat f
hi
```
