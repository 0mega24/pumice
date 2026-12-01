# 0087: the data commands (M6 D2)

bd: psh-fz2.2 (epic psh-fz2)

## Goal

The commands that make `|>` useful: filter, pick, order and count values, and open a data file. 0004's examples work as written
(the user's choice: the parser reads the comparison of `where` as words).

```sh
ps aux |> from ssv |> where %CPU > 10 |> sort-by %MEM -r |> first 5
open sales.csv |> select region total |> where total >= 100
cat log.json |> from jsonl |> where level == error |> length
open conf.json |> get servers
```

Write decision record `spec/decisions/0048-data-commands.md` first, in one `docs(spec)` commit: the `where` syntax and its
parser rule, the compare rules, `open` at the start of a pipeline, and the command list. (The roadmap now gives 0048 to D2 and
0049 to D3.)

## Design

1. **Parser (psh-syntax, lossless, 0009).** After a `|>` join, when the first word of the command is the literal unquoted word
   `where`, the parser reads `<`, `>`, `<=` and `>=` in the rest of that command as plain words, up to the next `|`, `|>`, `;`,
   `&`, `&&`, `||`, newline or `)`. Other redirection operators there (`>>`, `<<`, `>&`, `<>`, `>|`) stay an error. Not in posix
   mode, and not in the minimal build's parser state if that is simpler to keep (say which in 0048). Highlighting shows these
   words as arguments. Incomplete input after `where x >` asks for more.
2. **`where <column> <op> <value>`**, op one of `==`, `!=`, `<`, `<=`, `>`, `>=`. `value` follows the number rule of 0047
   (`field` in data.rs): a number compares as a number with a number cell; otherwise both compare as text (byte order). A missing
   column or `null` cell: `==` and `<`/`>` are false, `!=` is true. A non-object row: an error. One condition only (no `and`/`or`).
3. **`select <column>...`**: objects with only those keys, in the given order; a missing key gives `null`.
4. **`sort-by <column> [-r]`**: stable; numbers before text, `null` and missing last (also with `-r`); numbers by value, text by
   byte order.
5. **`first [n]`, `last [n]`** (n default 1): the first or last n rows. With n = 1 the result is still a list (one row), so the
   output form does not change with n.
6. **`get <column>`**: the list of the values of that column; for a single object, its value. A path with dots is not in D2.
7. **`length`**: the number of rows (a list gives its length, an object 1, a scalar 1).
8. **`open <file>`**: reads the file and runs `from json`, `from jsonl`, `from csv`, `from tsv` by the extension (`.json`,
   `.jsonl`/`.ndjson`, `.csv`, `.tsv`); another extension is an error that names them. `open` is found as a data command (a) after
   `|>`, as all data commands, and (b) as the first command of a pipeline that has a `|>` join after it, so `open x.csv |> ...`
   works. Elsewhere `open` is the program on `PATH`. Say this in 0048.
9. **Errors** as now: `psh: line N: where: <message>`, status 1; usage errors status 2.
10. **Not here:** `sql` (D3), `psh.data` (D4), nested paths, regex match, `and`/`or`, nushell-style table styling (asked of
    the user as T1).

Reuse the dispatch in `crates/psh/src/data.rs`, `field` for values, `columns` and `cell` for keys. One function for comparing
two values (used by `where` and `sort-by`).

## Red first

One commit with rows only, each failure quoted in the report. Rows in the `data_rows` table of `crates/psh/tests/data.rs`
(through `tests/common/`): each command with its normal case and an edge (`where` with numbers, text, a missing column, `null`,
`!=`; `select` a missing key; `sort-by` mixed types and `-r`; `first`/`last` past the end and default; `get` on a list and an
object; `length` of a list, object, scalar; `open` of each extension, an unknown one, a missing file; `open` as the first
command; `open` without `|>` runs the program on `PATH`); usage errors. Rows in psh-syntax's table: `where a > 1` and `>=` as
words, `>>` still an error, `cmd > f` after `|>` with another command is still a redirection, posix mode, incomplete input.

Then one `feat(data)` commit.

Budget: 250 source lines net (Rust), 130 Rust test lines net. Over it: stop and ask with the numbers.

## Files to read

- AGENTS.md; docs/review.md; spec/decisions/0004, 0006, 0007, 0009, 0028, 0047
- `crates/psh-syntax/src/parse/lexer.rs`, `parse/simple.rs`, `parse.rs`, `tree.rs`, the module's tests
- `crates/psh/src/data.rs`, `exec.rs` (where the data lookup is), `crates/psh/tests/data.rs`, `tests/common/`

## Your role: one worker on dev-02

One worker, in the `tdm` space `data-cmds` on dev-02, branch `data-cmds`. Start no other agents. Commit and push the branch at
each green step; never push `main`. Do not run `bd sync` or write bd. Write your report to `~/reports/build-data-cmds.md`, then
stop. A question for the user goes in this terminal. No other worker runs.

## Constraints

- No new crate or feature, no flake input. No `pub` beyond `pub(crate)` in `psh`. `#[expect]` with a reason, never `#[allow]`.
- `|` is always a byte pipe (0004). The minimal build gives the D1a error for `|>` and no data command exists there.
- Plain `psh`, `psh -c`, scripts and `--posix` do not change. `make posix` stays yash-m1 4009/4009 and own all; smoosh, L2,
  L3, compat do not go down. The bench passes.
- Mutants: zero missed in the critical modules (if the change touches one). The local run can count a mutant as caught through
  an unrelated slow test (psh-5zi): check those with only the related tests.
- Never print the environment or a secret. Never use `sudo`. Never use `pkill -f`. Scratch folders through `mktemp -d` only.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- Recordings set an empty `HOME`, so no history of the VM shows.
- Over the line budget, or a check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `data-cmds`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; `make bench LOWPRIO=0 && make bench-check` passes; the branch is pushed; the PR's CI is green.
- `make posix`, `make l2`, `make l3`, `make compat` once at the end, counts before and after in the report.
- The checklist (docs/v1-checklist.md): fill the Proof cell of the data commands (the `|>` line) with the D2 rows.
- A recording (docs/review.md): `docs/evidence/data-commands.tape`, with a `psh` built with `data` and an empty `HOME`: the
  `ps aux`-like text through `from ssv |> where ... |> sort-by ... -r |> first 5`, `open x.csv |> select ...`, `length`.
  Read the transcript end and the last frame yourself.
- The report gives red and green, the bench numbers, the differences from this brief (if any), net source and test lines.
