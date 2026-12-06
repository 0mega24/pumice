# 0069: agent output cap (M5 A3b)

bd: psh-0tq.2

## Goal

The last limit of spec/decisions/0012: `--max-output BYTES` for each command. This is slice A3b of the roadmap "M5 slices"; A1, A2
and A3a (PR 65: `--timeout`, `--cmd-timeout`, `--rlimit`) are merged.

## Design (the user chose point 3)

1. Option (main.rs `parse_options`, next to `--cmd-timeout`), also valid without `--agent`. `BYTES` is a positive integer. A bad value
   or a second `--max-output` is a usage error (a JSON line in JSON mode, as A1 made it).
2. Scope: each simple command that runs a program, as `--cmd-timeout` (a builtin, a function and `exec` are not capped; write it in
   0012). Only output that reaches the shell's own standard output is counted: not a redirection to a file, not a pipe to the next stage
   of a pipeline (the last stage is counted). Standard error is not capped: the error lines go there. Write both in 0012.
3. At the cap: the program's standard output is a pipe that the shell reads and copies to its own standard output. After `BYTES` bytes
   the shell writes no more output, closes the pipe, and writes one marker line on standard output (`psh: output cut at BYTES bytes`,
   after a newline if the cut output did not end with one). The program gets `SIGPIPE` on its next write, as with `| head -c BYTES`;
   the status is the program's (141 for `SIGPIPE`). The shell writes one JSON error line of kind `limit` (text `psh: output cut at
   BYTES bytes` on standard error when not in JSON mode). The trace line (A2) has the status of the program.
4. The copy: in the wait that the shell already does for the program (A3a `sys::run_until` and its `meanwhile`, or the wait loop of
   `run_program`): `poll` the pipe and the wait together, no thread. Copy how A3a waits. Say your choice in the report. It must work
   with `--cmd-timeout` and `--timeout` (a timeout still ends a capped program), and with the traced pipeline stage of A2.
5. No cost without the option: one check of an `Option`; the program keeps the shell's standard output (a terminal stays a terminal).

## Red first

One commit with rows only, each failure quoted in the report. Rust table rows in `crates/psh/tests/cli.rs`, in or next to
`limits_end_a_run_or_a_command` (through `tests/common/`): `--max-output 5 -c 'printf 1234567890'` (output `12345`, the marker, the
JSON line), `yes` (ends at once, 141), output under the cap (unchanged, no marker, no error), `> file` and a pipe stage not counted,
a builtin (`echo`) not capped, with `--cmd-timeout` on a program that writes at the cap and then sleeps, with `--trace`, bad values.
Each row with a time bound that fails rather than hangs. Then one `feat(agent)` commit.

Not in scope: a cap for standard error, for builtins, for the whole run; interactive mode.

Budget: 120 source lines net, 50 Rust test lines net. Over it: stop and ask with the numbers from
`git diff --numstat origin/main -- crates`.

## Files to read

- AGENTS.md; docs/review.md; docs/roadmap.md "M5 slices"; spec/decisions/0006, 0012, 0028
- `crates/psh/src/main.rs` (`parse_options`), `sys.rs` (`run_until`, `end_by`, `stand_in`), `exec.rs` (`run_program`, the trace,
  `CMD_TIMEOUT`), `shell.rs` (`json_error`), `crates/psh/tests/cli.rs`, `crates/psh/tests/common/mod.rs` (`adopt_orphans`)

## Your role: one worker on dev-02

One worker, in the `tdm` space `agent-output` on dev-02, branch `agent-output`. Start no other agents. Commit and push the branch at
each green step; never push `main`. Do not run `bd sync` or write bd. Write your report to `~/reports/build-agent-output.md`, then stop.
A question for the user goes in this terminal. No other worker runs. Do not merge `main` unless the orchestrator asks.

## Constraints

- Copy the repo patterns and search (`rg`) before you add a helper. No helper for one caller. Keep the code small.
- No new crate, no flake input, no lock change; a new `nix` or `libc` feature is a dependency change: ask first. No `pub` beyond
  `pub(crate)`. `#[expect]` with a reason, never `#[allow]`. `unsafe` only in `sys.rs`.
- Plain `psh`, `psh -c` and scripts do not change. `make posix` stays yash-m1 4009/4009, smoosh target 153/153 and 5/5, own all. L2,
  L3, compat do not go down.
- Zero missed mutants in the critical modules (0028). A test that starts a busy program (`yes`, a loop) gives it `--rlimit cpu=5` or a
  timeout, so that a mutant can not leave it running (psh-rk2).
- Never print the environment or a secret. Comparison scripts run with `env -i PATH="$PATH" HOME=/nonexistent`. Never use `pkill -f`.
  A test never leaves a process running.
- Scratch folders through `mktemp -d` only, removed with `rm -rf "${d:?}"`.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- Over the line budget, or a check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `agent-output`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; the branch is pushed.
- `make posix`, `make l2`, `make l3`, `make compat` once at the end, counts before and after in the report.
- The Proof cell of the checklist line "Limits: run timeout, command timeout, output cap, rlimits" names the output cap rows too.
- A recording (docs/review.md): `docs/evidence/agent-output.tape` with the settings of `agent-timeouts.tape`: a capped `printf`, a
  capped `yes`, output under the cap. Read the transcript end and the last frame yourself.
- The report gives red and green, the choice of design point 4, the differences from 0012 (if any), net source and test lines.
