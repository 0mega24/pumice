# jobs

`jobs [-l|-p] [job...]`

Shows the state of each job, or of the jobs named.

| Option | Meaning |
|---|---|
| `-l` | Also the process ID. |
| `-p` | Only the process ID of each job. |

## Examples

```console
$ true & wait $!; jobs
[1] + Done                       true
```
