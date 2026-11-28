# 0073: a load timeout must not catch a mutant (psh-8f3)

bd: psh-8f3

## Goal

Under `make check MUTANTS_JOBS=8` on dev-02, a test that is slow only because of load passes the 5 s nextest timeout of
`.config/nextest.toml`; nextest fails it, and cargo-mutants counts the mutant as caught. In PR 68 two `policy.rs` mutants with no row
were "caught" this way in two gates (CI found them). Make a mutant count as caught only when a test fails because of the mutant,
then find the mutants of the critical modules that only a timeout caught, and kill them with rows.

## Design

1. A nextest profile `mutants` in `.config/nextest.toml`, used only by cargo-mutants (`.cargo/mutants.toml`
   `additional_cargo_test_args`: `--profile mutants`). Its timeouts are long enough that load does not reach them (for example
   `slow-timeout = { period = "30s", terminate-after = 2 }`; measure the slowest test under `MUTANTS_JOBS=8` and say the number),
   and the cargo-mutants timeout (`--timeout` or `timeout_multiplier` in mutants.toml) still ends a mutant with an endless loop.
   `make test` keeps the 5 s profile. Copy the comment style of the files (why, not history).
2. Then the audit: `cargo mutants` on the critical modules (`examine_globs`) with the new profile, once, on dev-02 (`make
   mutants-all` or `cargo mutants -f <glob>` per module, `-j 6`). Take turns with the gate lock (`flock -o
   /home/omega24/tmp/m4-gate.lock`). It can take hours: run it with `hc`-safe output to a log in `~/tmp`, and say the time.
3. Each `MISSED` mutant: a row that kills it, in the existing table of its module (lean rules: a row, not a test function). An
   equivalent mutant: list it with one sentence why, do not add an exclusion (an exclusion needs a decision record and the user).

## Red first

The red is the audit list itself: the `MISSED` lines of step 2, quoted. Commit the config first (`test(mutants): ...` or
`build(mutants): ...`), then one `test(...)` commit for each module with new rows.

Budget: config about 15 lines; rows about 60 Rust test lines net, no source change. Over it, or more than 15 missed mutants: stop
and ask with the list.

## Your role: one worker on dev-02

One worker, in the `tdm` space `mutants-timeout` on dev-02, branch `mutants-timeout`. Start no other agents. Commit and push at each
green step; never push `main`. Do not run `bd sync` or write bd. Write your report to `~/reports/build-mutants-timeout.md`, then
stop. A question for the user goes in this terminal.

## Constraints

- You may edit `.config/nextest.toml` and `.cargo/mutants.toml` for this brief. Not the Makefile or `.github/` (ask first).
- No source change, no new crate. AGENTS.md rules. Never use `pkill -f`. A test never leaves a process running; after the audit,
  check for processes left behind (psh-rk2) and kill them by PID only.
- Never print the environment or a secret. Scratch folders through `mktemp -d`, removed with `rm -rf "${d:?}"`.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md or docs/roadmap.md.

## Done when

- `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass once on the branch; the branch is pushed.
- The report gives: the slowest test under load and the chosen timeouts; the audit command, its time and its totals for each module
  (caught, missed, unviable, timeout); each missed mutant and its row; the equivalent ones; net test lines.
