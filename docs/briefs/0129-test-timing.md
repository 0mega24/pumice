# 0129: tests that fail on a loaded host (C3, T1-T4, Pumice Lean Plan wave 1)

## Goal

Tests pass on a loaded host every time, and no test asserts less than before. `limits_end_a_run_or_a_command`
(`crates/psh/tests/cli.rs:463-640`, panics at lines 607 and 621) failed in CI on PR 134 twice in a row. The user
approved changes to the timing of these tests when they started the Lean Plan; the merge still needs their word.

## Work

1. T1, measure. On dev-01, run `cargo nextest run --workspace --no-fail-fast --retries 0` five times while the host
   is loaded (for example a parallel `cargo build --release` in a second worktree, or
   `cargo nextest run --test-threads 64`). Record each failure with its `seen` text and the 20 slowest tests.
2. C3 and T3, the limits table. Find why each failing row fails under load (CPU time, wall time, start-up of the
   child). Fix the cause: a deadline that measures the wrong clock, a race between start and limit, a margin that is
   smaller than a loaded fork. Each row keeps what it proves (the limit ends the run or the command, with the
   documented status).
3. T2, a slow-hook warning can appear in the output of `cli.rs` tests on a loaded host and change the output. Find
   where the warning comes from (`rg -n 'slow' crates/psh/src`). Turn it off in those tests through the existing
   setting, if one exists. If none exists, report it and do not add one.
4. T4, tight rows. `assist.rs:883` asserts 8 ms while its doc says 16 ms; check the tight sleeps and deadlines in
   `crates/psh/tests/interactive.rs`, `ipc.rs` and `assist.rs` that failed or came near in step 1. A budget test
   keeps a budget; make it agree with its doc, and fix it only where it failed in step 1.
5. Each failure from step 1 that is not in items 2-4: fix it in this slice if the fix is under 20 lines, else
   write it in the report as a new bead for the orchestrator.

Budget: about 80 changed lines. Over it: stop and say why.

## Your role: one worker on dev-01

One worker, in the `tdm` space `test-timing` on dev-01, branch `test-timing`. The loaded runs of step 1 and the
proof run on dev-01; name the load in the report (`uptime` before each run). Start no other agents. Commit and
push the branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your
report to `~/reports/build-test-timing.md`, then stop. Ask questions for the user in this terminal, one at a time.
Git: a fix to an earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main
into the branch. Make file edits with the Edit or Write tool, not shell heredocs. Run long checks as
`cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line. Run tests that start psh in a pty through
`~/.config/herdr-core/sigclear setsid -w`.

## Constraints

- No new crate, no flake input, no CI change. Do not edit AGENTS.md, docs/progress.md, docs/roadmap.md or `.github/`.
- Never delete or skip a test, never remove an assertion. Widen a margin only with the reason in the report.
- Tests stay tables (AGENTS.md lean rules). No new helper for one caller.
- Before you report: `make quick`, `cargo nextest run --workspace`, `cargo clippy --workspace --all-targets -- -D
  warnings`, and `make mutants` (zero missed) if a critical module changed.
- If a check fails twice, stop and ask the user in this terminal.

## Done when

- Five loaded runs of `cargo nextest run --workspace --retries 0` pass with zero failures (host and load named).
- The report gives, per fixed test, the cause in one or two sentences and one `seen` text from before the fix.
- The commands above pass; the branch is pushed; the report gives net source and test lines.
