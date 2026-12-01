# 0091: a lean pass on the M6 code and a new bench baseline (L2)

bd: none (roadmap slice L2)

## Goal

The user is concerned that M6 makes pumice bloated and slow. Since main 211583d, the snappy slices (S1 to S3) and the data slices
(D1a to T1) added about 2,300 Rust source lines. L2 makes that code smaller and does not change behavior. Then it records
a new bench baseline for D3 and later slices to compare against.

Target: at least 230 Rust source lines net fewer (about -10 % of what M6 added), in the files below. Each deletion must be
proved safe (see "Method"). No new feature, no API change, no change to output.

## Where to look

Rust source added since 211583d, largest first (count without tests):

- `crates/psh/src/data.rs` (993 lines: values, readers, writers, data commands, the table).
- `crates/psh/src/prompt.rs` (+322: async hooks, the hook limit), `crates/psh/src/builtin/timings.rs` (319),
  `crates/psh/src/sys.rs` (+205), `crates/psh/src/lua.rs` (+175), `crates/psh/src/assist.rs` (+263: data highlight and
  completion), `crates/psh/src/subst.rs` (+96), `crates/psh/src/exec.rs` (+60).
- The test files of these modules: copied test bodies become one table (AGENTS.md lean rules). Test lines may go down;
  a test row that proves a behavior a user sees stays.

What to look for (the `code-cleanup` skill, "Redundant code"): two functions that do one job (for example the CSV, TSV
and SSV writers, or the table and the JSON-lines fallback that walk values the same way), helpers with one caller that only
forward, branches that cannot run, conversions back and forth between the same types, copies of a rule that has a home
already (the theme styles, the time limits, the error texts), and the async hook state kept in two places.

## Method

1. Baseline first: `tokei` of `crates/*/src` without tests, `make test` and the suite counts on base `0d2037d`.
2. One idea per commit (`refactor(<area>): ...`), with the proof in the body (for example "no caller after X"). Build
   and run the tests of the area after each one (`nix develop -c cargo nextest run -p psh --features data` with a
   filter). If a commit breaks something, revert it. Do not fix forward.
3. Do not change a test and the code it tests in the same commit. Never weaken or delete a test to make a commit pass.
   A test that only covered deleted dead code goes with that code, and the report names it.
4. Speed: no change may add work to a hot path (the table walk, the reader loops, the prompt wait). Where the lean form
   is also faster (fewer copies or allocations), say so with a number. Do not micro-optimize without a measurement.
5. Bench last, on the final head, with the machine as quiet as `uptime` allows:
   `make bench LOWPRIO=0 && make bench-check` against the old `bench/baseline.json` first (it must pass). Then copy
   `target/bench/summary.json` to `bench/baseline.json` in its own commit (`perf(bench): new baseline after l2`), with the
   old and new numbers in the body.

## Your role: one worker on dev-02

One worker, in the `tdm` space `lean-pass` on dev-02, branch `lean-pass`. Start no other agents. Commit and push the
branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-lean-pass.md`, then stop. Ask questions for the user in this terminal, one at a time. No other worker runs.

## Constraints

- No behavior change: output, error texts, exit codes, the Lua API, `--agent` JSON, restricted mode, the `|>` commands
  and their options stay as they are. Code that you do not understand stays, and the report lists it as "possibly
  unused" with the evidence (Chesterton's fence).
- No new crate, no flake input, no new feature flag, no new module or trait. No `pub` beyond `pub(crate)`. Use
  `#[expect]` with a reason, never `#[allow]`.
- The minimal build (no `data` feature) must still build and pass: `make check` covers both builds.
- `make posix` must stay at yash-m1 4009/4009 and own all pass. The smoosh, L2, L3 and compat counts must not go down.
- Mutants: zero missed in the critical modules that the diff touches.
- Never print the environment or a secret. Never use `sudo`. Never use `pkill -f`. Put scratch folders in `mktemp -d` only.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
  Only the baseline commit edits `bench/baseline.json`.
- Budget: net source lines must be negative, and at least -230 is the target. If you find less than -150 after a full
  pass, stop and ask the user, with what you found and why the rest must stay.
- If a check fails twice, stop and ask the user in this terminal.

## Done when

- On branch `lean-pass`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and
  `nix build .#psh` pass, the bench check above passes, and the branch is pushed.
- `make posix`, `make l2`, `make l3` and `make compat` run once at the end. The report gives the counts before and after.
- The report gives the net source and test lines per file (`tokei` before and after), each idea with its proof, what
  stayed as "possibly unused", and the old and new bench numbers.
- No recording: nothing that a user sees changes.
