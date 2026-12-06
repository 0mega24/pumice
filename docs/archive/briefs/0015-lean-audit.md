# 0015: Lean audit (read-only)

## Goal

Check all existing Rust code and tests against the "Lean rules" in AGENTS.md and spec/decisions/0006,
and write a ranked list of what to delete, merge or fold, with the lines each item saves. Change no
code. The cleanup briefs that follow use this list.

## Your role: one read-only worker on dev-02

You change no source, test or doc file. You write one file: `docs/audits/0015-lean-audit.md` in this
worktree. You can not run nix, cargo or commit; you do not need to. Use `rg`, `wc`, `git log` and
reading. End with a short summary as your last message.

## Files to read

- AGENTS.md ("Lean rules", "Rules for this repo"), spec/decisions/0006, 0007, 0024
- `crates/psh/src/`, `crates/psh-syntax/src/`, `crates/psh/tests/`, `crates/psh-syntax/tests/`,
  every `tests.rs`, `tests/posix/*.sh` (harness scripts only, not the cases)

## What to find

1. Copied code: two or more blocks that do the same job (same logic with other names, the same match
   in two places, a table that repeats a rule). Give each place.
2. Tests: Rust test functions with copied bodies that should be one table; tests that check what a suite
   case already checks; tests with no real assertion; helpers that copy one in `tests/common/`.
3. Helpers, types, traits, options or modules with one caller or one implementation that add nothing.
4. Dead or unreachable code: `pub(crate)` items with no caller, match arms that can not happen, old
   `unsupported` arms for features that now exist.
5. Files over about 400 lines that mix topics, with a split by topic (only if it helps a reader).
6. Hot-path waste that is obvious from reading (a copy or allocation in a loop that can move out).

For each item: file and line, kind (1-6), what to do, lines saved (estimate), risk (low, medium,
high), and the evidence (the other copy, the caller count from `rg`). Do not list style preferences or
items that would add code.

## Constraints

- Chesterton's fence: if you can not tell why code exists, list it as "possibly unused" with what you
  checked, not as dead.
- Do not propose removing user-visible behavior, CLI flags, or a suite case.
- Group the items so that each group is one small cleanup commit.

## Done when:

- `docs/audits/0015-lean-audit.md` exists, with: a table of all items sorted by lines saved, the
  groups (one commit each) in a sensible order, and the total estimated saving for source and tests.
