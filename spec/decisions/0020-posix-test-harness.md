# 0020: POSIX test harness

Status: accepted, 2026-11-16. Changed 2026-11-16: smoosh target. Changed 2026-11-20: no triage of tests that dash and yash both fail; yash cases with `-i` or `-m` count
for M2. Changed 2026-11-22: yash cases that yash reports as skipped do not count; job-control tests of
smoosh and yash count for M2; the exit status of `make posix` is the M1 exit check.

## Context

0008 defines "100% POSIX" as a pass on the yash POSIX tests, the smoosh tests and our own XCU chapter 2 tests.
0006 says that expected output is recorded from dash. The suites need a pinned source, a runner and rules for
skips, so that the pass rate can not be made higher by a change to the tests.

## Decision

Sources:

| Suite | Source | Pin | Unit counted |
|---|---|---|---|
| yash | flake input `github:magicant/yash`, `flake = false`, files `tests/*-p.tst` | tag 2.61 | test case |
| smoosh | flake input `github:mgree/smoosh`, `flake = false`, files `tests/shell/*.test` | cc67dbe6a4953e51431997eac025b5e3f46c3d2d | test file |
| own | `tests/posix/<section>/<name>.sh` in this repo | | test file |

- No file from the yash or smoosh repos is copied into this repo (yash is GPL-2.0).
- `PUMICE_YASH_TESTS` and `PUMICE_SMOOSH_TESTS` are the `tests/` folders of the two sources (smoosh test
  files are in `tests/shell/`). The dev shell and the crane test derivation set them. Rust tests
  read the corpus through these variables.
- `dash` and `yash` from nixpkgs are in the dev shell and in the test inputs as reference shells.

Own tests:

- Each test has `<name>.out` (stdout) and `<name>.status` (exit status). Stderr is not compared, because the
  message text is not specified by POSIX. A `<name>.stderr` marker means "stderr must not be empty".
- `make posix-record` writes the expected files from dash. A feature that dash does not have is recorded from
  yash and listed in `tests/posix/record-with-yash.txt`. Expected files are never written by hand.
- If dash and yash differ, the POSIX text decides, and the test's first comment line names the section.

Runner:

- `tests/posix/run.sh`, POSIX sh, run with dash. `make posix` runs it against `PSH` (default
  `target/debug/psh`) and prints the pass rate of each suite. It exits 0 only when `yash-m1`, `target` and
  `own` are at 100% (the M1 exit check); the M2 lines have their own gate at the M2 exit.
- Each test runs under a 10 s limit. A timeout is a failure. The yash, smoosh and own cases run in
  parallel (`PSH_POSIX_JOBS`, default `nproc`); a smoosh case that fails runs once more alone, because
  `kill -s 0 $(($$+5))` depends on free process IDs.
- `make posix` is not in `make check` until the M1 exit check passes.

Skips:

- `tests/posix/skip.txt`: suite, test and the POSIX section that shows the test is outside POSIX.1-2024.
- A skip is permitted only when the test uses a feature outside POSIX.1-2024, or when the POSIX text shows the
  expected output is wrong. The orchestrator approves each entry.

yash scope:

- About 9,100 of the 11,079 yash cases start the shell as an interactive shell or with job control (`-i`
  or `-m`; most are the generated `sig*-p` cases). Interactive mode and job control are M2 work. These
  cases count for the M2 exit check, not for M1. The M1 exit check needs 100% of the other yash cases.
- `make posix` prints the yash pass rate of both parts. A case that runs the shell with `+i` or `+m` (not
  interactive, no job control) is an M1 case.
- A case that yash's own harness reports as `SKIPPED` (its prerequisite is a yash-only feature, and dash
  skips it too) is not counted in pass or total.
- A case that yash marks as a known failure of yash (`-f`) and that psh passes is a pass: the test text is
  the POSIX behavior, and yash does not have it yet.
- Yash cases that need job control but start the shell with no `-i` or `-m` count for M2. `yash_m2` in
  `run.sh` names them (`builtins-p.tst:344`).
- A yash file whose cases are all M2 (`yash_m2_files` in `run.sh`, about 50 files; `sigstop3-p` alone takes
  320 s) runs only when `PSH_POSIX_SUITES` holds `m2` (`PSH_POSIX_SUITES="yash smoosh own m2"`). Without
  it, the `yash-m2` line says the M2 files did not run. `bg-p` and `fg-p` hold one M1 case each; without
  `m2` their `-m` cases are blanked.

smoosh target:

- dash and yash do not pass all of smoosh (about 80% and 79%). The smoosh part of the M1 exit check is: psh
  passes each smoosh test that dash or yash passes.
- `tests/posix/smoosh-ref.txt` lists these tests. `make posix-record` writes it from dash and yash. It is
  never written by hand.
- A smoosh test that both dash and yash fail is out of scope: no `skip.txt` entry and no bd task, unless a
  reference shell passes it later. The gate is `smoosh-ref.txt` only.
- A target test that needs job control or an interactive shell counts for M2, as the yash `-i` and `-m`
  cases do. `smoosh_m2` in `run.sh` names them (`builtin.jobs`, `builtin.kill.jobs`,
  `builtin.readonly.assign.interactive`, `sh.monitor.bg`, `sh.monitor.fg`).
- `make posix` prints the smoosh pass rate on the full suite, and on the target list for M1 (`target`)
  and for M2 (`target-m2`).

## Consequences

- A suite update is a change to `flake.lock` and must not lower the pass rate without a reason in the commit.
