# timings

`timings [--json | --reset]`

Shows how long the start of the shell, each plugin, each hook and each prompt segment took; only in an interactive shell, and not in restricted mode.

| Option | Meaning |
|---|---|
| `--json` | The same times as JSON. |
| `--reset` | Forgets the times of the hooks and segments. |

## Examples

```console
$ timings 2>/dev/null || echo 'only in an interactive shell'
only in an interactive shell
```
