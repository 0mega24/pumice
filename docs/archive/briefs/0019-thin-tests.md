# 0019: Thin the tests; make `make posix` fast

bd: psh-262

## Goal

1. Each Rust test has a reason (spec/decisions/0028). Delete the tests that have none.
2. `make posix` takes about 30 s on dev-02, not 6 min.

## Your role: one worker on dev-02

One worker, in the `tdm` space `thin-tests` on dev-02, branch `thin-tests`. Start no other agents.
Commit and push the branch at each green step; never push `main`. `bd sync` (under zsh) at start and
end; append notes to psh-262; never close a task. Write your report to `~/reports/build-thin-tests.md`,
then stop. A question for the user goes in this terminal.

## Files to read

- AGENTS.md, spec/decisions/0006, 0020, 0028, `.cargo/mutants.toml`
- All Rust tests: `crates/*/tests/`, each `src/**/tests.rs`, `#[cfg(test)]` blocks
- `tests/posix/run.sh`, `tests/posix/yash-one.sh`

## Plan

1. Test audit. For each Rust test function (and each row of a table test), give one verdict:
   - keep: behavior a user sees that no suite case covers, or an invariant of a critical module (0028);
   - delete: a POSIX suite case (own, yash or smoosh) covers the same behavior, or it only checks
     that a line works the way it is written, or it repeats another row;
   - move: script behavior with no suite case. It becomes an own suite case (recorded from dash),
     then the Rust test goes.
   Put the list in the report (test, verdict, reason in a few words). Then do it, one commit for each
   test file. Delete the helpers in `tests/common/` that become unused.
2. Own suite cases: list cases that test the same thing as another case or a yash or smoosh case.
   Delete only plain duplicates; give the rest in the report.
3. `make posix` speed:
   - A yash file whose cases are all M2 (0020: the shell starts with `-i` or `-m`, or it is in
     `yash_m2`) runs only when `PSH_POSIX_SUITES` holds `m2`. One list in `run.sh` names the files.
     Now `sigstop3-p` (320 s), `bg-p` (80 s) and `fg-p` (60 s) hold up the run; find the others. Without
     `m2`, the `yash-m2` line says that the M2 files did not run.
   - Run the smoosh and own cases in parallel (`xargs -P "$jobs"`, as yash does). The counts and the
     `fail:` lines must stay the same.
   - Edit the 0020 text in the same commit.

## Constraints

- Delete only. No new test of a new kind; a move to a suite case is the one addition.
- After each deletion, a mutant in a critical module that no test kills is a missed mutant: keep the
  test that kills it.
- Scratch folders: remove them by a literal path (`rm -rf /home/omega24/tmp/x`), never by a variable.
- Record on dev-02 only. Never write an expected file by hand.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `flake.nix`,
  `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when:

- On branch `thin-tests`, on dev-02, once: `make check MUTANTS_JOBS=8`, `make mutants-all` (zero
  missed: the critical modules) and `nix build .#psh` pass; the branch is pushed.
- `make posix` gives the same counts as on `main` for yash-m1, the smoosh target and own (except for own
  cases moved in or deleted), and its time before and after.
- The report gives the test list with verdicts, the net test lines removed, and the `make test` time
  before and after.
