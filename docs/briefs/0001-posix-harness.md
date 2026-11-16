# 0001: POSIX test harness

bd: psh-2h0.1

## Goal

`make posix` runs three suites against a shell and prints the pass rate for each suite. The suites are the
yash POSIX tests, the smoosh tests and our own tests for each section of POSIX.1-2024 XCU chapter 2. The
shell under test is `target/debug/psh` by default, or the path in `PSH=`. The harness must work today, when
psh fails almost every test, and must give correct results when psh improves. To show that the harness is
correct, it must give a high pass rate for dash and yash.

## Files to read

- AGENTS.md
- spec/decisions/0005, 0006, 0007, 0008, 0018, 0020 (0020 is the harness decision; the orchestrator writes it
  before you start)
- flake.nix, Makefile, docs/v1-checklist.md
- The yash test runner: `tests/run-test.sh` and `tests/Makefile.in` in the yash source
- The smoosh test runner: `tests/shell_tests.sh` in the smoosh source

## Constraints

- Flake inputs (`flake = false`, pinned in `flake.lock`): `github:magicant/yash/2.61` and
  `github:mgree/smoosh/cc67dbe6a4953e51431997eac025b5e3f46c3d2d`. Do not copy any file from these repos into this repo (yash is
  GPL-2.0).
- The dev shell sets `PUMICE_YASH_TESTS` and `PUMICE_SMOOSH_TESTS` to the test folders in the store. The
  crane `checks.test` derivation sets the same two variables, so that Rust tests can read the corpus in
  `nix flake check`.
- Add `dash` and `yash` (nixpkgs) to the dev shell and to the `nativeCheckInputs` of `checks.test`.
- Own tests go in `tests/posix/<section>/<name>.sh`, for example `tests/posix/2.6.2/default-unset.sh`.
  Each test has `<name>.out` (expected stdout) and `<name>.status` (expected exit status). Stderr is not
  compared, because each shell has its own message text. A `<name>.stderr` marker file means "stderr must
  not be empty".
- Expected files are recorded from dash with `make posix-record`. They are never written by hand. If dash
  does not support a POSIX.1-2024 feature (for example `$'..'` or `;&`), record from yash and put the test
  name in `tests/posix/record-with-yash.txt`. If dash and yash give different results, the POSIX text
  decides: state the section and the reason in the test's first comment line.
- At least 3 own tests for each of these sections: 2.2, 2.3, 2.4, 2.5, 2.6.1-2.6.7, 2.7, 2.8, 2.9.1-2.9.5,
  2.10, 2.11, 2.12, 2.13, 2.14. Small, one behavior per test.
- Skip list: `tests/posix/skip.txt`, one test per line with the suite, test name and the POSIX section that
  shows the test is not POSIX. Start it empty. Add an entry only for a test that dash and yash both fail or
  that uses a feature outside POSIX.1-2024, and list each entry in your report.
- The runner is POSIX sh (`tests/posix/run.sh`), run with dash. Each test runs under `timeout 10`, so a psh
  that hangs does not stop the run. A test that times out is a failure.
- yash suite: only the POSIX test files (`*-p.tst`). Count passes per test case, as `run-test.sh` reports
  them. smoosh suite: count per test file.
- Output, one line per suite, then a total:
  `yash    1234/1300  94.9%` ... `total  ...`. Exit 0 only when every suite is at 100%.
- `make posix` is not part of `make check`, because psh fails it until M1 ends.
- The crane source filter must keep `tests/posix/**`, so that the corpus is in the Nix build source.
- Add a row for `make posix` and `make posix-record` to the AGENTS.md command table, and `tests/posix/` to
  the folder map.
- Do not touch `crates/`. Brief 0002 works on `crates/psh-syntax` at the same time.
- Commits: Conventional Commits, for example `test(posix): add harness and xcu 2 tests`.

## Done when:

- `nix develop -c sh -c 'make posix PSH="$(command -v dash)"'` prints the 4 lines. The own suite is 100%.
- `nix develop -c sh -c 'make posix PSH="$(command -v yash)"'` prints the 4 lines. The own suite is 100% and
  the yash suite is 100%.
- `cargo build && nix develop -c make posix` runs to the end in less than 10 minutes and prints the 4 lines
  (a non-zero exit is expected).
- `nix develop -c make posix-record && git status --porcelain tests/posix` prints nothing.
- `nix develop -c sh -c 'echo $PUMICE_YASH_TESTS $PUMICE_SMOOSH_TESTS'` prints two store paths that exist.
- `nix develop -c make check && nix build .#psh && nix flake check` pass.
- The report gives the pass rates for dash, yash and psh, and the full skip list with reasons.
