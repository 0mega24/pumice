# 0090: tests that do not flake, leak or lie (Q1)

bd: psh-6vx (P1), psh-03o, psh-nwl, psh-cmt, psh-96h, psh-ijb, psh-5zi, psh-rk2

## Goal

The user's goal is zero open beads before the daily-drive trial. Q1 closes the eight beads about test reliability first,
because flaky tests and timeouts cost a CI rerun or a gate rerun on most PRs of M6. Each bead ends closed with evidence, or
with a fix and a row that fails first. A test is never deleted, skipped or weakened without the user's word (ask in this
terminal; give the bead, the case and why).

## The beads

1. **psh-6vx (P1)** tests leak processes on failure: `trap "" TERM` loops, stubborn scripts and psh copies outlive failed
   interactive tests and mutation runs. PR 40 bounded the loops; PR 70 runs `make mutants` in a PID namespace jail. Find what
   still leaks: run the interactive tests with one forced failure and a `make mutants` of a small diff, then list the
   processes of the user that are left (`ps -u $USER -o pid,ppid,etime,args`, filtered to psh and its test programs; never
   `pkill -f`). Fix the cause in `crates/psh/tests/common/` (for example: each pty test owns a process group or a PID
   namespace and ends it in `Drop`), not in each test.
2. **psh-03o** `spawn_helpers_end_with_the_shell`: a helper outlived the shell (`exec true`) twice under load. Find whether
   psh can leave a helper (a real bug: then fix psh, row first) or the test checks too early (then wait for the helper's end
   with a deadline, not a sleep).
3. **psh-nwl** interactive rows near their 5 s limit (`prompt_command_rows` 3.3 s, `plugin_git_rows` 2.5 to 3.7 s; in M6 also
   `completion_rows`, `integration_rows`, `limits_end_a_run_or_a_command` hit 5 s under load). Make them faster where the test
   waits for nothing (fixed sleeps, one psh per row where one per table would do, a git init per row). Give each one its time
   before and after. A longer limit in `.config/nextest.toml` only for a test that is slow for a real reason, with that reason
   in a comment.
4. **psh-cmt** `exec_of_a_script_without_shebang_ends_an_interactive_shell` fails in the nix job; likely ETXTBSY (a fork in
   another test thread holds the write descriptor of the new script). Prove it, then fix the test (write the script before
   any fork can copy the descriptor: `O_CLOEXEC`, or write it in a child) or psh if psh is wrong.
5. **psh-96h** own case `2.11/async-interrupt-trap` fails under load (two `make posix` runs at once). Find whether psh has a
   race (fix psh) or the case waits by time (make it wait for an event).
6. **psh-ijb** smoosh `builtin.kill0_+5` fails when a process has the PID `$$+5`. It depends on the machine, not on psh: propose
   to the user how to handle it (a skip with the reason in `tests/posix/skip.txt`, or a wrapper that makes the PID free) and
   do what the user says.
7. **psh-5zi** a mutant counts as caught when only an unrelated test times out. Make `make mutants` count only real
   failures: for example a nextest profile for mutants with no slow-timeout terminate, so cargo-mutants' own timeout marks a
   hang as `timeout`, not `caught`; and `make mutants` fails on `missed` and reports `timeout` apart. Prove it with the known
   case (I1: ipc.rs:64 caught only by a `plugin_git_rows` timeout) or a mutant made for the test.
8. **psh-rk2** a mutant can leave a busy `psh --timeout` loop running. Check whether the jail of PR 70 ends it; if yes, close
   with the evidence; if not, fix with item 1.

## Rules

- Rows that fail first for a psh bug, as always (red, then green). A test-only fix needs no red row, but the report gives the
  failure rate before and after (for example: 20 runs under `stress-ng` or two parallel `make test` runs, before and after).
- No new crate, no flake input. Edits to `.config/nextest.toml`, `.cargo/mutants.toml` and the `mutants` targets of the Makefile
  are allowed for items 3 and 7 only. A mutants exclusion needs a decision record (AGENTS.md): ask first.
- Budget: 150 Rust source lines net (psh), 200 test lines net (helpers and rows). Over it: stop and ask with the numbers.

## Files to read

- AGENTS.md; docs/review.md; docs/known-issues.md; spec/decisions/0025, 0028; the bd notes of each bead (`bd show <id>`)
- `crates/psh/tests/common/`, `crates/psh/tests/interactive.rs`, `crates/psh/tests/exec.rs`, `.config/nextest.toml`,
  `.cargo/mutants.toml`, the Makefile (`test`, `mutants`), `tests/posix/run.sh`, `tests/posix/skip.txt`

## Your role: one worker on dev-02

One worker, in the `tdm` space `test-reliability` on dev-02, branch `test-reliability`. Start no other agents. Commit and push
the branch at each green step; never push `main`. Do not run `bd sync` or write bd. Write your report to
`~/reports/build-test-reliability.md`, then stop. A question for the user goes in this terminal. No other worker runs.

## Constraints

- One commit per bead (`fix(...)` or `test(...)`), so each can be read and reverted alone.
- Plain `psh`, scripts and the suites do not change. `make posix` stays yash-m1 4009/4009 and own all; smoosh, L2, L3, compat
  do not go down.
- Never print the environment or a secret. Never use `sudo`. Never use `pkill -f`; end only processes that your runs started.
  Scratch folders through `mktemp -d` only.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md or `.github/`.
- Over the line budget, or a check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `test-reliability`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; then `make test` twice at the same time passes (the load that made the flakes); the branch is pushed; the PR's CI is
  green.
- `make posix`, `make l2`, `make l3`, `make compat` once at the end, counts before and after in the report.
- The report has one part per bead: the cause found, the fix and its commit, red and green or the failure rate before and
  after, and whether the bead can close. It gives net source and test lines. No recording: nothing a user sees changes.
