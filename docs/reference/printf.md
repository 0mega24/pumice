# printf

`printf [-v name] format [argument...]`

Writes the arguments in the form of `format`, as C `printf` does, with `%b` for a string with escapes and `%q` for a quoted string (bash). The format is used again until no argument is left.

| Option | Meaning |
|---|---|
| `-v name` | Puts the output in the variable or element `name` (bash; not in posix mode). |

## Examples

```console
$ printf '%s=%d\n' a 5 b 6
a=5
b=6
```

```console
$ printf -v x '%03d' 7; echo $x
007
```
