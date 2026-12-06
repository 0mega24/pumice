# 0006: Code cleanup

bd: psh-2h0.17

## Goal

Remove the dead, copied and leftover code listed below, and make the parser files easier to read. No
behavior change. Each item is its own commit with the evidence in the message.

## Files to read

- AGENTS.md, spec/decisions/0006, 0007, 0024, 0025
- `crates/psh-syntax/src/` (all), `crates/psh/src/script.rs`, `exec.rs`
- `.cargo/mutants.toml`, `Cargo.toml`

## Work, one commit each, in this order

1. Delete `crates/psh-syntax/examples/check.rs`. Nothing references it (Makefile, flake, docs). Check
   `Cargo.toml` for an `[[example]]` entry.
2. Delete the empty crate `crates/psh-editor` and its workspace entry (0025: two crates until M2). Search
   the repo for `psh-editor` / `psh_editor`. Do not edit AGENTS.md or docs/roadmap.md: list the lines
   that name it in your final message.
3. Add `Command::span(&self) -> Span` in `tree.rs`. Use it in place of `exec::start` and the match at
   `command.rs` (about line 558). Delete both copies.
4. One run loop in `script.rs`: `run(sh, src)` and `run_stdin(sh)` share one loop that parses, reports a
   syntax error (status 2) and runs each complete command. A complete script is input that is already at
   its end; standard input reads one more line on `Incomplete`. Keep `read_line` as it is.
5. Mutants: set cargo-mutants `cap_lints = true` in `.cargo/mutants.toml`, so that `deny` lints do not
   make mutants unviable (bd psh-2h0.7). Run `make mutants-all` once before (on your branch start) and
   once after this commit; give both counts. Zero missed after.
6. Parser layout, pure moves (no code change in the same commit): put the parser modules under
   `crates/psh-syntax/src/parse/`, and split `command.rs` into `parse/list.rs` (program, lists, and-or,
   pipelines, recovery), `parse/compound.rs` (compound commands, function definitions) and
   `parse/simple.rs` (simple commands, assignments, redirections). Keep `tree.rs`, `token.rs`,
   `error.rs`, `lib.rs` at the top. The public API does not change.

## Constraints

- No behavior change; no public item renamed. No new crate. Do not touch the Makefile, `flake.nix`,
  `.github/` (brief 0007 changes them at the same time).
- If an item turns out not to be dead or not a copy, skip it and say why.

## Done when:

- `nix develop -c cargo nextest run --workspace`, `make lint` and `make fmt-check` pass, once at the end.
- `make mutants` has zero missed.
- Final message: commit hashes, Rust line count before and after, the `mutants-all` counts before and
  after item 5, and the lines in AGENTS.md and docs that name `psh-editor`.
