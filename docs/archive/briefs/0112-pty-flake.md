# 0112: the kitty pty tests are flaky under load (psh-p8c)

## Goal

`nix flake check` failed twice on dev-02 in the pty tests `kitty_keys_decode_to_the_keys_of_the_tables` and
`a_kitty_key_reaches_a_bind` (`crates/psh/tests/interactive.rs`), a different set each run. Find the cause, prove it,
and fix it at the correct layer, so the tests pass under load and a slow terminal (ssh) gets the same behavior.

## What is known (a hypothesis, not a fact)

`query_kitty` (`crates/psh-editor/src/lib.rs`) writes `CSI ? u` and `CSI c`, then waits at most `ESC_WAIT` (50 ms) for
the answers. The test answers `CSI ? N u` only after it reads the query from the pty, and it never answers `CSI c`.
Under load (the nix sandbox runs many tests at once) the answer can come after 50 ms. The shell then turns kitty off,
and the late answer is dropped as "not a key" (the `answer(&read).is_none()` path), so the test waits for
`CSI > 1 u` that never comes. An ssh link with more than 50 ms round trip gives the same result to a real user.

## Design

1. **Prove it first.** Make the failure show on dev-02 with load, for example the two tests in a loop while
   `stress-ng` or a parallel `cargo nextest run` loads every core (`nix shell nixpkgs#stress-ng` is fine; no flake
   change). Write the failure rate before and after in the report. If the cause is not the hypothesis, stop and write
   what you found in the report; do not fix a different cause without a note to the user in this terminal.
2. **Fix at the correct layer**, smallest change. Preferred: a kitty answer (`CSI ? N u`) that comes after the wait
   turns the kitty protocol on at that point (the same state as an answer in time: push the flags at the next prompt),
   instead of being dropped. Keep the 50 ms wait, so the first prompt is not slower on a terminal that never answers.
   If a longer wait is the only correct fix, stop and ask the user (it changes the start time of every shell).
3. **Tests.** A row in the existing kitty test table that sends the answer late (after the prompt shows) and expects
   the push at the next prompt. No sleep longer than needed; no new test function if a row fits.

Not in this slice: other flaky tests, a change of `ESC_WAIT`, the test harness timeouts, the nix check layout.

Budget: source about 30 lines; test about 15 lines.

## Your role: one worker on dev-02

One worker, in the `tdm` space `pty-flake` on dev-02, branch `pty-flake`. Start no other agents. Commit and push the
branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-pty-flake.md`, then stop. Ask questions for the user in this terminal, one at a time. Git: a fix to an
earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main into
the branch. Make file edits with the Edit or Write tool, not shell heredocs. Quote paths in `rm`
(`rm -f -- "${d:?}"/x`) and put no command substitution in an `rm` line. Run long checks as
`cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line, never for a pattern that a clean run may not print.
Run tests that start psh in a pty through `~/.config/herdr-core/sigclear setsid -w`. Take turns on dev-02 gates with
`flock -o /tmp/pumice-gate.lock <cmd>` (never plain `flock`).

## Constraints

- No new crate, no flake input, no CI change. Do not edit AGENTS.md, docs/progress.md, docs/roadmap.md or `.github/`.
- Do not weaken, skip or delete a test, and do not raise a test timeout to make it pass.
- If you go over the budget, stop and ask the user with the numbers. If a check fails twice, stop and ask the user in
  this terminal.

## Done when

- The report gives the failure rate of the two tests under load before and after the fix (same load, same count).
- The new row was red before the fix and is green after; `cargo nextest run -p psh-editor` and
  `cargo nextest run -p psh --test interactive` pass; `make mutants` has zero missed in the critical modules.
- `nix build .#checks.x86_64-linux.test` passes once on dev-02. The branch is pushed.
