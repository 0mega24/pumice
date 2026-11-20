# 0013: M1 exit triage

bd: psh-2h0.10, psh-2h0.11

## Goal

Make the M1 exit check measurable and list the work that is left. M1 is done when psh passes 100% of
the set in decision 0008 (yash POSIX tests, smoosh, own), with the smoosh target of decision 0020. The own
suite is at 100%. smoosh is at 72.6% of the full suite, and yash at 15.5% of its test cases, but we do not
know yet how much of that gap is psh and how much is the harness or tests outside POSIX.

This brief finds that out and fixes nothing in psh except psh-2h0.11. The psh bugs that it finds get bd
tasks and later briefs.

## Your role: one worker on dev-02

You are one worker, in the `tdm` space `2h0.10` on dev-02. You start no other agents. Commit on branch
`2h0.10` and push it (`git push -u origin 2h0.10`) at each green step. Never push `main`. Use bd on
dev-02 as normal (`bd sync` at start and end). Write your report to `~/reports/build-2h0.10.md`, then
stop. A question for the user goes in this terminal.

## Files to read

- AGENTS.md, docs/known-issues.md, spec/decisions/0008, 0020, 0024
- `tests/posix/run.sh`, `tests/posix/record.sh`, `tests/posix/skip.txt`, `Makefile` (targets `posix`,
  `posix-record`)
- The yash test runner `$PUMICE_YASH_TESTS/run-test.sh` and the smoosh test layout
  (`$PUMICE_SMOOSH_TESTS/shell/`)
- `crates/psh/src/dollar.rs` (for psh-2h0.11)

## Plan (do these in order; do not redesign the harness)

1. smoosh target list (0020). `record.sh` runs every smoosh test with dash and with yash, the same way
   `run.sh` runs it with psh, and writes `tests/posix/smoosh-ref.txt`: the tests that dash or yash
   passes, sorted. `run.sh` prints the smoosh pass rate on that list and on the full suite. Move the code
   that runs one smoosh test into one function that both scripts use, so the pass rule has one source.
2. Reference rates. Run the full `make posix` with `PSH` set to dash, then to yash, and give the yash
   and smoosh rates of each. If dash or yash is far below 100% on the yash POSIX tests, find out why
   (harness, or tests that need yash-only features) before step 4.
3. smoosh triage (psh-2h0.10). For each smoosh test that both dash and yash fail: a `skip.txt` entry with
   the reason and the POSIX section, when the test uses a feature outside POSIX.1-2024 or its expected
   output is wrong; otherwise one bd task (v1 work, label `v1`, not under psh-2h0). List each decision in
   the report. Ask the user in this terminal before you add more than 10 skip entries.
4. psh failure groups. For the smoosh target list and the yash POSIX tests, group the tests that psh
   fails by cause (for example "`echo` escapes", "`$LINENO`", "harness: no tty"). Read enough failures
   to find each cause; run the small case by hand with psh and dash. For each group: one bd task under
   psh-2h0 with the cause, a 1-3 line reproduction, the dash output, the number of tests, and 2-3 test
   names. Groups with fewer than 3 tests can share one task.
5. psh-2h0.11: `$'..'` decodes `\u` and `\U` to UTF-8 as dash does (red-green, a suite case recorded
   from yash if dash has no `$'..'`).

Not in this brief: fixes for the psh bugs of step 4 (later briefs); a change of the pass rule or the
timeouts; `make posix` in `make check`.

## Tests (0024 style)

- The harness has no tests of its own; check it by its output: the dash and yash rates of step 2 must be
  stable over two runs.
- psh-2h0.11: suite cases in `tests/posix/2.2`, added to `must-pass.txt`.

## Constraints

- No new crate. Change psh source only for psh-2h0.11.
- `skip.txt` entries follow 0020: only for a feature outside POSIX.1-2024 or a wrong expected output.
  Never skip a test because psh fails it.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, `flake.nix`, `.config/` or
  `.github/`. The Makefile only if `posix-record` needs a new step.
- A check that fails twice: stop and ask the user in this terminal.

## Done when:

- On branch `2h0.10`, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass. The branch is pushed.
- `make posix` prints the smoosh rate on the target list. `tests/posix/smoosh-ref.txt` is recorded.
- Every smoosh test that dash and yash both fail has a `skip.txt` entry or a bd task.
- `~/reports/build-2h0.10.md` has: the rates of psh, dash and yash on each suite; the triage table of
  step 3; the failure groups of step 4 with their bd ids, sorted by test count; and an estimate of the
  work left for M1 (number of briefs).
