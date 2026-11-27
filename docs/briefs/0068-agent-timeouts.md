# 0068: agent timeouts and rlimits (M5 A3a)

bd: psh-0tq.2

## Goal

The limits of spec/decisions/0012 except the output cap: `--timeout SECS` for the whole run, `--cmd-timeout SECS` for each command,
and `--rlimit cpu=N,as=N,nofile=N`. This is slice A3a of the roadmap "M5 slices"; A1 (PR 63) and A2 (PR 64) are merged. `--max-output`
is A3b.

## Design

1. Options (main.rs `parse_options`, next to `--trace`), each also valid without `--agent`. `SECS` is a positive decimal number
   (fractions allowed, as `timeout(1)`). A bad value, a second one of the same option, or an unknown `--rlimit` name is a usage error
   (a JSON line in JSON mode, as A1 made it).
2. `--rlimit`: `setrlimit` on the shell at start, before any script runs, so every child inherits it. `cpu` in seconds, `as` in
   bytes, `nofile` a count; soft and hard limit both. Use the resource table of `builtin/limits.rs` (`ulimit`); no second table.
3. `--timeout SECS`: when the time is over, the shell ends the run, as 0012 says: `SIGTERM` to the process group of the run, `SIGKILL`
   to it after 2 seconds if a process is left, then exit status 124 and one JSON error line of kind `timeout` (in JSON mode; text
   `psh: timeout` else). It must end a script that waits for a program (`sleep 100`), a builtin that waits (`read`, `wait`), and a loop
   of builtins only (`while :; do :; done`). The shell itself must not die of its own `SIGTERM`.
4. `--cmd-timeout SECS`: the same for each simple command that runs a program: when its time is over, the program and its children
   get `SIGTERM`, then `SIGKILL` after 2 s; that command has status 124 and gives one `timeout` error line; the script goes on (and
   `errexit` applies, as for any status). A builtin or a function has no command timeout (say so in the report and in 0012 if 0012 does
   not say it).
5. A process group for this: without job control, the children are in the shell's group, and a signal to the group reaches the shell.
   Choose the smallest correct way (for example: the shell ignores `SIGTERM` while it ends the group; or each command of
   `--cmd-timeout` gets its own group) and say why in the report. The waiting child shell of a traced pipeline stage (A2,
   `sys::stand_in`) ignores `SIGTERM` while it waits: a timeout must still end its program, and the trace line must have status 124.
6. One timer: a deadline checked where the shell already wakes up (the wait loops in sys.rs, `trap::run_pending` in loops and in
   `read`), with `SIGALRM` (or `timer_create`) to wake a blocked wait. Copy how traps and `sys::take_signal` work; no thread.
7. No cost without the options: one check of an `Option`.

## Red first

One commit with rows only, each failure quoted in the report. Rust table rows in `crates/psh/tests/cli.rs` (through `tests/common/`):
`--timeout 0.3 -c 'sleep 5'` (status 124, ends within about 2.5 s, the JSON line), `--timeout 0.3` with `read` from a pipe that stays
open, with `while :; do :; done`, with a program that ignores `TERM` (`sh -c 'trap "" TERM; sleep 5'`: the `SIGKILL` after 2 s);
`--cmd-timeout 0.3 -c 'sleep 5; echo next'` (124, `next` runs), with `errexit` under `--agent`, with `--trace` (the line has 124);
`--rlimit nofile=16` (a script that opens 20 files fails), `cpu=1` (a busy loop ends with `SIGXCPU`), `as=` small (an allocation
fails); bad values. Each row with a time bound that fails rather than hangs. Then one `feat(agent)` commit.

Not in scope: `--max-output` (A3b); timeouts in interactive mode; a timeout for a builtin or function.

Budget: 150 source lines net, 70 Rust test lines net. Over it: stop and ask with the numbers from
`git diff --numstat origin/main -- crates`.

## Files to read

- AGENTS.md; docs/review.md; docs/roadmap.md "M5 slices"; spec/decisions/0006, 0012, 0028
- `crates/psh/src/main.rs` (`parse_options`), `sys.rs` (`wait_pid`, `stand_in`, signals, `take_signal`), `builtin/trap.rs`
  (`run_pending`), `builtin/limits.rs`, `builtin/jobs.rs` (process groups), `exec.rs` (`run_program`, the trace), `shell.rs`
  (`json_error`), `crates/psh/tests/cli.rs`

## Your role: one worker on dev-02

One worker, in the `tdm` space `agent-timeouts` on dev-02, branch `agent-timeouts`. Start no other agents. Commit and push the branch
at each green step; never push `main`. Do not run `bd sync` or write bd. Write your report to `~/reports/build-agent-timeouts.md`, then
stop. A question for the user goes in this terminal. No other worker runs. Do not merge `main` unless the orchestrator asks.

## Constraints

- Copy the repo patterns and search (`rg`) before you add a helper. No helper for one caller. Keep the code small.
- No new crate, no flake input, no lock change; a new `nix` feature is a dependency change: ask first. No `pub` beyond `pub(crate)`.
  `#[expect]` with a reason, never `#[allow]`. `unsafe` only in `sys.rs`.
- Plain `psh`, `psh -c` and scripts do not change. `make posix` stays yash-m1 4009/4009, smoosh target 153/153 and 5/5, own all. L2,
  L3, compat do not go down.
- Zero missed mutants in the critical modules (0028).
- Never print the environment or a secret. Comparison scripts run with `env -i PATH="$PATH" HOME=/nonexistent`. Never use `pkill -f`.
  A test never leaves a process running: each one that starts `sleep` ends it.
- Scratch folders through `mktemp -d` only, removed with `rm -rf "${d:?}"`.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- Over the line budget, or a check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `agent-timeouts`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; the branch is pushed.
- `make posix`, `make l2`, `make l3`, `make compat` once at the end, counts before and after in the report.
- The Proof cell of the checklist line "Limits: run timeout, command timeout, output cap, rlimits" names the tests (write "A3a; output
  cap in A3b").
- A recording (docs/review.md): `docs/evidence/agent-timeouts.tape` with the settings of `agent-trace.tape`: `--timeout` on `sleep`,
  `--cmd-timeout` with the next command running, and `--rlimit nofile`. Read the transcript end and the last frame yourself.
- The report gives red and green, the choice of design point 5, the differences from 0012 (if any), net source and test lines.
