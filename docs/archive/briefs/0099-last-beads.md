# 0099: the last beads (Q6)

bd: psh-oqj, psh-tnf, psh-66m

## Goal

Zero open beads before the daily-drive trial (the user's goal). Q6 closes the beads that are left after the other slices.

## Beads

- **psh-oqj** (P3): dirstack: when the current folder is unavailable (removed, and `PWD` unset), `cd::current` gives empty
  bytes, `pushd` stores an empty entry, and `popd` drops it. Compare with zsh and bash. Do what they do (probably an
  error with status 1, or `.`), with a row.
- **psh-tnf** (P3): completion specs follow `git -C <dir>`, `make -f <file>` and `ssh -F <file>`. Now `git -C other
  checkout <Tab>` reads the branches of the current repository, `make -f Other.mk <Tab>` reads the default Makefile, and
  `ssh -F other.conf <Tab>` reads `~/.ssh/config`. Make each shipped spec read the folder or file that the flag names.
  Never run Makefile content (read the targets as text, as the spec does now). Rows for each, in the completion tests.
- **psh-66m** (P2): tests that fail under heavy load because of deadlines inside the tests, not because of psh. The bead
  lists them: `limits_end_a_run_or_a_command` (0.3 s limits, a `STALL` row that orders events with `sleep 1`, an rlimit
  row against its own 4 s check, 55 shells at once), `plugin_git_rows` and `git_checkout_completes_the_branches` (no first
  prompt within `PTY_WAIT`, 2 s), `a_fast_async_segment_skips_the_placeholder`, the posix case limit of 2 s in
  `run_case` (`crates/psh/tests/posix.rs`), and two smoosh trap cases that failed once. Also: when `timeout -s KILL`
  kills its own group, `timeout` dies by signal 9, so the "timed out" text (it checks exit 137) does not show. Make that
  text show for both forms.
  Rules: wait for events, not for time, where you can. Where a time is the feature under test (a 0.3 s limit), keep the
  limit and make the check wider (for example the check waits up to 10 times the limit for the end), and never make a
  check weaker than "the limit ends the run". `PTY_WAIT` can go up now that the nextest limit is 20 s. Ask the user
  before you make a row less strict in any other way.
  Proof: two `make test` runs at once, each in its own worktree (two `tdm` spaces, as Q1 did), 12 rounds from idle: give
  the pass count before and after.

## Budget

About 120 source lines and 150 test lines, net.

## Files to read

AGENTS.md, docs/review.md, docs/known-issues.md, spec/decisions/0006, 0007; `crates/psh/src/builtin/cd.rs` (or where
`cd::current` is), the shipped completion specs (`crates/psh/src/complete.lua` or the spec folder), `crates/psh/tests/`
(`limits`, `interactive.rs`, `posix.rs`, `common/`), docs/briefs/0090-test-reliability.md and its PR 90 for what Q1 did.

## Your role: one worker on dev-01

One worker, in the `tdm` space `q6-rest` on dev-01, branch `q6-rest`. Start no other agents. Commit and push the branch at each
green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-q6-rest.md`, then stop. Ask questions for the user in this terminal, one at a time. Other workers run at the
same time on other branches (the gate lock makes the gates take turns).

## Method

For each bead, in this order: reproduce it, write one red row (a suite case in `tests/posix/` or `tests/posix/ext/` for script
behavior, or a row in the Rust table of the area), see it fail for the expected reason, write the least code that makes
it pass, then run the tests of the area. One commit per bead (`fix(<area>): ...`, with the bead id in the body). Compare
with bash 5.3 (and zsh for zsh features) in the dev shell before you decide what is right. If a bead is already fixed on
main, or the bead is wrong, prove it with a row and say so in the report: do not change code for it.

## Constraints

- Change POSIX behavior on purpose only with a decision record (AGENTS.md). If a fix needs one, or bash and POSIX
  disagree, stop and ask the user.
- No new crate, no flake input, no new feature flag. No `pub` beyond `pub(crate)`. Use `#[expect]` with a reason, never
  `#[allow]`. Search for an existing function before you write one (`rg`).
- Other workers run on other branches at the same time. Touch only the files that your beads need. Do not reformat or
  rename code outside them.
- Mutants: zero missed in the critical modules that the diff touches (`.cargo/mutants.toml`).
- Never print the environment or a secret. Never use `sudo`. Never use `pkill -f`. Put scratch folders in `mktemp -d` only.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- If you go over the budget, stop and ask the user with the numbers. The user accepts up to +20% for fixes that a review
  finds. If a check fails twice, stop and ask the user in this terminal.

## Done when

- Each bead has a red and a green row, or a proof that it needs no change.
- On the branch, once: `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"`
  and `nix build .#psh` pass, and the branch is pushed.
- `make posix`, `make l2`, `make l3` and `make compat` run once at the end. Counts are the same as base or higher, and
  the report gives both.
- The report gives, per bead: the cause, the red and green rows, and the commit. It also gives the net source and test
  lines.
