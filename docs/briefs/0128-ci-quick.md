# 0128: CI quick wins C1, C2, C6 (Pumice Lean Plan, wave 1)

## Goal

Make a warm PR CI run faster with the smallest changes to `flake.nix` and `.github/workflows/ci.yml`. Baseline (run
47553753283): job `nix` 5m52s (deps 44 s, release build 1m26s, release test build and run about 1m50s), job `check`
3m52s. The user approved this slice when they started the Lean Plan; the merge still needs their word.

## Work

1. C1, the `nix` job runs the whole test suite a second time. `mkPsh` in `flake.nix` uses `craneLib.buildPackage`
   without `doCheck = false`, so `nix build .#psh` runs `cargo test --release`. The `check` job runs the same tests
   with nextest. Set `doCheck = false` in `mkPsh` (the static builds at `flake.nix:157` already do it). Then delete
   what that makes dead in `mkPsh` (`nativeCheckInputs`, the corpus variables), but only if no other output or check
   uses them: `rg` for each name. The dev shell keeps the corpus (`mkDevShell`), so `make compat` and `make posix`
   still run in `check`. Say in the report if a `nix flake check` output needs the test run, and keep it there.
2. C2, the post step of `mozilla-actions/sccache-action` is red on every run. Find the cause from the logs
   (`gh run view <id> --log`; filter with `grep -v -i -E 'password|token|secret|key='`). Measure the hit rate on
   two runs (`sccache --show-stats` at the end of `make check`). Choose the smallest correct fix: a fix of the
   setting, or removal of the GHA backend if its hit rate is low. Do not add a new cache service or a new backend:
   a runner-local cache goes through the nixmox session, not this slice. Give the numbers before and after.
3. C6, `make test` and `clippy-data` build the test binaries more than once (`Makefile:113-121`). Measure the time of
   each build in one `make check` run. Change it only if one build can serve two steps and the minimal build (no
   `data` feature) is still built and tested (AGENTS.md contract). Otherwise report the numbers and change nothing.

Budget: about 60 changed lines. Over it: stop and say why.

## Your role: one worker on dev-02

One worker, in the `tdm` space `ci-quick` on dev-02, branch `ci-quick`. Start no other agents. Commit and push the
branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-ci-quick.md`, then stop. Ask questions for the user in this terminal, one at a time. Git: a fix to
an earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main
into the branch. Make file edits with the Edit or Write tool, not shell heredocs. Run long checks as
`cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line. Run tests that start psh in a pty through
`~/.config/herdr-core/sigclear setsid -w`. Gates on dev-02 take turns: `flock -o /tmp/pumice-gate.lock <cmd>`.

To see CI timings, push the branch and open no PR: the orchestrator opens the PR. If you need a CI run, ask in this
terminal; the orchestrator opens a draft PR. Read runs with `gh run list --branch ci-quick` and `gh run view`.

## Constraints

- `flake.lock` and `Cargo.lock` stay unchanged. No new crate, no flake input, no new action.
- Never print the environment or a secret. Do not edit AGENTS.md, docs/progress.md or docs/roadmap.md.
- If a change touches how secrets or caches leave the runner (a cache backend, a token), stop and ask: the
  orchestrator asks a security consultant first.
- Before you report: `make quick`, `nix build .#psh -L`, and `make check MUTANTS_JOBS=8` on dev-02.
- If a check fails twice, stop and ask the user in this terminal.

## Done when

- `nix build .#psh` runs no tests and its time is in the report (cold and warm).
- The sccache step is green, or removed with the hit-rate numbers that show why.
- C6: the build times, and the change or the reason for no change.
- The commands above pass; the branch is pushed; the report gives net lines.
