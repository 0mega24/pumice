# 0165: CI in half the time (ci-half)

## Goal

A code PR's CI goes from about 2 min 30 s wall to at most 75 s; a docs-only PR to at most 40 s. Same checks, same
`ci-passed` gate.

Measured on run 51874895337 (main, 2026-12-26):

- Every lane (`quick`, `lint`, `test`, `mutants`) spends 52 to 67 s in `nix develop` copying the same 173 store paths
  from cache.nixos.org. `make quick` itself takes 1 s. This is the main cost.
- `test`: 22 s compile, 20 s nextest, a second 10 s build and 2 s of tests.
- `nix` job (main and dependency PRs): 2 min 23 s.

## What to try, in this order, measuring each

1. The dev-shell closure from the Actions cache instead of cache.nixos.org (for example
   `nix-community/cache-nix-action`, pinned by SHA like the other actions), keyed on `flake.lock`. Only runs on `main`
   save caches; pull requests only restore (t3code does this so PR caches never evict main's).
2. If a restore is still slow: a smaller CI shell (`devShells.ci` in `flake.nix`) with only what the lanes run, no
   man pages or interactive tools; `make` targets unchanged. Check the closure size with `nix path-info -rS`.
3. `quick` folded into the `lint` lane (one fewer dev-shell setup; it takes 1 s), unless the docs-only path then
   gets slower than 40 s.
4. Checkout: shallow where the lane needs no history (`quick`, `lint`, `test`); `mutants` and `changes` keep the base.
5. Only if `test` is still the longest lane: split nextest in two with `--partition count:N/2`.

Look at t3code's CI for the patterns (`gh api repos/pingdotgg/t3code/contents/.github/workflows/ci.yml`): change
detection, main-only cache saves, parallel checks in one job. Do not copy their paid runners: we stay on GitHub's
`ubuntu-24.04`. Load the `ci` skill.

## Constraints

- This brief overrides `_worker.md` on two points: you may change `.github/` and `flake.nix` (no new flake input
  unless the cached action needs none; a `flake.lock` change only through `nix flake lock`, quote the command).
- Every lane still runs the same make target as locally: a green `make <target>` means a green job.
- Keep `zizmor` and `actionlint` clean (`make quick`).
- Write the timings table (before and after per lane, three runs each, cold and warm cache) in the report and in the
  head comment of `ci.yml` in one line.

## Your role

One worker on the laptop (the dev VMs' token cannot push `.github/`), topic `ci-half`. No `cargo build` on the laptop:
CI is the test bench. Open a draft PR only when you want a run without the full gate, then mark it ready; every push
triggers a run (`gh run watch`). The rules for every worker: [`_worker.md`](_worker.md); the gate here is
`make quick` plus green CI runs, not `make check`.

## Done when

- Three green runs on the final commit, each code PR run at most 75 s wall; a docs-only PR at most 40 s.
- The report has the table and the run ids; the branch is pushed with a PR open and ready.
