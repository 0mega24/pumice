# 0151: the limits test must hold under load (limits-flake, psh-ldm)

## Goal

`limits_end_a_run_or_a_command` (`crates/psh/tests/cli.rs`, the table near lines 560-640) fails when several CI
runs share the runners. Seen failures:
- the rows with `--cmd-timeout 0.3` miss part of their output;
- the `GROW` row: the outer psh is killed (status None) instead of giving `134`.
All runs were green when one PR ran at a time. Make the test pass under load, so PRs can run CI in parallel again.

The user approved changes to these existing rows (2026-12-09). Keep what each row proves.

## Steps

1. Red: reproduce. Run only this test in a loop under a capped load, never on the bare VM:
   `systemd-run --user --scope -q -p AllowedCPUs=28-31 -p CPUQuota=400% bash -c '<4-8 busy loops>; <loop of
   cargo nextest run -p psh --test cli -E "test(limits_end_a_run_or_a_command)">'`. Give the failure count of
   N runs, and the failing rows with their output.
2. Find the cause for each failing row. Fix the cause where it is in psh (for example output that a timeout
   drops). Where the row only races the clock, give it a margin (a longer timeout, or a program that waits on
   a pipe in place of a fixed sleep). Do not weaken an assertion: a row that checks output still checks it.
3. Green: the same loop, 50 runs, 0 failures. The test time without load must not grow by more than 2 s.

Budget: about 40 lines.

## Your role: one worker on dev-02

One worker, in the `tdm` space `limits-flake` on dev-02, branch `limits-flake`. Start no other agents. Commit
and push the branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Do not
ask questions in the terminal: a blocker goes in the report under "Blocked", then stop. Write your report to
`~/reports/build-limits-flake.md`, then stop. Git: fixups with `git commit --fixup=<sha>`, folded before the
report with `GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main`, pushed with `--force-with-lease`.
Never merge main into the branch. Make file edits with the Edit or Write tool. Run long checks as
`cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line.

## Constraints

- No new crate, no flake input, no `.github/` change. Do not edit AGENTS.md, docs/progress.md or docs/roadmap.md.
- Only rows of this one test change. Any other failing test: report it, do not touch it.
- Lean rules of AGENTS.md. Comments say why, never history (0007).
- Never print the environment or secrets.
- Before you report: `flock -o /tmp/pumice-check.lock make check MUTANTS_JOBS=8 && nix build .#psh`.

## Done when

- The red count and the green count (50 runs under load, 0 failures) are in the report, with the cause of
  each failing row, the gate result and net lines.
