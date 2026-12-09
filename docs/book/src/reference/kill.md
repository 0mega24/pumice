# kill

`kill [-ls] [signal] [pid|job]...`

Sends a signal, `TERM` by default, to processes or jobs.

| Option | Meaning |
|---|---|
| `-l` | Names the signals, or the signal of each exit status. |
| `-s` | The signal to send, by name. |

## Examples

```console
$ kill -l 9
KILL
```
