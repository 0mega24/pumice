# 0097: table theme options and cell styles (Themes T2)

bd: psh-pv2.1, psh-pv2.2 (epic psh-pv2)

## Goal

The user wants table themes and tools, like nushell. T2 is the first part: table options in Lua and a style for each type
of cell. Later parts: T3 column formatters, the `table` command and `to md` (psh-pv2.3, pv2.4), and T4 themes as plugins
(psh-pv2.5).

Before you write code, write decision record `spec/decisions/0052-table-themes.md` and commit it alone (`docs(spec)`). It
records the options, the defaults and the style names, and why. It changes the "Table and SSV (T1)" section of 0047 only
by adding to it.

## Design (the decisions for 0052)

1. **`psh.table { ... }`** in `config.lua`, in the `data` build (in the minimal build, `psh.table` is `nil`). Each call
   changes the keys that it names, as `psh.theme` does. Keys:
   - `border`: `"rounded"` (the default, the README mockup), `"light"` (square corners), `"heavy"`, `"ascii"`
     (`+ - |`), `"markdown"` (`| a | b |` with a `|---|` rule, no top or bottom line) or `"none"` (columns apart by
     the padding only).
   - `index`: `true` (default) or `false`, to show the `#` column.
   - `header_rule`: `true` (default) or `false`.
   - `padding`: the spaces on each side of a cell, 0 to 4, default 1.
   A wrong key or value is an error of the call with its place, as other `psh.*` calls give (0010).
2. **Width.** The rules for too wide a table (0047) stay. They use the width of the chosen border and padding.
3. **Styles for each type** (psh-pv2.2): new theme names `table_string`, `table_bool` and `table_nested` (the
   `[list N items]` and `{record N fields}` text), next to `table_number`. Defaults: `table_string` no style, `table_bool`
   the color of `table_number`, `table_nested` dim. `null` stays an empty cell, so it needs no style. Date-like text is not
   in T2 (it needs a type that JSON does not have, 0047). `psh.theme` sets them, and `NO_COLOR` turns them off, as now.
4. **Script mode** reads no `config.lua`, so it always has the defaults (0003).
5. **Checklist.** Add or fill the themes line in `docs/v1-checklist.md`.

Not in T2 (YAGNI): theme files on disk (the bead says "theme files load like psh.theme": `psh.theme` has no files today,
so skip this), formatters, the `table` command, `to md`, plugins.

## Red first

Rows in the existing table tests (the T1 rows in `data.rs` tests or `tests/data.rs`, and a pty row with config):

- Each border on a small table, with exact output. `index = false`. `header_rule = false`. `padding = 0` and `2`.
- A table that is too wide with `border = "ascii"` and `padding = 2`: the cut rules still hold.
- A bool cell and a nested cell with their styles. `NO_COLOR`.
- A wrong key and a wrong value give errors with their place.

## Budget

About 220 source lines and 150 test lines, net.

## Files to read

AGENTS.md, docs/review.md, spec/decisions/0003, 0006, 0007, 0010, 0047 (section "Table and SSV (T1)"), 0051;
`crates/psh/src/data.rs` (the table code), `crates/psh-editor/src/screen.rs` (the style names), `crates/psh/src/lua.rs`
(`psh.theme`), `crates/psh/src/prelude.lua`, `docs/demo/mockups.py` (`table()`).

## Your role: one worker on dev-02

One worker, in the `tdm` space `table-themes` on dev-02, branch `table-themes`. Start no other agents. Commit and push the branch at each
green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-table-themes.md`, then stop. Ask questions for the user in this terminal, one at a time. Other workers run at the
same time on other branches (the gate lock makes the gates take turns).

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
