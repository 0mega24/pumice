# 0006: Lints, formatting and test quality

Status: accepted, 2026-11-15. Changed 2026-11-16: test time budget. Changed 2026-11-22: 0028 limits mutants to critical modules.

## Context

Earlier projects grew redundant code, dead code and tests that can not fail. Line coverage did not show this.
The lint set comes from lode, with changes for a shell.

## Decision

Formatting and lints:

- `rustfmt.toml`: edition 2024, `max_width = 100`, Unix newlines.
- `Cargo.toml [lints]`: the lode set (clippy `pedantic` and `cargo` denied, plus restriction lints such as
  `unwrap_used`, `indexing_slicing`, `string_slice`, `as_conversions`, `print_stdout`, `exit`).
- Changes from lode:
  - `unsafe_code = "deny"`, not `forbid`. Job control needs `fork` and `pre_exec`. Each use gets a local
    `#[expect(unsafe_code, reason = "...")]` and a `// SAFETY:` comment, in one `sys` module only.
  - `arithmetic_side_effects` is not used. It is too noisy for a lexer. Shell arithmetic (`$(( ))`) must use
    checked operations; review checks this.
  - `allow_attributes = "deny"`: use `#[expect(..., reason = "...")]`. An `expect` that no longer fires is an
    error, so stale suppressions can not stay.
- `clippy.toml`: unwrap, expect, panic, indexing and print are permitted in tests.
- `typos`, `cargo deny` (licenses, advisories, sources) and `cargo machete` (unused crates) run in `make check`.

Dead and redundant code:

- A workspace with three crates: `psh` (binary), `psh-syntax` (lexer, parser, syntax tree) and `psh-editor`
  (line editor). A new crate needs a decision record.
- In `psh`, items are private or `pub(crate)` (`unreachable_pub`), so the compiler finds every unused item.
- `psh-syntax` and `psh-editor` export only what `psh` uses. All crates have `publish = false`.
- Unused `pub` items in a library crate are not found by the compiler. Mutation testing finds them when no test
  uses them, and `cargo machete` finds unused crates. Review checks each new `pub` item.
- Lints are set once in `[workspace.lints]`. Each crate has `[lints] workspace = true`.
- Rule of three: extract shared code at the third copy, not before. No speculative helpers or traits.
- Before you add a helper, search for an existing one (`rg`). A reviewer rejects a near-duplicate.

Test quality:

- No coverage target. Line coverage does not measure whether a test can fail.
- Mutation testing with `cargo mutants`. `make mutants` tests only the lines changed from `origin/main`.
  A merge needs zero missed mutants. An exclusion goes in `.cargo/mutants.toml` with a comment that gives the
  reason.
- Tests check behavior through the binary or a module's interface, not private details.
- POSIX behavior tests compare with dash. The expected output is recorded from dash, not written by hand.
- Each assertion has a message (`missing_assert_message`).

Test time budget:

| Check | Budget |
|---|---|
| `make test` | under 30 s |
| `make check` on the diff of one brief | under 5 min |
| `make posix` against psh | under 2 min |
| `make mutants-all` | no limit; it runs before a release only |

- A check over its budget is a bug. Make the slow part faster; do not wait it out.
- A test that runs too long fails (nextest `slow-timeout`). A mutant that makes a loop with no end is then
  caught in seconds.
- Each mutant runs only the focused tests and stops at the first failure. Slow corpus tests run once in
  `make test`. A mutant that only a corpus test can catch counts as missed, so the check does not get weaker.
- `make mutants` limits the memory of each process and runs a fixed number of jobs, so that a mutant can not
  fill the memory of the machine.
- Briefs are small, and each one merges to `main` when it passes. `make mutants` tests only the changed
  lines, so a small merge keeps it fast.

## Consequences

- `make check` is the merge check. It is slower than `cargo test` because of mutation testing on the diff.
- `make mutants-all` runs on the full crate before a release.
