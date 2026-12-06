# 0082: the `timings` builtin, where start and hook time goes (Snappy S2)

bd: psh-7ui.1 (epic psh-7ui)

## Goal

A user with many plugins must see what makes the shell slow, without guessing: like zsh's `zprof`, but always on. The builtin
`timings` (the user's choice of name and form) prints where the start went and which hooks are slow. When a hook passes its
budget at the prompt, the shell says so once.

Write decision record `spec/decisions/0045-timings.md` first, in one `docs(spec)` commit: what is recorded, the budgets, the
warning, the output formats. (The roadmap had 0045 for the D1 value model; D1 takes the next free number then.)

## Design

1. Recorded always, in an interactive shell only (script mode stays as it is), with one clock read (`Instant`) before and after
   each step; no allocation in the hot path beyond a fixed-size store:
   - Start: the Lua prelude, `config.lua` as a whole, `.pshrc` as a whole, each `psh.plugin` and `psh.use` load (also a lazy
     load later: when and what triggered it), the first prompt (the time from `main` to the first draw).
   - Hooks: each run of each hook (event, the plugin or file and line that registered it, duration). Keep the last 64 runs and,
     for each hook, the count, the total and the slowest run.
   - Prompt segments: sync segments per draw; async segments from start to reply.
2. `timings` prints a table, slowest first within each part (start, plugins, hooks, segments), in ms with two decimals, with the
   share of the first prompt for the start part. `timings --json` prints the same as one JSON object. `timings --reset` clears the
   hook and segment numbers. Other options: usage error, status 2. In a non-interactive shell: an error, status 1.
3. Warning: a hook run, or a sync segment, that takes longer than 50 ms (0045 may choose another number, with the reason; 0017
   budgets a redraw at 16 ms) writes one line before the next prompt: `psh: hook <event> from <where> took <n> ms (timings)`.
   Once per hook per session. `psh.opt.timings_warn = false` turns it off.
4. Not in S2: async hooks and a time limit (S3); a per-line profile of `config.lua` (blocks and plugins are enough, say so in
   0045).

## Red first

One commit with rows only, each failure quoted in the report. Pty tests through `crates/psh/tests/common/` (a table): `timings`
lists the start parts and a plugin of a local git folder (as the bench configs do); a lazy plugin appears after its trigger;
a hook that sleeps 80 ms (`psh.hook("prompt", ...)` with a busy loop or `os.execute("sleep 0.08")`) gives the warning once and is
first in the hooks part; `--json` parses and has the same parts; `--reset`; a usage error; `psh.opt.timings_warn = false`; in
script mode an error. Unit rows only for pure logic (the store of the last 64 runs).

Then one `feat(timings)` commit.

Budget: 200 source lines net (Rust and embedded Lua together), 100 Rust test lines net. Over it: stop and ask with the numbers.

## Files to read

- AGENTS.md; docs/review.md; docs/roadmap.md "M6 slices" (S1-S3); spec/decisions/0003, 0006, 0007, 0010, 0015, 0017, 0028
- `crates/psh/src/lua.rs` and its embedded Lua (`plugin.lua`, `loader.lua`, the hook code: `host.fire`), `prompt.rs` (segments),
  `main.rs` (start order), `builtin.rs` (the builtin table), `crates/psh/tests/interactive.rs`, `tests/common/mod.rs`,
  `bench/configs/` (local plugin folders)

## Your role: one worker on dev-02

One worker, in the `tdm` space `snappy-timings` on dev-02, branch `snappy-timings`. Start no other agents. Commit and push the
branch at each green step; never push `main`. Do not run `bd sync` or write bd. Write your report to
`~/reports/build-snappy-timings.md`, then stop. A question for the user goes in this terminal. No other worker runs.

## Constraints

- No new crate or feature, no flake input. No `pub` beyond `pub(crate)`. `#[expect]` with a reason, never `#[allow]`.
- Speed is the point: `make bench LOWPRIO=0 && make bench-check` (under the gate lock) must pass, with the first prompt, the heavy
  config and the redraw numbers before and after in the report.
- Plain `psh`, `psh -c`, scripts, `--agent` and restricted mode do not change. `make posix` stays yash-m1 4009/4009 and own all;
  smoosh, L2, L3, compat do not go down.
- Mutants: zero missed in the critical modules (if the change touches one). The local run can count a mutant as caught through
  an unrelated slow test (psh-5zi): check those by hand or with only the related tests.
- Never print the environment or a secret. Never use `sudo`. Never use `pkill -f`. Scratch folders through `mktemp -d` only.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- Over the line budget, or a check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `snappy-timings`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; the bench passes; the branch is pushed; the PR's CI is green.
- `make posix`, `make l2`, `make l3`, `make compat` once at the end, counts before and after in the report.
- A checklist line for `timings` (add it under M6 in docs/v1-checklist.md, "Snappy: `timings` shows start, plugin and hook time;
  slow hook warning") with its Proof cell.
- A recording (docs/review.md): `docs/evidence/timings.tape`: a config with the bench's heavy plugins, `timings`, a slow hook and
  its warning. Read the transcript end and the last frame yourself.
- The report gives red and green, the bench numbers, the differences from this brief (if any), net source and test lines.
