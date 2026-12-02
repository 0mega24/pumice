# 0100: column formatters, the table command and to md (Themes T3)

bd: psh-pv2.3, psh-pv2.4 (epic psh-pv2)

## Goal

The user wants table themes and tools, like nushell. T2 gave `psh.table { ... }` options and styles for each type
(0052). T3 adds column formatters in Lua, a `table` command that renders with options, and `to md`. T4 (psh-pv2.5)
comes after: themes as plugins.

Before you write code, add a section "Formatters and the table command (T3)" to `spec/decisions/0052-table-themes.md`
and commit it alone (`docs(spec)`).

## Design (the decisions for 0052)

1. **`psh.table.format(column, fn)`** (psh-pv2.3), in the `data` build and in interactive mode (Lua). `psh.table` stays
   callable as now (`psh.table { ... }`); make it a table with a `__call`, or keep the function and add `format` as
   the existing code allows, whichever is smaller. `fn(value)` gets the cell value (as `helper::from_json` gives it) and
   returns the text, and an optional theme style name (for example `"table_number"`). A later call for the same column
   replaces the earlier one; `psh.table.format(column, nil)` removes it.
   - The formatter runs only when the table is drawn on a terminal. JSON lines, `to csv` and the other `to` commands
     keep the raw values.
   - Each call runs with the time limit of a hook (0046), through the existing `host.limited`. An error, a time-out or
     a result that is not a string shows the raw cell, and the shell reports the error once per table (not once per
     cell). Do not turn the formatter off after errors (YAGNI), unless the hook code does that for free.
   - Widths and the cut rules of 0047 use the formatted text.
   - Rows: a size column as `1.2 MiB`, a style from the formatter, an error that shows the raw cell and one report,
     JSON to a pipe that keeps the raw value.
2. **`table`** (psh-pv2.4): a data command that draws its input as the table now, with options for this call only:
   `-b <border>` (the names of 0052), `-i` / `--index` and `-I` / `--no-index`, `-w <width>` (the width to fit,
   instead of the terminal width), `-e` / `--expand` (nested values as JSON text, instead of `[list N items]` and
   `{record N fields}`). It writes the table also when standard output is not a terminal (to a file or pipe), with no
   color in that case. That is its use: `ps aux |> from ssv |> table -b ascii > ps.txt`. Usage errors as for the other
   data commands.
3. **`to md`** (psh-pv2.4): a Markdown table (`| a | b |`, `|---|`, `|` escaped as `\|`, newlines in cells as
   `<br>`), with no index, no color, no width cut. Numbers right-aligned with `---:`. Reuse the markdown border code of
   T2, not a second writer.
4. **Highlight.** `table` is a data command name for the highlight (`is_data_command`), as the others.
5. **Checklist.** Fill the themes lines in `docs/v1-checklist.md`.

Not in T3 (YAGNI): formatters for types instead of columns, a width option in `psh.table`, `table` options that are
not above, `to html`.

## Red first

Rows in `crates/psh/tests/data.rs` (and the pty table for the formatter, which needs config): each point above, red
first. `to md` and `table -b ascii` to a pipe give exact text.

## Budget

About 220 source lines and 160 test lines, net.

## Files to read

AGENTS.md, docs/review.md, spec/decisions/0006, 0007, 0010, 0046, 0047, 0051, 0052; `crates/psh/src/data.rs` (the table
and `to` code), `crates/psh/src/lua.rs` (`host.limited`, the `psh.table` call), `crates/psh/src/prelude.lua`,
`crates/psh/src/assist.rs`, `crates/psh/tests/data.rs`.

## Your role: one worker on dev-01

One worker, in the `tdm` space `table-tools` on dev-01, branch `table-tools`. Start no other agents. Commit and push the
branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-table-tools.md`, then stop. Ask questions for the user in this terminal, one at a time. Other workers run
at the same time on other branches. Another PR (Q5) also changes `lua.rs` and `prelude.lua`: when the orchestrator says
that it merged, merge `origin/main` into your branch and resolve conflicts there.

## Constraints

- Change POSIX behavior on purpose only with a decision record (AGENTS.md). If a fix needs one, or bash and POSIX
  disagree, stop and ask the user.
- No new crate, no flake input, no new feature flag. No `pub` beyond `pub(crate)`. Use `#[expect]` with a reason, never
  `#[allow]`. Search for an existing function before you write one (`rg`).
- Other workers run on other branches at the same time. Touch only the files that your beads need. Do not reformat or
  rename code outside them.
- Mutants: zero missed in the critical modules that the diff touches (`.cargo/mutants.toml`).
- Never print the environment or a secret. Never use `sudo`. Never use `pkill -f`. Put scratch folders in `mktemp -d` only.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- If you go over the budget, stop and ask the user with the numbers. The user accepts up to +20% for fixes that a review
  finds. If a check fails twice, stop and ask the user in this terminal.

## Done when

- Each design point has its rows, red first.
- On the branch, once: `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"`
  and `nix build .#psh` pass, and the branch is pushed.
- `make posix`, `make l2`, `make l3` and `make compat` run once at the end. Counts are the same as base or higher, and
  the report gives both.
- The report gives, the red and green rows. It also gives the net source and test
  lines.
