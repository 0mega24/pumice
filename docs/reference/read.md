# read

`read [-r] [-d delim] [-a array] name...`

Reads a line from standard input and splits it at `IFS` into the variables, with the rest of the line in the last one; exits 1 at the end of the input.

| Option | Meaning |
|---|---|
| `-r` | A backslash is text, not an escape. |
| `-d delim` | Reads up to the first byte of `delim`, not up to a newline (bash). |
| `-a array` | Puts each field in an element of `array` (bash; not in posix mode). |

## Examples

```console
$ echo 'a b c' | { read x y; echo "$y"; }
b c
```

```console
$ read -d , x <<< 'a,b'; echo $x
a
```
