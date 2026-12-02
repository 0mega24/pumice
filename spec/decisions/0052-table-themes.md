# 0052: Table options and cell styles (themes T2)

Status: accepted, 2026-12-01.

## Context

The user wants table themes and tools, as nushell has. 0047 ("Table and SSV (T1)") fixes one look of the table. T2 lets
`config.lua` change that look and gives each type of cell a style. This record only adds to the T1 section of 0047: its
rules for width and cut stay, with the widths of the chosen border and padding.

## Decision

`psh.table { ... }`, in `config.lua`, in the `data` build only (in the minimal build `psh.table` is `nil`). Each call
changes the keys that it names, as `psh.theme` does (0010). A call that has a wrong key or value changes nothing and is a
Lua error with its place, as other `psh.*` calls give.

| Key | Values | Default |
|---|---|---|
| `border` | `"rounded"`, `"light"` (square corners), `"heavy"`, `"ascii"` (`+ - \|`), `"markdown"`, `"none"` | `"rounded"` |
| `index` | `true`, `false`: show the `#` column | `true` |
| `header_rule` | `true`, `false`: the rule below the header | `true` |
| `padding` | the spaces on each side of a cell, 0 to 4 | `1` |

- `markdown`: `| a | b |` rows, a `|---|---|` rule below the header, no top and no bottom line. The rule is part of
  the format, so `header_rule` has no effect on it.
- `none`: no border characters and no rule lines, the padding apart the columns. `header_rule` has no effect.
- `markdown` writes `|` in a cell or a name as `\|`, so a value keeps its column.
- No columns to show (`index = false` and no keys, as `[{}]`): no table and no output, as for a value that is no row
  (0047).
- Width: the rules of 0047 for a table that is too wide stay. They count the width of the border characters and the
  padding. The minimum of 8 holds for every border: a column that cannot have it is dropped, never cut below it. The index column is never cut; with `index = false` no column is "the index", and the column `…` can stand
  alone.
- New theme names, next to `table_number`: `table_string` (no style), `table_bool` (the color of `table_number`) and
  `table_nested` (dim; the `[list N items]` and `{record N fields}` text). `null` is an empty cell and has no style.
  `psh.theme` sets them, and `NO_COLOR` turns them off, as for the other table styles.
- Script mode reads no `config.lua`, so it always has the defaults (0003).

## Why

- The options are the ones that a user changes most (nushell's `table.mode`, `table.index_mode`, `table.padding`), and
  each is one value, so no theme file format is needed.
- A style for each JSON type is all that the data has; date-like text needs a type that JSON does not have (0047), so it
  is not in T2.
- Not in this decision (YAGNI): theme files on disk (`psh.theme` has none), column formatters, the `table` command,
  `to md`, plugins (later parts of the epic psh-pv2).
