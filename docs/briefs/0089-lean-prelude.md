# 0089: the Lua prelude costs less at start (L1, psh-n98)

bd: psh-n98

## Goal

The first prompt got slower in M6: `first_prompt_ms` is 5.06 ms against the baseline 4.09 and the bench limit 5.11. The cause is
measured (PR 83): the Lua parser is about half of all user instructions to the first prompt (`luaY_parser` 2.47M of 4.88M),
and S3 made the prelude larger. The user chose to fix this before D3. Target: the first prompt with a config well under
4.09 ms again, and at least 30 % fewer user instructions to the first prompt than main.

Write decision record `spec/decisions/0049-lean-prelude.md` first, in one `docs(spec)` commit: what was measured, the choice
and why, what it changes in the build. (The roadmap now gives 0049 to L1 and 0050 to D3.)

## Design

Measure first, with `perf stat -e instructions:u` (as PR 83 did: release build, 20 runs, `bench/first-prompt.py`, the starship
and the heavy configs), and callgrind for where the parser time goes: the prelude, `COMPLETE`, `PLUGIN`, `LOADER`, the
integrations, a user's `config.lua`. Then take the first of these that reaches the target, in this order (smallest change
first), and say in 0049 why the ones before it did not:

1. **Load less at start.** Parts of the prelude and of the embedded chunks that most shells do not use before the first
   prompt (for example `psh.async` and the hook limit, the IPC hook, the completion and plugin chunks) are compiled at their
   first use, as S1 did for `plugin.lua`. A stub in `psh` that loads its chunk on first access is the pattern to copy. No
   change of behavior or of the Lua API; errors keep their place names.
2. **Bytecode at build time.** A `build.rs` compiles the embedded chunks with the same Lua (mlua `vendored`, as a
   build-dependency with the same version and features) and strips debug info only where error places do not need it; the shell
   loads the bytes. First check that mlua's safe `Lua::new` can load a binary chunk that psh made (it must not open binary
   loading for user code: `load` from Lua stays text only). This is a build-system change: it needs this decision record and
   adds the build time of a second Lua to the report. The static musl builds must still build (`nix build .#psh-static-x86_64`
   and `.#psh-static-aarch64`).

A runtime cache of bytecode on disk is not in scope (files to trust, a cache to keep fresh).

## Red first

The behavior must not change, so the guard is the existing tests (all of `crates/psh/tests`, the Lua API rows) plus one new row
if a lazy stub is added: a Lua error in a lazily loaded part still names its place (`=psh.async:<line>` or as now). The speed
proof is the instruction count, before and after, in the report.

Budget: 120 source lines net (Rust and embedded Lua), 30 Rust test lines net. Over it: stop and ask with the numbers.

## Files to read

- AGENTS.md; docs/review.md; spec/decisions/0001, 0006, 0007, 0017, 0045, 0046; docs/progress.md lines of S1 and PR 83
- `crates/psh/src/lua.rs` (`PRELUDE`, `state`, the embedded chunks), `loader.lua`, `plugin.lua`, `complete.lua`,
  `bench/first-prompt.py`, `bench/configs/`, `flake.nix` (the static packages)

## Your role: one worker on dev-02

One worker, in the `tdm` space `lean-prelude` on dev-02, branch `lean-prelude`. Start no other agents. Commit and push the
branch at each green step; never push `main`. Do not run `bd sync` or write bd. Write your report to
`~/reports/build-lean-prelude.md`, then stop. A question for the user goes in this terminal. No other worker runs.

## Constraints

- No new runtime crate, no flake input. A build-dependency on mlua (option 2) is allowed by this brief. No `pub` beyond
  `pub(crate)`. `#[expect]` with a reason, never `#[allow]`.
- The Lua API, error texts and places, `--agent`, restricted mode and script mode do not change. Script mode still never reads
  `config.lua` (0003).
- `make posix` stays yash-m1 4009/4009 and own all; smoosh, L2, L3, compat do not go down.
- Mutants: zero missed in the critical modules (if the change touches one). The local run can count a mutant as caught through
  an unrelated slow test (psh-5zi): check those with only the related tests.
- Never print the environment or a secret. Never use `sudo`. Never use `pkill -f`. Scratch folders through `mktemp -d` only.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/`, `.github/` or
  `bench/baseline.json` (L2 takes a new baseline).
- Over the line budget, or a check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `lean-prelude`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass (and both static builds if option 2); `make bench LOWPRIO=0 && make bench-check` passes; the branch is pushed; the PR's
  CI is green.
- `make posix`, `make l2`, `make l3`, `make compat` once at the end, counts before and after in the report.
- The report gives the instruction counts (psh alone, with starship, heavy) on main and on the branch, the bench numbers, the
  callgrind top of the parser before and after, the option taken and why, net source and test lines.
- No recording: nothing a user sees changes.
