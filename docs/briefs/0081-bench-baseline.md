# 0081: a fresh bench baseline and a plugin-heavy bench config (Snappy S1)

bd: psh-8ql, psh-7ui.3 (epic psh-7ui)

## Goal

`make bench-check` must guard the speed of psh again, also with many plugins. Today it fails on `prompt_ms`: its baseline
(`bench/baseline.json`) is from M3 (first prompt 3.06 ms); M3 closed at 3.66, M4 at 3.80, M5 at 3.95 (docs/progress.md). Find out
where the time went, fix what is a real regression, then record a new baseline. Add a plugin-heavy psh config to the bench, so a
slow plugin path shows up in `bench-check`.

## Design

1. Drift: build the release `psh` at the commit of the baseline (`git log -- bench/baseline.json`), at the M3, M4 and M5 exits
   (docs/progress.md names them; find their merge commits), and at `origin/main`, and measure `start to the first prompt` (the
   bench's own measure) for each on dev-02 with `LOWPRIO=0`, the same way, 3 runs each. A table in the report. Where a step is
   more than 0.2 ms: profile it (`perf record` on the first prompt, or `strace -c`, through the `perf` skill) and name the cause.
   - A cause that is a mistake (work at start that can be lazy, a needless read, a repeated parse): fix it in this branch, with
     a test or a bench number that shows it. Budget below.
   - A cause that is a feature that must run at start: keep it, name it in the report.
2. Baseline: after 1, record the new `bench/baseline.json` with `make bench LOWPRIO=0` on dev-02 (3 runs, take the middle one
   of `prompt_ms`), in its own commit, with the table of 1 in the message body.
3. Plugin-heavy config: `bench/configs/config-heavy.lua` (+ a `pshrc` part if needed): the reference `config.lua`, plus starship,
   zoxide and fzf through `psh.use` (they are in the bench shell), plus five local Lua plugins in `bench/configs/plugins/` loaded
   with `psh.plugin` from local git folders that the bench makes (each with a command, a completion and a hook, and a lazy
   trigger as plugin.lua allows), plus 30 abbreviations and 20 completion specs. Measured as "first prompt with config, psh
   heavy" in `bench/first-prompt.py`, put in `summary.json` as `first_prompt_heavy_ms`, and checked by `bench-check` like
   `first_prompt_ms` (20% and 0.2 ms over the baseline, and the 100 ms budget). No new tool in the bench shell (no flake change).
4. Not in S1: the profile command (S2), async hooks (S3).

## Your role: one worker on dev-02

One worker, in the `tdm` space `snappy-bench` on dev-02, branch `snappy-bench`. Start no other agents. Commit and push the branch
at each green step; never push `main`. Do not run `bd sync` or write bd. Write your report to `~/reports/build-snappy-bench.md`,
then stop. A question for the user goes in this terminal. No other worker runs. Benchmarks: take the gate lock
(`flock -o /home/omega24/tmp/m4-gate.lock`) around each `make bench`, so no other build runs at the same time.

## Constraints

- No new crate, no flake change (the bench shell stays as it is). The Makefile may change only in its bench targets, and only if
  `bench-check` needs it; say so in the report.
- A fix of a regression is red-green: a bench number before and after, and a test when the behavior can be tested.
- Budget: 80 Rust source lines net for fixes (0 if there is no real regression), bench files as needed (Python, Lua, shell).
  Over it: stop and ask.
- Never print the environment or a secret. Never use `sudo`. Never use `pkill -f`. Scratch folders through `mktemp -d` only.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when

- The drift table and its causes are in the report; each real regression is fixed or named.
- `make bench LOWPRIO=0 && make bench-check` pass on dev-02 with the new baseline and the heavy config; the output is in the
  report.
- If Rust changed: `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and
  `nix build .#psh` pass. Else `make quick`.
- The branch is pushed and the PR's CI is green. The report gives the numbers, the differences from this brief (if any) and net
  lines.
