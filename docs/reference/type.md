# type

`type [-aptP] name...`

Says how each `name` is read: as an alias, keyword, function, built-in or program. The options are those of bash, not in posix mode.

| Option | Meaning |
|---|---|
| `-a` | Each definition, not only the first. |
| `-t` | One word: `alias`, `keyword`, `function`, `builtin` or `file`. |
| `-p` | The path of a `name` that is a program. |
| `-P` | The path from `PATH`, also for another kind of `name`. |

## Examples

```console
$ type cd
cd is a shell builtin
```

```console
$ type -t if
keyword
```
