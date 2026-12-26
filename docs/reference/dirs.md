# dirs

`dirs [-clpv]`

Shows the directory stack: the working directory first, then the directories that `pushd` saved, with `~` for `HOME`.

| Option | Meaning |
|---|---|
| `-c` | Clears the stack. |
| `-l` | Writes `HOME` in full, not as `~`. |
| `-p` | One entry on each line. |
| `-v` | One entry on each line, after its number. |

## Examples

```console
$ mkdir a; pushd a >/dev/null; dirs
~/a ~
```

```console
$ mkdir a; pushd a >/dev/null; dirs -v
 0  ~/a
 1  ~
```
