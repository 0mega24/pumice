# print

`print [-rnlP] [--] [string...]`

Writes the strings with a space between them and a newline at the end, and reads backslash escapes such as `\t` as zsh does.

| Option | Meaning |
|---|---|
| `-r` | Keeps each backslash as it is. |
| `-n` | No newline at the end. |
| `-l` | Each string on a line of its own. |
| `-P` | Expands the prompt escapes, such as `%~`, first. |

## Examples

```console
$ print -l a b
a
b
```

```console
$ print -n a; print b
ab
```

```console
$ print -r 'a\tb'
a\tb
```
