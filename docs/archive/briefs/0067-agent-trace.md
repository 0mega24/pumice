# 0067: agent trace (M5 A2)

bd: psh-0tq.2

## Goal

`--trace FILE` and `--trace-fd N` write one JSON line for each command that runs, as spec/decisions/0012 says:
`{"type":"cmd","argv":[...],"cwd":"...","start":<unix ms>,"dur_ms":n,"status":n}`. The schema is a contract. This is slice A2 of
the roadmap "M5 slices"; A1 (PR 63) gave `--agent` and `--json-errors`.

## Design

1. Options (main.rs `parse_options`, next to `--json-errors`): `--trace FILE` opens `FILE` for append (create, mode 0600), and
   `--trace-fd N` uses an open descriptor. Each is also valid without `--agent`. Both together, a second one, a file that can not be
   opened, or a descriptor that is not open: a usage error (A1 made usage errors JSON lines in JSON mode). The trace descriptor moves to
   a number of 10 or more with close-on-exec, as the other descriptors of the shell (copy how `redir` or `sys` saves descriptors), so a
   script and its programs do not see it; `--trace-fd N` keeps `N` open for the script only if the script asked for it (say what you
   chose).
2. One line for each simple command with a command word: a builtin, a function, a Lua command, a program. `argv` after expansion
   (bytes that are not UTF-8: say how they are written; the A1 JSON code has the same question, use its answer). `cwd` at the start.
   `start` from the wall clock in ms, `dur_ms` from a monotonic clock. `status` the exit status. Assignment-only commands and compound
   commands write no line. A function call writes its line after the commands inside it.
3. Put the clock and the write in one place, next to `trace` (exec.rs, the `set -x` output) in `run_simple`, so the special-builtin,
   builtin, function and program paths all pass it; no line for one path alone. Write each line with one `write` call, so the lines of
   the children of a pipeline (each one a forked process with the same descriptor) do not mix.
4. A trace that can not be written (full disk, closed pipe) does not stop the script; the first failure gives one `exec` error line.
5. No cost without the option: one check of an `Option` in `run_simple`. The bench of the repo (`bench/`, 10,000-line script) shows
   no change (within 2%, pinned to one core, as the report of PR 58 did).

## Red first

One commit with rows only, each failure quoted in the report. A Rust table test in `crates/psh/tests/cli.rs` (through `tests/common/`):
parse each trace line with `serde_json` and compare fields, not text (`start` and `dur_ms` as numbers that are present and in range):
`echo a`, a program (`true`), a failing program, a function with a command inside, a pipeline of two programs, a command in `$(...)`,
`cd /tmp; pwd` (cwd), `--trace-fd 3 3>file`, `--trace` with a file that can not be opened. Then one `feat(agent)` commit.

Not in scope: `--timeout`, `--cmd-timeout`, `--max-output`, `--rlimit` (A3a, A3b); a trace of compound commands; a change of the
`set -x` output.

Budget: 120 source lines net, 60 Rust test lines net. Over it: stop and ask with the numbers from
`git diff --numstat origin/main -- crates`.

## Files to read

- AGENTS.md; docs/review.md; docs/roadmap.md "M5 slices"; spec/decisions/0006, 0012, 0017, 0028
- `crates/psh/src/main.rs` (`parse_options`), `exec.rs` (`run_simple`, `trace`), `shell.rs` (`json_error`, `Options`), `sys.rs`
  (descriptors, clocks), `redir.rs` (saved descriptors), `crates/psh/tests/cli.rs` (`json_error_lines`), `bench/`

## Your role: one worker on dev-02

One worker, in the `tdm` space `agent-trace` on dev-02, branch `agent-trace`. Start no other agents. Commit and push the branch at
each green step; never push `main`. Do not run `bd sync` or write bd. Write your report to `~/reports/build-agent-trace.md`, then stop.
A question for the user goes in this terminal. No other worker runs. Do not merge `main` unless the orchestrator asks.

## Constraints

- Copy the repo patterns and search (`rg`) before you add a helper. No helper for one caller. Keep the code small.
- No new crate, no flake input, no lock change. No `pub` beyond `pub(crate)`. `#[expect]` with a reason, never `#[allow]`. `unsafe`
  only in `sys.rs`.
- Plain `psh`, `psh -c` and scripts do not change. `make posix` stays yash-m1 4009/4009, smoosh target 153/153 and 5/5, own all. L2,
  L3, compat do not go down.
- Zero missed mutants in the critical modules (0028).
- Never print the environment or a secret. Comparison scripts run with `env -i PATH="$PATH" HOME=/nonexistent`. Never use `pkill -f`.
- Scratch folders through `mktemp -d` only, removed with `rm -rf "${d:?}"`.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- Over the line budget, or a check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `agent-trace`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; the branch is pushed.
- `make posix`, `make l2`, `make l3`, `make compat` once at the end, counts before and after in the report; the bench before and after.
- The Proof cell of the checklist line "`--agent` defaults, JSON errors, trace" in docs/v1-checklist.md names the trace test too.
- A recording (docs/review.md): `docs/evidence/agent-trace.tape` with the settings of `agent-core.tape`: a short script under
  `psh --agent --trace-fd 3 3>&1` (a builtin, a program, a pipeline, a failing command). Read the transcript end and the last frame
  yourself.
- The report gives red and green, the choices of design point 1 and 2, the differences from 0012 (if any), net source and test lines.
