# 0113: is the first prompt with a config slower since L2?

## Goal

`make bench-check` failed twice on dev-02 at the M7 close. Against `bench/baseline.json` (commit 1ebc35e, "new
baseline after l2"), main gives:

| Measure | Baseline | Main, run 1 | Main, run 2 |
|---|---:|---:|---:|
| `first_prompt_ms` (psh, bench/configs) | 4.23 | 5.32 | 6.81 |
| `first_prompt_heavy_ms` | 10.58 | 14.23 | 15.05 |
| zsh with its config (same runs) | 119.15 | 155.59 | 174.34 |
| fish with its config (same runs) | 46.85 | 53.15 | 62.86 |

Every budget of 0017 is met by far (100 ms). zsh and fish are slower too, so the machine may have changed. The user
wants psh investigated first: find out if psh got slower, and if yes, where, and fix it.

## Design

1. **A/B on one machine, one session.** Build `target/release/psh` of 1ebc35e and of `origin/main` (two worktrees or
   two copies of the binary) and run `bench/first-prompt.py` for both, alternating, with the same count (at least 3
   rounds of 30), on a quiet dev-02 (`LOWPRIO=0`, load below 2 before each round). Also `start` (`psh -c true`) and the
   `start_to_the_first_prompt` test. Report mean and sd of each.
2. **No real difference** (inside the noise of the rounds): stop there. Commit nothing but the report; the
   orchestrator records a new baseline.
3. **psh is slower:** find the commit with `git bisect` between 1ebc35e and main on the first-prompt measure (a small
   script that builds release and runs `first-prompt.py` with enough runs). Then profile the slow path (`perf record` of
   one start with the heavy config, or `psh` timings: the `timings` builtin, `crates/psh/src/builtin/timings.rs`).
   Fix the cause at the correct layer, with the smallest change. Common suspects: work at startup that should be lazy
   (0017: plugins and completion specs load on first use), a new Lua table or prelude part built at each start, a file
   read or a `stat` per start, the first-start hint (`script.rs`) or the example-config checks.
4. **Proof.** The A/B rerun after the fix: the first prompt with config is back inside 20% of the baseline. If the fix
   needs a behavior change, a new crate, or more than the budget, stop and ask the user in this terminal.

Not in this slice: a new baseline file (the orchestrator does it), changes to `bench/` scripts or the gate, other
measures.

Budget: source about 60 lines (only if a cause is found).

## Your role: one worker on dev-02

One worker, in the `tdm` space `perf-prompt` on dev-02, branch `perf-prompt`. Start no other agents. Commit and push
the branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-perf-prompt.md`, then stop. Ask questions for the user in this terminal, one at a time. Git: a fix to
an earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main into
the branch. Make file edits with the Edit or Write tool, not shell heredocs. Quote paths in `rm`
(`rm -f -- "${d:?}"/x`) and put no command substitution in an `rm` line. Run long checks as
`cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line, never for a pattern that a clean run may not print.
Run tests and benches that start psh in a pty through `~/.config/herdr-core/sigclear setsid -w`. Take turns on dev-02
with `flock -o /tmp/pumice-gate.lock <cmd>` (never plain `flock`). `git bisect`: end it with `git bisect reset`.

## Constraints

- No new crate, no flake input, no CI change. Do not edit AGENTS.md, docs/progress.md, docs/roadmap.md, `.github/`,
  `bench/` or `bench/baseline.json`.
- Do not weaken, skip or delete a test.
- Before you commit a fix: `make quick`, `cargo nextest run -p psh` (or the affected test files), and `cargo clippy -p
  psh --all-targets -- -D warnings`. Then `make mutants` once at the end.
- If you go over the budget, stop and ask the user with the numbers. If a check fails twice, stop and ask the user in
  this terminal.

## Done when

- The report has the A/B table (1ebc35e against main: mean, sd and rounds) and says if psh got slower.
- If it did: the commit that made it slower, the profile that shows why, the fix, and the A/B table after the fix.
  The tests above pass and the branch is pushed.
