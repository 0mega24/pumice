# echo

`echo [-neE] [string...]`

Writes the strings with a space between them and a newline at the end; backslash escapes such as `\t` are read, as in dash.

| Option | Meaning |
|---|---|
| `-n` | No newline at the end. Only as the first argument in posix mode. |
| `-e` | Reads the escapes, also `\e` (bash; not in posix mode). |
| `-E` | Keeps each backslash as it is (bash; not in posix mode). |

## Examples

```console
$ echo hello world
hello world
```

```console
$ echo -n a; echo b
ab
```

```console
$ echo -E 'a\tb'
a\tb
```
