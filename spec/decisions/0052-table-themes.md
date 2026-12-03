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
- `table_match` (bold red, as grep) styles the text that the last `find` of the pipeline matched in a string or number
  cell, or in the text of a `psh.table.format` column; the rest of the cell keeps its style (0048).
- Script mode reads no `config.lua`, so it always has the defaults (0003).

## Why

- The options are the ones that a user changes most (nushell's `table.mode`, `table.index_mode`, `table.padding`), and
  each is one value, so no theme file format is needed.
- A style for each JSON type is all that the data has; date-like text needs a type that JSON does not have (0047), so it
  is not in T2.
- Not in this decision (YAGNI): theme files on disk (`psh.theme` has none), column formatters, the `table` command,
  `to md`, plugins (later parts of the epic psh-pv2).

## Formatters and the table command (T3)

Status: accepted, 2026-12-01.

- `psh.table.format(column, fn)` (data build, Lua). `psh.table { ... }` stays callable. `fn(value)` gets the cell value
  and returns the text, and an optional theme style name (for example `"table_number"`). A later call for a column
  replaces the earlier one; `psh.table.format(column, nil)` removes it. Only columns of records have formatters; a cell
  with no value (`null` or no key) is not formatted.
- A formatter runs only when a table is drawn on a terminal. JSON lines, `to csv` and the other `to` commands, and a
  `table` that writes to a file or pipe, keep the raw values. The widths and the cuts of 0047 use the formatted text.
- Each call has the time limit of a hook (0046). An error, a time-out, a result that is not a string or a style name
  that does not exist shows the raw cell, and the shell reports the first problem once for each table. The formatter
  stays on after an error.
- `table [-b border] [-i|--index] [-I|--no-index] [-w width] [-e|--expand]`: a data command that draws its input as a
  table with these options for this call only. `-b` takes the names of `psh.table`. `-w` is the width to fit; with no
  `-w` the width is that of the terminal, or no limit when the output is not a terminal. `-e` shows nested values as
  JSON text, not as `[list N items]` and `{record N fields}`. It writes the table also when its output is not a
  terminal, with no color then. Its output is text for the next stage of a pipeline. A width too small for a table is
  an error.
- `to md`: a Markdown table with no index, no color and no width cut, drawn by the code of the `markdown` border. A
  column of numbers has `---:` in the rule. A newline in a cell is `<br>` (also with the `markdown` border).
- Not in T3 (YAGNI): formatters for types, a width option in `psh.table`, other `table` options, `to html`.

## Themes by name (T4)

Status: accepted, 2026-12-02.

- `psh.table.theme(name, spec)` (data build, Lua) defines a named theme. `spec` has the keys of `psh.table { ... }`
  (`border`, `index`, `header_rule`, `padding`) and `styles`: a table of the table style names (`table_border`,
  `table_index`, `table_header`, `table_number`, `table_string`, `table_bool`, `table_nested`, `table_match`) with style text as
  `psh.theme` takes it. A wrong key or value is an error with its place, at the definition. A later definition of the
  same name replaces it. `default` is the README mockup and can not be defined.
- `psh.table { theme = "name" }` applies the options and the styles of the theme, then the other keys of the same call.
  The styles go through the path of `psh.theme`, so `NO_COLOR` turns them off. An unknown name is an error with its
  place and changes nothing.
- A plugin defines themes with the same call. In a plugin load the definition is staged, as `psh.command` is, so a
  plugin that fails leaves no theme. No theme file, no download, no binary (0015).
- `table --themes` writes the names, one on each line, sorted, `default` first. It needs no input.
- Not in T4 (YAGNI): theme files, a registry, themes for the prompt or the editor, a preview command.
