# 0084: close the open points of Snappy S3

bd: psh-bgq (and two checks with no issue yet)

## Goal

Close what S3 (PR 82, decision 0046) left open, before D1 starts. Three points:

1. psh-bgq: when a hook's waited program exits on SIGINT at the deadline, another process in its group that ignores SIGINT
   keeps running. After the deadline fires, the whole group must end: SIGKILL to the group after the 500 ms grace, also when the
   leader has already exited. Case: in a hook, `psh.run([[sh -c 'trap "" INT; sleep 30 & wait']])` or a group where the leader
   dies on SIGINT and a child ignores it; after the stop, no process of that group is left.
2. `psh.spawn` helpers do not block SIGTERM across the fork, as the S3 fix does for async commands (the fork race: a SIGTERM
   sent right after fork was lost). Find out whether anything can send SIGTERM to a helper that early (`close`, a reload, the
   hook deadline, shell exit). If yes: use the same blocking and the same caught-TERM reset as `prompt.rs` (reuse that code; do
   not copy it), with a row that fails first (`PSH_TEST_PAUSE=fork` makes the window wide). If no: say why in the report, one
   line in 0046 "Limits", no code.
3. The first prompt with starship looked about 0.2 ms slower after S3 (higher in 8 of 9 back-to-back rounds, no cause found).
   Measure it so the answer does not depend on noise: instructions with `perf stat -e instructions:u` (or `valgrind
   --tool=callgrind` if perf is not allowed on the VM), base 0601180 against main 3994a0c, the bench's starship config, 20 runs
   each. If the count goes up by more than 1%, find the cause (callgrind diff of the two) and fix it if it is in S3 code and the
   fix is small. Otherwise report the numbers and close the point.

## Red first

Point 1 and point 2 (if code): rows only, one commit, failures quoted. Rows go in the existing tables in
`crates/psh/tests/interactive.rs` (`hook_limit_rows`, `async_rows`) through `tests/common/`. Then one `fix(lua)` commit per point.

Budget: 60 source lines net, 50 Rust test lines net. Over it: stop and ask with the numbers.

## Files to read

- AGENTS.md; docs/review.md; spec/decisions/0028, 0046
- `crates/psh/src/sys.rs` (the waits, `stop`, `block_signal`), `prompt.rs` (the async start with SIGTERM blocked), `helper.rs`
  (`psh.spawn`), `shell.rs` (`pause`), `crates/psh/tests/interactive.rs`, `bench/configs/`, `bench/first-prompt.py`

## Your role: one worker on dev-02

One worker, in the `tdm` space `snappy-close` on dev-02, branch `snappy-close`. Start no other agents. Commit and push the
branch at each green step; never push `main`. Do not run `bd sync` or write bd. Write your report to
`~/reports/build-snappy-close.md`, then stop. A question for the user goes in this terminal. No other worker runs.

## Constraints

- No new crate or feature, no flake input. No `pub` beyond `pub(crate)`. `#[expect]` with a reason, never `#[allow]`.
- sys.rs is a critical module: zero missed mutants. The local run can count a mutant as caught through an unrelated slow test
  (psh-5zi): check the sys.rs mutants of the diff with only `hook_limit_rows` and `async_rows`, in the PID namespace jail as
  `make mutants` does.
- Never print the environment or a secret. Never use `sudo`. Never use `pkill -f`. Scratch folders through `mktemp -d` only.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- Over the line budget, or a check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `snappy-close`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; `make bench LOWPRIO=0 && make bench-check` passes; the branch is pushed; the PR's CI is green.
- The report gives, for each point: what was found, the rows red and green (or why no code), the instruction counts for point 3,
  and net source and test lines.
