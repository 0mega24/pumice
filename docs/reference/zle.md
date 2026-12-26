# zle

`zle -U [--] text`

Types `text` at the next prompt as keys, so an arrow moves and a new line runs the line. A program that read your keys can give them back this way. It works in an interactive shell only.

| Option | Meaning |
|---|---|
| `-U` | Takes `text` as typed keys. It is the only option of `zle`. |

## Examples

```console
$ zle -U x 2>/dev/null || echo no prompt
no prompt
```
