# readarray

`readarray [-t] [-n count] [-s count] [-d delim] [-u fd] [array]`

The same as `mapfile`: puts each line of standard input in an element of `array`, `MAPFILE` by default.

| Option | Meaning |
|---|---|
| `-t` | Removes the delimiter at the end of each line. |
| `-n count` | Reads at most `count` lines, and leaves the rest of the input for the next command; 0, the default, is no limit. |
| `-s count` | Skips the first `count` lines. |
| `-d delim` | Ends a line at the first byte of `delim`, not at a newline. |
| `-u fd` | Reads from the file descriptor `fd`. |

## Examples

```console
$ readarray -d , a <<< 'x,y'; echo ${#a[@]}
2
```
