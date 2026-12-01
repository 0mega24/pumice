# 0092: `sql` on the table of a data pipeline (M6 D3)

bd: psh-fz2.2 (epic psh-fz2)

## Goal

SQL on any table, as in the README mockup (`docs/demo/mockups.py`, `"sql"`) and 0004:

```sh
open sales.csv |> sql "select region, sum(total) as total from it group by 1"
ps aux |> from ssv -m 1 |> sql "select USER, count(*) as n from it group by USER order by n desc"
open conf.json |> get servers |> sql "select name from it where json_extract(tags, '$[0]') = 'eu'"
```

The user approved the dependency on 2026-11-30: `rusqlite` with `bundled`, in the `data` feature only.

Before you write code, write decision record `spec/decisions/0050-data-sql.md` and commit it alone (`docs(spec)`). It
records the dependency and the rules below, and why.

## Design (the decisions for 0050)

1. **Crate.** `rusqlite` (the current release), with the feature `bundled` only, as an optional dependency in the `data`
   feature (`data = [..., "dep:rusqlite"]`). The minimal build has no SQL crate: `cargo tree` without `data` shows no
   `rusqlite` or `libsqlite3-sys`. Change `Cargo.lock` only through `cargo`, and quote the command in the report. `make deny`
   must pass (SQLite is public domain; check the licenses of the crates that rusqlite brings).
2. **`sql "<statement>"`** is a data command (dispatch in `data.rs`, next to `where`). It takes exactly one operand.
   The input values become the table `it` in a new in-memory database, one row for each value:
   - Columns: the keys in the order of their first appearance, as the table output uses (0047). Values that are not objects
     go in one column, `value` (the same rule). A key that a row does not have is `NULL`.
   - Types: integer → INTEGER (an integer that does not fit in i64 → REAL, as SQLite does with such a literal), float → REAL,
     string → TEXT, bool → INTEGER 1 or 0, null → NULL, list or record → TEXT with its JSON, so `json_extract` works on it.
   - Column names are quoted (`"` doubled), so `%CPU` and names with spaces work as `"%CPU"` in the statement.
   - Insert all rows in one transaction with one prepared statement. With no input, or no columns, there is no table `it`,
     and `sql "select 1 as x"` still works.
3. **Result.** Each result row is a record with the column names of the statement, in order: INTEGER → number,
   REAL → number (a non-finite value → null), TEXT → string, NULL → null, BLOB → an error that names the column. The result
   is a list of records, so the table, `to csv`, and the next stage work as for any other stage.
4. **Safety.** The statement can not touch files or run code:
   - Only one statement: text after the first statement (other than blanks and `;`) is an error.
   - The statement must be read-only (`Statement::readonly`). `ATTACH` counts as read-only in SQLite, so also set
     `SQLITE_LIMIT_ATTACHED` to 0. Together these refuse `ATTACH`, `VACUUM INTO` and writes to `it`.
   - Extension loading stays off (do not turn on the rusqlite feature `load_extension`).
   Restricted mode needs no extra rule: `sql` reads no file. Write a test row for each refused form.
5. **Errors.** As for every data command (0047): `sql: <message of SQLite>`, status 1, no values to the next stage.
   A missing or extra operand: the usage error that the other commands give.
6. **Highlight and completion.** `sql` is a data command name for the highlight (`is_data_command` in `assist.rs`). The
   statement is a normal word: no SQL highlight.
7. **Checklist.** Fill the `sql` Proof cell of the M6 line in `docs/v1-checklist.md`.

Not in D3 (YAGNI): more than one input table, `ATTACH` of a file, SQL highlight or completion, a `--db` option, typed
dates, streaming.

## Red first

The rows go in the data tests (`crates/psh/tests/data.rs`, through its existing table helper). Write the rows, see them
fail, then write the code:

- The mockup query on a small CSV: the group sum, and the column names of the statement.
- A `%CPU` column used as `"%CPU"`. Missing keys → NULL. Non-object input → column `value`.
- A nested list or record queried with `json_extract`.
- A bool and a large integer, and the types that come back.
- `sql "select 1 as x"` with no input.
- Refused: two statements, `insert into it ...`, `attach 'x.db' as x`, `vacuum into 'x.db'` (and no file `x.db` after).
- A SQL syntax error: `sql: ...`, status 1, and the next stage gets nothing.
- The minimal build: unchanged. Its `|>` error row is in `cli.rs`.

## Budget

About 200 source lines and 150 test lines, net. If you go over, stop and ask the user with the numbers. The user accepts up
to +20% for fixes that a review finds.

## Files to read

- AGENTS.md, docs/review.md, spec/decisions/0004, 0006, 0007, 0047, 0048.
- `crates/psh/src/data.rs` (the dispatch in `command`, the table columns, `field`), `crates/psh/src/assist.rs`
  (`is_data_command`), `crates/psh/tests/data.rs`, `crates/psh/Cargo.toml`, `deny.toml`, `docs/demo/mockups.py`.

## Your role: one worker on dev-02

One worker, in the `tdm` space `data-sql` on dev-02, branch `data-sql`. Start no other agents. Commit and push the branch
at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-data-sql.md`, then stop. Ask questions for the user in this terminal, one at a time. No other worker runs.

## Constraints

- No crate other than `rusqlite` with `bundled` and what it brings. No flake input. No `pub` beyond `pub(crate)`. Use
  `#[expect]` with a reason, never `#[allow]`. No new module unless `data.rs` gets hard to read: then put `sql` in its own
  file, `data/sql.rs`.
- Copy the patterns of `data.rs`: operand parsing, error text, values as `serde_json::Value`.
- The minimal build and the static musl builds must not change (they have no `data`).
- Mutants: zero missed in the critical modules that the diff touches (`.cargo/mutants.toml`).
- Never print the environment or a secret. Never use `sudo`. Never use `pkill -f`. Put scratch folders in `mktemp -d` only.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- If a check fails twice, stop and ask the user in this terminal.

## Done when

- On branch `data-sql`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and
  `nix build .#psh` pass, and the branch is pushed.
- `make posix` and `make compat` run once at the end, with the same counts as base.
- The report gives the red and green rows, the net source and test lines, the build time and the binary size of the
  `data` build before and after (`cargo build --release --features data`, `ls -l`), and the `Cargo.lock` command.
- A recording is not needed: the mockup already shows the output. Give the real output of the mockup query in the report.
