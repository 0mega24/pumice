# hash

`hash [-dpr] [name...]`

Remembers the path of each command `name`, or shows the remembered paths.

| Option | Meaning |
|---|---|
| `-d` | Named directories, as in zsh: sets each `name=dir`, or shows them. |
| `-p` | `hash -p path name...` remembers `path` for each `name`. |
| `-r` | Forgets all paths. |

## Examples

```console
$ hash -r; hash; echo $?
0
```
