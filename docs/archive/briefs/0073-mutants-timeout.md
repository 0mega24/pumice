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

## Part 2: a jail for mutant runs (the user's choice, 2026-11-28)

The first audit ended the whole user session on dev-02 twice: the `sys.rs` mutants `replace pid -> i32 with -1` (and `0`, `1`,
`ppid`, `Child::id`) make psh signal pid -1, which reaches every process of the user, also `systemd --user` and other projects'
agents. The user approved a Makefile change: each test of a mutant run is in its own PID namespace.

State on this branch (read the commits): `a43a1de` the nextest profile `mutants`; `9e35429` `MUTANTS_RUNNER` (a Cargo target runner
`unshare --user --map-current-user --pid --fork --mount-proc` for the targets `mutants` and `mutants-all` only, when the host can make
the namespace); `8acc21c` sccache starts before `ulimit -v` (a server that starts under the limit can not start rustc).

The open problem: with the runner, the baseline fails 32 of 163 tests with `command must start: ... No such file or directory`
(`tests/common/mod.rs:83`), so no mutant is tested. Probe script: `~/tmp/jail2.sh` on dev-02 (it runs only the pid mutants).

1. Make the tests pass under the runner (look at `--mount-proc` and the mount namespace first; `--pid --fork` alone may be enough
   if `/proc` is not needed, or `--mount-proc` may hide a mount). Show with the probe that each pid mutant is caught or missed by
   a test, never by a dead run, and that the session lives (`systemctl --user show -p ActiveEnterTimestamp default.target` is the
   same before and after).
2. Then the audit of part 1, as a systemd user unit, never in an hc terminal or `hc exec` alone (hc ends what it starts):
   `systemd-run --user --unit=pumice-mutants-audit --collect --working-directory=$PWD -p StandardOutput=append:<new log>
   -p StandardError=append:<new log> bash -lc 'flock -o /home/omega24/tmp/m4-gate.lock make mutants-all MUTANTS_JOBS=6'`. Wait on
   `systemctl --user is-active`, read the results from `target/mutants-all/mutants.out`.
3. Rows for each missed mutant, as in part 1. The 11 known from the 883 mutants that ran: `arith.rs:472`, `glob.rs:58, 101, 127,
   203, 206`, `pattern.rs:136` (two), `265, 356, 357`.

Rules for part 2:

- Never run a mutant of `sys.rs` (or `make mutants`, `make mutants-all`) outside the jail. If the jail can not be made to work,
  stop and ask.
- Never print the environment: an error of `sccache` or `nix develop` can quote every variable, with secrets. Filter each log line
  that you show (`grep -v -i -E 'password|token|secret|key='`), and quote only the lines that you need.
- Budget: Makefile about 12 lines in total, rows about 80 Rust test lines net, no source change. Over it: stop and ask.
