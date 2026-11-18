# 0024: Lean lints, format and test style

Status: accepted, 2026-11-18. Changes 0006 and 0007.

## Context

After S1 the workspace had 10,672 lines of Rust: 4,480 in `src` and 6,154 in tests. About 2,350 source
lines are code; the rest is docs, blank lines and braces. Measurements showed where the extra lines came
from:

- `missing_docs` forced a doc comment on each public field and variant (`/// The first pipeline.` on
  `first: Pipeline`). With the global rule "all members commented, with a blank line around each", this
  made 446 doc lines in `src`. 0007 permits `///` only when the name and types do not tell the reader.
- `unused_results` forced `let _ = self.bump();` 53 times.
- `tests_outside_test_module` wrapped each integration test file in `#[cfg(test)] mod tests`.
- `missing_assert_message` forced a message that repeats what `assert_eq!` prints.
- The `cargo` group checks crates.io metadata. All crates have `publish = false`.
- rustfmt splits each call wider than 60 columns into one argument per line. With
  `use_small_heuristics = "Max"` the workspace has 9,067 lines (tests 22% fewer), with no other change.
- Syntax tests take the tree apart by hand and check one or two counts in each test. The executor tests in
  Rust repeat cases of the own POSIX suite, because `make check` does not run that suite.

## Decision

Lints that stay, because they protect contracts of a shell:

- `unwrap_used`, `expect_used`, `panic`, `indexing_slicing`, `string_slice`: the parser accepts any input
  and the shell must not panic on it.
- `as_conversions`: descriptor numbers and exit statuses must not be cut silently.
- `wildcard_enum_match_arm`: the syntax tree grows for bash and zsh syntax; each `match` must show a new
  variant.
- `pedantic`, `allow_attributes` (`#[expect]` only), `unsafe_code` only in `sys`, `unreachable_pub`.
- Zero missed mutants in changed lines.

Lints that go: `missing_docs`, `unused_results`, `tests_outside_test_module`, `missing_assert_message`,
the `cargo` group. A `#[must_use]` goes on a function only when to ignore its result is a bug.

Format: `rustfmt.toml` adds `use_small_heuristics = "Max"`.

Docs: 0007 applies as written. A `///` comment that only repeats the item name is removed. When no member
of a definition block has a comment, the members have no blank lines between them.

Test style:

- Syntax tests: a table of source text and the expected tree, printed in a compact text form by one
  printer in the test helpers. One case is one line where possible.
- Script behavior (output and exit status of a script): a case in the own POSIX suite (`tests/posix/`),
  with the expected output recorded from dash. A nextest test runs the cases on a must-pass list, so that
  `make test` and `make mutants` see them. A case goes on the list when psh passes it.
- Rust tests through the binary only for what a suite case can not show: descriptor limits, umask, file
  modes, signals, invocation errors. They share one helper module.
- Unit tests of a module go in a sibling file (`#[cfg(test)] mod tests;` and `<module>/tests.rs`), not in
  the source file.
- One test can hold many table rows. A failed row names its input in the panic message.

## Consequences

- One reformat commit touches most files. It changes no behavior.
- The tree printer is a second walk over the tree (the first is the here-document fill in `heredoc.rs`).
  A third walk makes a shared visitor.
- The own POSIX suite becomes part of `make check` through the must-pass list.
