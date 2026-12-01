# 0088: the table of the README, and `from ssv` as nushell's (M6 T1)

bd: psh-fz2.3 (epic psh-fz2)

## Goal

The table on a terminal must look as the README mockup promises ("Where it's going", `docs/demo/mockup-tables.png`, made by
`table()` in `docs/demo/mockups.py`), and `from ssv` must work on the output of many tools, as nushell's does (the user's
choice). The README example then works with the real headers of `ps aux`.

```text
$ ps aux |> from ssv -m 1 |> where %CPU > 10 |> select PID COMMAND %CPU
╭───┬──────┬─────────┬──────╮
│ # │ PID  │ COMMAND │ %CPU │
├───┼──────┼─────────┼──────┤
│ 0 │ 4121 │ cargo   │ 12.4 │
│ 1 │ 3310 │ firefox │ 31.0 │
╰───┴──────┴─────────┴──────╯
```

Add a section "Table and SSV (T1)" to `spec/decisions/0047-data-values.md` first, in one `docs(spec)` commit: the table form,
its styles, the cut to the width, nested values, and the `from ssv` rules and options.

## Design

1. **Table form** (copy `table()` of `docs/demo/mockups.py`): rounded box borders (`╭ ┬ ╮ ├ ┼ ┤ ╰ ┴ ╯ │ ─`), one space of
   padding on each side, an index column `#` from 0, a header row and a rule below it, no rule between rows. Numbers and the
   index are right-aligned, other cells left-aligned. Width is in terminal columns (`text_width` of psh-editor), as now.
2. **Styles** from the theme, so `psh.theme` can change them (0010): four new names, `table_border`, `table_index`
   (both dim, as the mockup), `table_header` (bold, the hue of `operator` in the default theme), `table_number` (the hue of
   `variable` or `string`, whichever is blue in the default theme); other cells unstyled. With no color (the rule the editor
   already uses: `NO_COLOR`, `TERM=dumb`) the same table with no SGR. Script mode with a terminal on standard output gets the
   default theme (it reads no `config.lua`, 0003).
3. **Nested values** in a cell, as nushell: a list is `[list N items]`, an object `{record N fields}`; `null` is empty.
4. **Too wide:** columns that do not fit are dropped from the right, and the last shown column is `…` (one column wide), so the
   user sees that columns are missing. A cell wider than its share is cut with `…`. No wrap. The `width/2 + 1` column limit of
   D1a goes.
5. **`from ssv`, as nushell's**: header names exactly as they are (no change of case). By default a column separator is a run of
   at least 2 spaces (or a tab); `-m N` / `--minimum-spaces N` sets the run length (N >= 1). `-a` / `--aligned-columns`: column
   bounds come from where each header name starts in the header line, and each later line is cut at those positions (for
   `df -h` "Mounted on", `docker ps` names with spaces); a cell is trimmed. `-n` / `--noheaders`: the first line is data and
   columns are `column0`, `column1`, ... In all modes the last column keeps the rest of the line, and a short line gives `null`.
   Blank lines are skipped. Numbers follow the rule of 0047.
6. **Highlighting:** after `|>` (and `open` before a `|>`), a data command name shows in the `command` style, not `unknown`,
   and the comparison words of `where` show in the `operator` style, as in the mockup.
7. **README and mockup:** the example becomes `ps aux |> from ssv -m 1 |> where %CPU > 10 |> select PID COMMAND %CPU` in
   `docs/demo/mockups.py` (headers `PID`, `COMMAND`, `%CPU`) and in the README alt text; render `docs/demo/mockup-tables.png`
   again with the command in the file's docstring. Do not change other README text or other mockups.
8. **Not here:** paging, `table` options, wrap, styles per column, `sql` (D3).

Reuse `columns`, `cell`, `cell_text` and `table` in `crates/psh/src/data.rs` (change `table`, do not add a second one), the
`Style` table of psh-editor (`Style::named`) and the editor's color rule. One function for the number rule (`field`).

## Red first

One commit with rows only, each failure quoted in the report. Rows in the `data_rows` table of `crates/psh/tests/data.rs`
(through `tests/common/`, on a pty for the table): the exact table of the example above with no color (`NO_COLOR=1`), and one
row with color that checks the SGR of each of the four styles and a `psh.theme` change of one; nested values; a table cut to a
narrow width with the `…` column; a wide cell cut; `from ssv` default (2 spaces), `-m 1`, `-a` on a `df -h`-like text with
"Mounted on", `-n`, a short line, a tab; headers kept as they are. A highlight row in the module that tests highlighting.

Then one `feat(data)` commit.

Budget: 200 source lines net (Rust), 120 Rust test lines net. Over it: stop and ask with the numbers.

## Files to read

- AGENTS.md; docs/review.md; README.md "Where it's going"; `docs/demo/mockups.py`; spec/decisions/0003, 0006, 0007, 0010,
  0028, 0047, 0048
- `crates/psh/src/data.rs` (`table`, `columns`, `cell`, `from ssv`), `crates/psh-editor/src/screen.rs` (`Style`),
  `crates/psh-editor/src/menu.rs` (`push_fit`, `text_width`), `crates/psh/src/lua.rs` (`set_theme`), the highlight code in
  `crates/psh/src/assist.rs`, `crates/psh/tests/data.rs`, `tests/common/`

## Your role: one worker on dev-02

One worker, in the `tdm` space `data-table` on dev-02, branch `data-table`. Start no other agents. Commit and push the branch
at each green step; never push `main`. Do not run `bd sync` or write bd. Write your report to `~/reports/build-data-table.md`,
then stop. A question for the user goes in this terminal. No other worker runs.

## Constraints

- No new crate or feature, no flake input. No `pub` beyond `pub(crate)` in `psh`. `#[expect]` with a reason, never `#[allow]`.
- Pipes and files keep JSON lines: only a terminal gets the table.
- Plain `psh`, `psh -c`, scripts and `--posix` do not change. `make posix` stays yash-m1 4009/4009 and own all; smoosh, L2,
  L3, compat do not go down. The bench passes; the first prompt is near its limit (5.02 of 5.11 ms): the new styles must not
  add start-up work (no new Lua in the prelude).
- Mutants: zero missed in the critical modules (if the change touches one). The local run can count a mutant as caught through
  an unrelated slow test (psh-5zi): check those with only the related tests.
- Never print the environment or a secret. Never use `sudo`. Never use `pkill -f`. Scratch folders through `mktemp -d` only.
- Edit README.md only for item 7. Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the
  Makefile, `.config/` or `.github/`.
- Recordings set an empty `HOME`, so no history of the VM shows.
- Over the line budget, or a check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `data-table`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; `make bench LOWPRIO=0 && make bench-check` passes; the branch is pushed; the PR's CI is green.
- `make posix`, `make l2`, `make l3`, `make compat` once at the end, counts before and after in the report.
- The checklist (docs/v1-checklist.md): the `|>` line's Proof cell gets the T1 rows.
- Recordings (docs/review.md), with a `psh` built with `data` and an empty `HOME`: `docs/evidence/data-table.tape` with the
  README example on `ps aux`-like text (the same table as the mockup), `df -h`-like text with `-a`, a narrow terminal with the
  `…` column. Record `docs/evidence/data-commands.tape` again (its `from ssv` line needs `-m 1` now). Read each transcript end
  and last frame yourself, and compare the table with `docs/demo/mockup-tables.png`.
- The report gives red and green, the bench numbers, the differences from this brief (if any), net source and test lines.
