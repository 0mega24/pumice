# unalias

`unalias [-a] name...`

Removes each alias `name`.

| Option | Meaning |
|---|---|
| `-a` | Removes all aliases. |

## Examples

```console
$ alias x=y; unalias x; alias x 2>/dev/null || echo gone
gone
```
