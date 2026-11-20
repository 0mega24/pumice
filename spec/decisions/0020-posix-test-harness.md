# 0020: POSIX test harness

Status: accepted, 2026-11-16. Changed 2026-11-16: smoosh target. Changed 2026-11-20: no triage of tests that dash and yash both fail; yash cases with `-i` or `-m` count
for M2.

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
  `target/debug/psh`) and prints the pass rate of each suite. It exits 0 only at 100% on all suites.
- Each test runs under `timeout 10`. A timeout is a failure.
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

smoosh target:

- dash and yash do not pass all of smoosh (about 80% and 79%). The smoosh part of the M1 exit check is: psh
  passes each smoosh test that dash or yash passes.
- `tests/posix/smoosh-ref.txt` lists these tests. `make posix-record` writes it from dash and yash. It is
  never written by hand.
- A smoosh test that both dash and yash fail is out of scope: no `skip.txt` entry and no bd task, unless a
  reference shell passes it later. The gate is `smoosh-ref.txt` only.
- `make posix` prints the smoosh pass rate on the target list and on the full suite.

## Consequences

- A suite update is a change to `flake.lock` and must not lower the pass rate without a reason in the commit.
