# 0086: CSV, SSV and TSV for `|>` (M6 D1b)

bd: psh-fz2.2 (epic psh-fz2)

## Goal

The second half of roadmap row D1: text tables in and out of the `|>` pipeline, on the values of 0047.

```sh
open sales.csv |> ...                        # D2; here: cat sales.csv |> from csv
ps aux |> from ssv                           # the example of 0004
cat log.json |> from jsonl |> to csv | gzip > out.gz
cat x.csv |> from csv |> to tsv
```

Add a section "CSV, SSV and TSV" to `spec/decisions/0047-data-values.md` first, in one `docs(spec)` commit: the reader, the
number rule, the SSV split, the writer rules and the dependency. (A decision record is needed for the dependency; 0047 is the
record of the data values, so it grows. D3 keeps 0048.)

## Design

1. **Dependency.** The user approved the `csv` crate for M6 ("or an own small reader, decided in D1"). Use the `csv` crate,
   optional, in the `data` feature only: RFC 4180 quoting, quoted newlines and a header are easy to get wrong in an own reader.
   0047 gives the crates it adds to the data build (`cargo tree -e normal -p psh --features data` before and after). The minimal
   build gets nothing new. Change `Cargo.lock` only through `cargo`, and quote the command in the report.
2. **`from csv`, `from tsv`.** The first record is the header; each other record is one object, keys in header order. A record
   with fewer fields than the header gives `null` for the missing ones; more fields is an error with its line number. An empty
   header name becomes `column<N>` (N from 1); a repeated one gets `_<N>`. `from tsv` is the same reader with a tab.
3. **`from ssv`** (space-separated, as `ps aux` writes): the first line is the header, split on runs of white space. Each other
   line is split on runs of white space at most (header count - 1) times, so the last column keeps its spaces (the `COMMAND` of
   `ps`). Blank lines are skipped. No options.
4. **Numbers.** In all three readers a field that is a whole decimal integer that fits `i64` becomes a JSON integer, one that
   parses as a finite `f64` in plain decimal or exponent form becomes a float; all other fields stay strings, also `""`, `NaN`,
   `0x10`, `1_000` and numbers with a leading `+`. D2's `where cpu > 10` needs this. Say the rule in 0047; one function for it.
5. **`to csv`, `to tsv`.** The header is the union of the keys of all objects, in order of first appearance. A missing key or
   `null` is an empty field; a string as it is; a number or boolean as its JSON text; an array or object as its compact JSON
   text. A list that is not of objects is one column, `value` (as the table does). `to csv` quotes as RFC 4180 needs;
   `to tsv` writes a tab, newline or backslash in a field as `\t`, `\n`, `\\`. Line ends are `\n`.
6. **Errors** as now: `psh: line N: from csv: <message>`, status 1. An unknown format names all formats.
7. **Not here:** `open` (D2), options for delimiters or headers, other encodings than UTF-8 (a field that is not UTF-8 is an
   error), streaming.

Reuse the `from`/`to` dispatch in `crates/psh/src/data.rs` and the one-column rule of the table. No second dispatch.

## Red first

One commit with rows only, each failure quoted in the report: add rows to the `data_rows` table in `crates/psh/tests/data.rs`
(through `tests/common/`): `from csv` with quotes, a quoted newline, a short and a long record, an empty and a repeated header
name; the number rule (an integer, a float, `1e3`, `+1`, `0x10`, `""`, `NaN`, a too large integer); `from tsv`; `from ssv` on a
`ps aux`-like text with a command with spaces; `to csv` with the union of keys, `null`, a nested value and a field that needs
quotes; `to tsv` escapes; a round trip `from csv |> to csv`; the error with its line. Unit rows only for the number rule (one
table in the module's `tests.rs`).

Then one `feat(data)` commit.

Budget: 200 source lines net (Rust), 100 Rust test lines net. Over it: stop and ask with the numbers.

## Files to read

- AGENTS.md; docs/review.md; spec/decisions/0004, 0006, 0007, 0028, 0047
- `crates/psh/src/data.rs` (the dispatch of `from` and `to`, the table), `crates/psh/Cargo.toml` (the `data` feature),
  `crates/psh/tests/data.rs`, `tests/common/`, `deny.toml`

## Your role: one worker on dev-02

One worker, in the `tdm` space `data-csv` on dev-02, branch `data-csv`. Start no other agents. Commit and push the branch at
each green step; never push `main`. Do not run `bd sync` or write bd. Write your report to `~/reports/build-data-csv.md`, then
stop. A question for the user goes in this terminal. No other worker runs.

## Constraints

- One new crate, `csv`, optional and only in `data`; no flake input. No `pub` beyond `pub(crate)`. `#[expect]` with a reason,
  never `#[allow]`. `make deny` must pass with the new crates.
- The minimal build does not change (`cargo tree -p psh` the same before and after).
- Plain `psh`, `psh -c`, scripts and `--posix` do not change. `make posix` stays yash-m1 4009/4009 and own all; smoosh, L2,
  L3, compat do not go down. The bench passes.
- Mutants: zero missed in the critical modules (if the change touches one). The local run can count a mutant as caught through
  an unrelated slow test (psh-5zi): check those with only the related tests.
- Never print the environment or a secret. Never use `sudo`. Never use `pkill -f`. Scratch folders through `mktemp -d` only.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- Recordings set an empty `HOME` (as the D1a tape does), so no history of the VM shows.
- Over the line budget, or a check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `data-csv`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; `make bench LOWPRIO=0 && make bench-check` passes; the branch is pushed; the PR's CI is green.
- `make posix`, `make l2`, `make l3`, `make compat` once at the end, counts before and after in the report.
- The checklist (docs/v1-checklist.md): add the D1b rows to the Proof cell of the `|>` line.
- A recording (docs/review.md): `docs/evidence/data-csv.tape`, with a `psh` built with `data`: `ps aux`-like text
  `|> from ssv` as a table, a CSV into a table, `to csv` into a pipe. Read the transcript end and the last frame yourself.
- The report gives red and green, the crates the data build adds, the bench numbers, the differences from this brief (if any),
  net source and test lines.
