# 0163: reference rows for every data command (docs-ref-data)

## Goal

`crates/psh/src/builtin/docs.rs` has `Kind::Data` rows for some data commands (`where`, `select`, `sort-by`,
`first`, `last`, `get`, `sql`, `open`, `ls`, `from ssv`, `table`). Add a row for every other data command and
format the `|>` stage takes (read `crates/psh/src/data.rs` and `crates/psh/src/data/`: for example `from json`,
`from csv`, `to json`, `to csv`, `ps`, `env`, `history`, `length`, `find`, and the others there). Then `make docs`
and commit the generated files with the rows. Add a test, in `crates/psh/tests/docs.rs`, that the data rows name
every data command in the code, if that list is reachable without a new public API; otherwise list in the report
how you checked it.

## Constraints

- Same row rules as `docs-ref-posix` (brief 0159). Examples use neutral data from `printf` or a temp file, not
  host-specific `ps` or `ls /` output (output must be the same on every machine).
- Public text, no decision numbers.

Budget: rows are data; about 500 lines in `docs.rs`, plus the generated files.

## Your role

One worker on dev-02, topic `docs-ref-data`. The rules for every worker: [`_worker.md`](_worker.md).
Fast test: `nix develop -c cargo nextest run -p psh --features data,test-hooks --test docs`. Gate as `_worker.md`.

## Done when

- Each data command has a row; the docs test passes; the gate passes; the branch is pushed.
