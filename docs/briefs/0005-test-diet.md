# 0005: Test diet

bd: psh-2h0.15

## Goal

Apply the test style of spec/decisions/0024 to all tests. The tests check the same behavior or more,
with far fewer lines. No change to code under `crates/*/src/` except moving unit tests out of it.

Two jobs, one per crate. They touch different files and run at the same time:

- 0005.1 `psh-syntax`: a tree printer and table tests.
- 0005.2 `psh`: the own POSIX suite in nextest, executor cases moved to the suite, shared helpers.

## Files to read (both jobs)

- AGENTS.md, docs/known-issues.md, spec/decisions/0006, 0007, 0020, 0024
- The test files of your crate, and the source modules they test

## Rules (both jobs)

- Each behavior that a test checks before must be checked after: in a table row, a suite case or a
  remaining Rust test. Do not delete a check because it is hard to move. List it in your final message.
- A table is a `const` or `let` array of rows and one loop. A failed row panics with its input
  (`assert_eq!(got, want, "{src:?}")`). One row is one line where `rustfmt` permits.
- Unit tests of a module move to a sibling file: `#[cfg(test)] mod tests;` in `foo.rs` and the tests in
  `foo/tests.rs`. Make them tables where it is natural.
- No new crate (no `insta`, no `assert_cmd`). No change to lints, `Makefile` targets other than the one
  that 0005.2 names, `flake.nix`, AGENTS.md, docs/progress.md, docs/model-routing.md.
- Do not change behavior. If a test shows a bug, do not fix it: file it with
  `bd create "<title>" --deps discovered-from:psh-2h0.15` and keep the test as it is.

## Proof that the tests did not get weaker

The orchestrator runs `make mutants-all` on `main` before the jobs start and keeps the list of missed
mutants. At the end it runs `make mutants-all` on the combined branch. The missed list after must not have
an entry that the list before does not have (compare by file, function and mutation, not by line).

## Done when (each job, once, at the end)

- `nix develop -c cargo nextest run -p <your crate>` passes, and `make lint` passes.
- Your final message gives: the Rust line count of your crate's tests before and after, the number of
  `#[test]` functions before and after, and each check that you could not move (with the reason).
