# 0020: Thin the parser tests and the own suite

bd: psh-4is

## Goal

Each test has a reason (spec/decisions/0028). Brief 0019 did this for `crates/psh`. Now do it for
the parser tests (`crates/psh-syntax/tests/`, about 1,950 lines) and for the own suite cases
(`tests/posix/*/*.sh`, 516 cases).

## Your role: one worker on dev-02

One worker, in the `tdm` space `thin-parser` on dev-02, branch `thin-parser`. Start no other agents.
Commit and push the branch at each green step; never push `main`. `bd sync` (under zsh) at start and
end; append notes to psh-4is; never close a task. Write your report to `~/reports/build-thin-parser.md`,
then stop. A question for the user goes in this terminal.

## Files to read

- AGENTS.md, spec/decisions/0009 (lossless parser), 0020, 0028, `.cargo/mutants.toml`
- `crates/psh-syntax/tests/` (with `syntax/common.rs`), `crates/psh-syntax/src/parse/lexer/tests.rs`
- `tests/posix/run.sh`, `tests/posix/must-pass.txt`, `tests/posix/skip.txt`

## Plan

1. Parser tests. The parser is a critical module, so a test stays when it kills a mutant that no other
   test kills, or when it proves an invariant of 0009 (lossless, incomplete input, error position).
   Delete a row or a test that repeats another one (same construct, same path). For each table, keep the
   rows that differ in what they prove. Give each verdict in the report (test or row group, verdict,
   reason in a few words), then do it, one commit for each test file.
2. Own suite. Delete a case that tests the same thing as another own case, or as a yash or smoosh case
   that runs in `make posix`. When you merge two cases into one file, record it again. Keep the
   `must-pass.txt` list in step. Give the list in the report.
3. After each step: `make mutants-all` zero missed. A deletion that makes a mutant missed is reverted.

## Constraints

- Delete only. The one addition: a merged suite case file.
- Do not change parser source, except to delete what becomes dead.
- Scratch folders: remove them by a literal path (`rm -rf /home/omega24/tmp/x`), never by a variable.
- Record on dev-02 only. Never write an expected file by hand.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `flake.nix`,
  `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when:

- On branch `thin-parser`, on dev-02, once: `make check MUTANTS_JOBS=8`, `make mutants-all` (zero
  missed) and `nix build .#psh` pass; the branch is pushed.
- `make posix` gives the same yash-m1 and smoosh target counts as `main`, and own at 100%.
- The report gives the verdict lists, the net test lines removed, the own case count before and after,
  and the `make test` time before and after.
