# 0004: Lean lints and format

bd: psh-2h0.14

## Goal

Apply the lint, format and doc parts of spec/decisions/0024. No behavior changes. No test changes,
except the ones that the lint and format changes force.

## Files to read

- AGENTS.md, spec/decisions/0006, 0007, 0024
- `Cargo.toml` (`[workspace.lints]`), `clippy.toml`, `rustfmt.toml`, `Makefile` (target `comments`)
- `crates/psh-syntax/src/tree.rs` (most of the doc comments)

## Work, in three commits

1. `style: format with max small heuristics`: add `use_small_heuristics = "Max"` to `rustfmt.toml`, then
   `make fmt`. Nothing else in this commit.
2. `build(lints): drop lints that force noise`: remove `missing_docs`, `unused_results`,
   `tests_outside_test_module`, `missing_assert_message` and the `cargo` group from `[workspace.lints]`.
   Then remove what they forced:
   - `let _ = expr;` becomes `expr;` where the result is not `#[must_use]`. Where clippy or rustc then
     warns, keep the `let _ =` or handle the result.
   - The `#[cfg(test)] mod tests { ... }` wrapper in each file under `crates/*/tests/`: move the items to
     the top level of the file.
   - Keep the assertion messages that exist. Do not add or remove messages in this brief.
3. `docs: remove doc comments that repeat the name`: per 0007, remove each `///` that only repeats what
   the item name and type say (`/// The first pipeline.` on `first: Pipeline`). Keep comments that give a
   POSIX section, an invariant, a unit or a reason. When no member of a definition block keeps a comment,
   remove the blank lines between the members. Keep `//!` crate and module lines.

## Constraints

- Do not change behavior, public items, file layout or test logic. Do not rename or move code.
- Do not add a lint, a crate or a `#[expect]`.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md or other briefs.
- If a step needs a change outside this list, stop and say so in your final message.

## Done when:

- `make fmt-check`, `make lint` and `make test` pass on the branch, each run once at the end.
- `make mutants BASE=<hash of commit 1>` reports zero missed mutants. Commit 1 changes every file but no
  logic, so mutants run only on the diff of commits 2 and 3. A missed mutant there is a test gap that
  existed before: list it, do not fix it.
- Your final message gives: the three commit hashes, the Rust line count before and after
  (`git ls-files '*.rs' | xargs cat | wc -l`), and the command results.
