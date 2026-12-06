# 0085: the `|>` core, JSON in and out (M6 D1a)

bd: psh-fz2.2 (epic psh-fz2)

## Goal

The first slice of structured data (0004): `|>` passes values in memory between data stages, and `from json`, `from jsonl`,
`to json` and `to jsonl` read and write them. The last data stage writes a table on a terminal and JSON lines to a pipe or a
file. The roadmap row D1 is split: D1a (this brief) and D1b (CSV, SSV, TSV: `from csv`, `from ssv`, `to csv`, `to tsv`, and
the CSV crate decision).

```sh
cat log.json |> from jsonl |> to json > all.json
echo '[{"a":1},{"a":2}]' |> from json            # a table on a terminal
psh -c 'echo "{\"a\":1}" |> from jsonl' | cat     # JSON lines into a pipe
```

Write decision record `spec/decisions/0047-data-values.md` first, in one `docs(spec)` commit: the value model, how stages run,
the output rule, the syntax and the minimal build. (0047 is the number the roadmap gives D1.)

## Design

1. **Feature.** Cargo feature `data` in `crates/psh`, off by default. D1a adds no crate: values are `serde_json::Value` (a
   table is an array of objects), which psh already has. Say in 0047 why this is enough for D1 to D4 (SQL in D3 maps rows to
   objects), and what would make a typed value worth it later.
2. **Syntax (psh-syntax, lossless, 0009).** `|>` is a new operator token when the parser is not in `posix` mode; with
   `posix` it stays `|` then `>` (the POSIX meaning: `a |> b` writes to file `b`). The tree records, for each join of a pipeline,
   whether it is `|` or `|>` (do not add a second pipeline type). Incomplete input after `|>` asks for more, as after `|`.
3. **Run.** The commands before the first `|>` run as now and their output is collected (a byte pipe read by the shell). A
   data stage runs in the shell process. After `|>`, a name is looked up in the data commands first, then as usual (0004); a
   normal command after `|>` gets JSON lines on its standard input. `|` after a data stage gives JSON lines (or the text of a
   `to` command) to the next byte command. The status of the pipeline is that of its last stage; a data command error is
   `psh: <command>: <message>` and status 1, with `set -e` and `pipefail` as for other commands.
4. **Output of the last data stage.** A terminal (`isatty` on its standard output): a table, columns from the keys in order of
   first appearance, cut to the terminal width; scalars and non-object values in one column. A pipe or a file: one JSON value per
   line. `to json` gives one JSON document (pretty when the output is a terminal), `to jsonl` JSON lines in all cases.
5. **Minimal build.** With no `data` feature the parser still sees `|>` (not in posix mode), and running it gives
   `psh: structured pipelines need a psh built with data` and status 2 (the text of 0004). `--posix` keeps the POSIX meaning in
   both builds.
6. **Checks of the data build.** The user approved a CI job for the `data` build in the M6 plan (for D3). Bring the part that
   D1a needs forward: in the Makefile, `clippy` also runs with `--features data`, and `test` also runs the data test binary
   with `--features data`. Do not edit `.github/`: CI runs `make check`. Data tests go in a new `crates/psh/tests/data.rs`
   (`#![cfg(feature = "data")]`); the minimal-build row goes in the existing `cli.rs` table, `cfg(not(feature = "data"))`.
7. **Not here:** CSV, SSV and TSV (D1b); `where`, `select`, `sort-by` and the other data commands (D2); `sql` (D3); `psh.data`
   (D4); the Nix `psh-full` package (M7).

## Red first

One commit with rows only, each failure quoted in the report. A table in `crates/psh/tests/data.rs` through the helpers in
`tests/common/`: `from json` and `from jsonl` to JSON lines in a pipe; `to json` and `to jsonl`; a table on a pty (columns,
missing keys, a scalar list, width cut); a byte command after a data stage; a normal command after `|>`; bad JSON gives the error
and status 1; `set -e` and `pipefail`; `psh -c` (script mode works). Rows in psh-syntax for the token, the join kinds, posix mode
and incomplete input (the module's `tests.rs` table). The row in `cli.rs`: the minimal build's error, and `--posix` writes file
`b`.

Then one `feat(data)` commit.

Budget: 300 source lines net (Rust), 160 Rust test lines net. Over it: stop and ask with the numbers.

## Files to read

- AGENTS.md; docs/review.md; docs/roadmap.md "M6 slices"; spec/decisions/0004, 0006, 0007, 0009, 0012, 0019, 0028
- `crates/psh-syntax/src/parse/lexer.rs` (the operator table), `tree.rs` (`Pipeline`), `parse.rs`, `lib.rs` (`posix`)
- `crates/psh/src/exec.rs` (`run_pipeline`, `run_children`), `builtin.rs` (the lookup), `crates/psh/Cargo.toml`, the Makefile
  (`clippy`, `test`), `crates/psh/tests/common/`, `crates/psh/tests/cli.rs`

## Your role: one worker on dev-02

One worker, in the `tdm` space `data-core` on dev-02, branch `data-core`. Start no other agents. Commit and push the branch at
each green step; never push `main`. Do not run `bd sync` or write bd. Write your report to `~/reports/build-data-core.md`, then
stop. A question for the user goes in this terminal. No other worker runs.

## Constraints

- No new crate or flake input in D1a. No `pub` beyond `pub(crate)` in `psh` (psh-syntax keeps its public tree types).
  `#[expect]` with a reason, never `#[allow]`.
- `|` is always a byte pipe (0004). The minimal build has no new dependency. Script mode never reads `config.lua`; `--agent`
  and restricted mode keep their rules (restricted: `|>` follows the same policy as a pipeline).
- Plain `psh`, `psh -c`, scripts and `--posix` do not change except for `|>`. `make posix` stays yash-m1 4009/4009 and own all;
  smoosh, L2, L3, compat do not go down. The bench passes.
- Mutants: zero missed in the critical modules (if the change touches one). The local run can count a mutant as caught through
  an unrelated slow test (psh-5zi): check those with only the related tests.
- Never print the environment or a secret. Never use `sudo`. Never use `pkill -f`. Scratch folders through `mktemp -d` only.
- Edit the Makefile only for item 6. Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md,
  `.config/` or `.github/`.
- Over the line budget, or a check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `data-core`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; `make bench LOWPRIO=0 && make bench-check` passes; the branch is pushed; the PR's CI is green.
- `make posix`, `make l2`, `make l3`, `make compat` once at the end, counts before and after in the report.
- The checklist (docs/v1-checklist.md): fill the Proof cells of the M6 lines that D1a proves (`|>` pipeline with JSON and table
  output; the minimal build's error; `--posix` and `|>`), and say in the cell what D1b and D2 still add.
- A recording (docs/review.md): `docs/evidence/data-core.tape` with a `psh` built with `data`: JSON into a table, JSON lines to a
  pipe, `--posix` writing file `b`. Read the transcript end and the last frame yourself.
- The report gives red and green, the bench numbers, the differences from this brief (if any), net source and test lines.
