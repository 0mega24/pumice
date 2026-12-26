# table

`table [-b border] [-i|-I] [-w width] [-e] | --themes`

Draws the values as a table, with the options of `psh.table` for this call.

| Option | Meaning |
|---|---|
| `-b border` | The border style, such as `rounded` or `ascii`. |
| `-i` | Adds the index column. |
| `-I` | Removes the index column. |
| `-w width` | The width in columns; a terminal gives its width. |
| `-e` | Expands nested values. |
| `--themes` | Shows the color themes. |

## Examples

```console
$ echo '[{"a":1}]' |> from json |> table -b ascii
+---+---+
| # | a |
+---+---+
| 0 | 1 |
+---+---+
```
