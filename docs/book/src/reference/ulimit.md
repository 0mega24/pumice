# ulimit

`ulimit [-HSacdflmnprstvw] [limit]`

Sets or shows a resource limit of the shell and its children; `-f` by default.

| Option | Meaning |
|---|---|
| `-H` | The hard limit. |
| `-S` | The soft limit. |
| `-a` | Shows all limits. |
| `-c` | Core file size, in blocks. |
| `-d` | Data segment size, in kilobytes. |
| `-f` | File size, in blocks. |
| `-l` | Locked memory, in kilobytes. |
| `-m` | Resident set size, in kilobytes. |
| `-n` | Open files. |
| `-p` | Processes. |
| `-r` | Real-time priority. |
| `-s` | Stack size, in kilobytes. |
| `-t` | CPU time, in seconds. |
| `-v` | Virtual memory, in kilobytes. |
| `-w` | File locks. |

## Examples

```console
$ ulimit -n 64; ulimit -n
64
```
