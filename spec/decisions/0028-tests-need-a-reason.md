# 0028: Each test needs a reason; mutants only in critical modules

Status: accepted, 2026-11-22. Changes the test quality part of 0006.

## Context

0006 needs zero missed mutants in each changed line. A mutant that no test kills makes the worker add
a test, so the Rust tests grew line by line (3,700 test lines for 9,000 source lines). Many of them
test what the POSIX suites test already. The goal is to test behavior, not each line.

## Decision

- A test has one of two reasons:
  - Behavior that a user sees: a POSIX suite case (data, recorded from dash or yash) or a test of the
    binary in `crates/psh/tests/`.
  - An invariant of a critical module that the suites do not reach well (unit tests in its
    `tests.rs`).
- Critical modules: the parser (`crates/psh-syntax/src/parse/`), arithmetic (`arith.rs`), field
  splitting (`field.rs`), patterns and globs (`pattern.rs`, `glob.rs`), redirections (`redir.rs`) and
  the system layer (`sys.rs`, and `session.rs`, which ends processes). A bug there gives wrong data, a wrong file or a wrong descriptor with
  no error. The restricted policy and the IPC socket become critical when they exist.
- Zero missed mutants applies only to the critical modules. `examine_globs` in `.cargo/mutants.toml`
  is the list. `make mutants` and `make mutants-all` test only those files.
- Other code has no unit test when a suite case covers its behavior. A test that only checks a line
  works the way it is written gets deleted.

## Consequences

- `make check` is faster: fewer mutants, fewer tests.
- A bug outside the critical modules is found by a suite case or not at all. A missing case is added
  when the bug is found, as a suite case.
- A change to the list of critical modules needs a decision record.
