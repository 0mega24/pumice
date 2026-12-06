# 0083: async hooks and a time limit for slow hooks (Snappy S3)

bd: psh-7ui.2 (epic psh-7ui)

## Goal

A slow integration must never block the prompt. A hook hands slow work to `psh.async`, and the shell stays usable while the
command runs. A hook that still blocks the shell after 1 s is stopped. The user chose this form: `psh.async` and a 1 s stop.

Write decision record `spec/decisions/0046-async-hooks.md` first, in one `docs(spec)` commit: the API, when the callback runs,
the wait before a command, the time limit and why 1 s. (The roadmap names 0045 and 0046 for D1 and D3; they take the next free
numbers. Do not edit the roadmap.)

## Design

1. `psh.async(argv, fn)`: starts `argv` (a list of strings) like the command of an async prompt segment: its own process group,
   standard output on a pipe, output capped at the same 64 KiB, killed with SIGTERM then SIGKILL as there. When it ends, the
   shell calls `fn(out, code)` at the prompt (in the editor wait, as async segments are) and redraws if `fn` changed the prompt.
   Interactive mode only; elsewhere `psh.async` is an error, as other interactive-only functions are.
2. One running command per place: a new `psh.async` from the same hook (or the same file and line outside a hook) ends the older
   one first, so fast `cd`s do not pile up. The key is the `host.from` place that S2 added.
3. Before a command runs (Enter on a line, before `pre_exec`), the shell waits for each running `psh.async` command up to the time
   limit, then calls its `fn`, so a command never runs with the old environment of direnv or mise. A command still running at the
   limit is ended, and the shell writes one line: `psh: async <where> took over 1 s: ended`.
4. Time limit for sync hooks: a hook (any event) still running after 1 s is stopped like Ctrl-C: Lua code fails at the next check
   (extend `watch`, the instruction hook, with a deadline; one `Instant` compare per check, no new thread), and a child that the hook
   waits on (`psh.run`) gets SIGINT. The stop counts as one failure of the hook (3 turn it off, as now). The S2 warning stays as it
   is. Async segments, `psh.spawn` helpers and the `exit` hook keep their own rules.
5. `crates/psh/integrations/direnv.lua` and `mise.lua` move to `psh.async`; their behavior at a command does not change (item 3).
   The time of a `psh.async` command shows in `timings` as an async segment does, under its place.
6. Not here: hooks that are coroutines; a user option for the 1 s (say in 0046 why not now).

Reuse the async segment code in `prompt.rs` (`Commands`, `Command`, `start`, the reap and kill code): a `psh.async` command is a
`Command` with a callback in place of a segment number. Do not copy that code, and do not add a second store.

## Red first

One commit with rows only, each failure quoted in the report. Pty rows in `crates/psh/tests/interactive.rs` through
`tests/common/` (a table): a `cd` hook with `psh.async({"sh", "-c", "sleep 0.3; echo x"}, fn)` gives the prompt at once and `fn`
sets a variable later with no key typed; Enter right after the `cd` waits and the command sees the variable; two fast `cd`s run
one command; an async command over 1 s is ended with the line; a sync hook with a busy Lua loop is stopped after about 1 s with
an error and the prompt comes back; a sync hook in `psh.run("sleep 5")` is stopped; `psh.async` in a script is an error; direnv
with a fake `direnv` on `PATH` that sleeps 0.3 s (as `integration_rows` does) no longer blocks the prompt and still sets the
variable before the next command.

Then one `feat(lua)` commit.

Budget: 220 source lines net (Rust and embedded Lua together), 120 Rust test lines net. Over it: stop and ask with the numbers.

## Files to read

- AGENTS.md; docs/review.md; spec/decisions/0006, 0007, 0010, 0015, 0017, 0028, 0045
- `crates/psh/src/lua.rs` (the embedded Lua: `host.fire`, `psh.spawn`, `host.prompt`; Rust: `fire`, `watch`, `unwind`, the
  `call` table with `start` and `spawn`), `prompt.rs` (the async segment commands), `builtin/timings.rs`,
  `crates/psh/integrations/direnv.lua`, `mise.lua`, the editor wait (`Host::sources`, `woke`), `crates/psh/tests/interactive.rs`
  (`prompt_rows`, `integration_rows`, `timings_rows`), `tests/common/mod.rs`

## Your role: one worker on dev-02

One worker, in the `tdm` space `snappy-async` on dev-02, branch `snappy-async`. Start no other agents. Commit and push the
branch at each green step; never push `main`. Do not run `bd sync` or write bd. Write your report to
`~/reports/build-snappy-async.md`, then stop. A question for the user goes in this terminal. No other worker runs.

## Constraints

- No new crate or feature, no flake input. No `pub` beyond `pub(crate)`. `#[expect]` with a reason, never `#[allow]`.
- Speed: `make bench LOWPRIO=0 && make bench-check` (under the gate lock) must pass, numbers before and after in the report.
  If a number moves by more than 0.2 ms, compare base and branch back to back (`bench/first-prompt.py 60`, 3 rounds).
- Plain `psh`, `psh -c`, scripts, `--agent` and restricted mode do not change. `make posix` stays yash-m1 4009/4009 and own all;
  smoosh, L2, L3, compat do not go down.
- Mutants: zero missed in the critical modules (if the change touches one). The local run can count a mutant as caught through
  an unrelated slow test (psh-5zi): check those by hand or with only the related tests.
- Never print the environment or a secret. Never use `sudo`. Never use `pkill -f`. Scratch folders through `mktemp -d` only.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- Over the line budget, or a check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `snappy-async`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; the bench passes; the branch is pushed; the PR's CI is green.
- `make posix`, `make l2`, `make l3`, `make compat` once at the end, counts before and after in the report.
- A checklist line under M6 in docs/v1-checklist.md: "Snappy: `psh.async` for hooks; a 1 s limit for sync hooks", with its Proof
  cell. Update the direnv row of the integrations line if its proof changes.
- A recording (docs/review.md): `docs/evidence/async-hooks.tape`: a slow fake direnv on `cd`, the prompt at once, the variable
  set before the next command, and a slow sync hook that is stopped. Read the transcript end and the last frame yourself.
- The report gives red and green, the bench numbers, the differences from this brief (if any), net source and test lines.
