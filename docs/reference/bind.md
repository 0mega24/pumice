# bind

`bind [-vV]`

Shows the settings of the line editor in the form of readline.

| Option | Meaning |
|---|---|
| `-v` | Each setting as a `set` line that readline reads. |
| `-V` | Each setting with its value in words. |

## Examples

```console
$ bind -v | head -1
set completion-ignore-case off
```
