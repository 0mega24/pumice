# 0141: test-only hooks need a test-only build (test-hooks, psh-uyl.2)

## Goal

`PSH_TEST_POLICY_ROOT` (`crates/psh/src/policy.rs` 757-764) and `PSH_TEST_PAUSE` (`crates/psh/src/shell.rs` about
1034) work in every build with `debug_assertions`. `make build` is a debug build. So a debug `rpsh` lets the user
choose a policy folder that the user owns: restricted mode is then not restricted. `debug_assertions` is a codegen
switch, not a build identity.

## Design (chosen)

- A non-default cargo feature `test-hooks` in `crates/psh/Cargo.toml`. Both hooks compile only with it
  (`#[cfg(feature = "test-hooks")]`). One `compile_error!` when the feature is on without `debug_assertions`, so a
  release package can never have it.
- The Makefile test targets that run tests needing the hooks (`test`, and any lane or mutants target that runs
  `restricted.rs` or the pause tests) pass `--features test-hooks`. Find every caller: `rg 'PSH_TEST_' crates tests
  Makefile .cargo`. `make build`, `make release`, the flake packages and `.#psh` do not set it. `.cargo/mutants.toml`
  may need the feature in its test args: check it. No `.github/` change: CI calls the make targets.
- Check that `make clippy` still sees the hook code (clippy with `--all-features`, or add the feature to the clippy
  line) so it is linted.
- Feature flags are build-system changes: the user approved this fix (2026-12-08, "fix all").

Red first: a test in `crates/psh/tests/restricted.rs` cannot see a build without the feature. Instead: before the
change, `cargo build -p psh` (no feature) then `PSH_TEST_POLICY_ROOT=<dir> target/debug/psh --profile p -c true` uses
the user's policy (show it); after, the same command says no policy file in `/etc/pumice`. Put both outputs in the
report. Then `make test` and `make mutants` (zero missed) pass with the feature on.

Budget: about 25 lines.

## Your role: one worker on dev-01

One worker, in the `tdm` space `test-hooks` on dev-01, branch `test-hooks`. Start no other agents. Commit and
push the branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your
report to `~/reports/build-test-hooks.md`, then stop. Ask questions for the user in this terminal, one at a time.
Git: a fix to an earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main
into the branch. Make file edits with the Edit or Write tool, not shell heredocs. Run long checks as
`cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line. Run tests that start psh in a pty through
`~/.config/herdr-core/sigclear setsid -w`.


## Constraints

- No new crate, no flake input, no `.github/` change. Do not edit AGENTS.md, docs/progress.md or docs/roadmap.md.
- Lean rules of AGENTS.md: search before you write, table tests through the existing helpers, delete what your
  change makes dead, stay in the budget (over it: stop and say why).
- Comments say why, never history (0007; `make comments`).
- Before you report, on dev-02: `make check MUTANTS_JOBS=8 && nix build .#psh` (take turns: `flock -o
  /tmp/pumice-check.lock make check ...`). On dev-01: affected tests, clippy and `make mutants`; the orchestrator runs
  the full gate.

## Done when

- The red test failed for the expected reason and is green now; the branch is pushed; the report gives the red and
  green output, the gate result and net source and test lines.
