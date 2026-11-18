# 0025: GitHub CI, shared compile cache, two crates until M2

Status: accepted, 2026-11-18. Changes 0018 (CI) and 0006 (crates).

## Context

0018 had no CI: `make check` ran locally before each merge. One person and several worker worktrees
push to `main`. A second, clean run of the same check on GitHub finds what a local run hides: files
that are not committed, a dirty `target/`, inherited descriptors, tools that exist only on one machine.

Each worktree builds all dependencies again in its own `target/`, because a shared `CARGO_TARGET_DIR`
makes cargo builds in different worktrees block each other.

`psh-editor` is an empty crate (one line). The line editor starts in M2.

## Decision

CI:

- GitHub Actions run the make targets in the Nix dev shell, so a green local run of a target means a
  green job: `make check` and `nix build .#psh` for code changes, `make quick` for changes to Markdown and
  `docs/` only.
- Triggers: push to `main`, pull requests, manual. A new push cancels the old run of the same ref.
- Actions are pinned by commit hash. Jobs get `permissions: {}` at the top and only `contents: read`.
- `actionlint` and `zizmor` check the workflow files in `make lint`.
- Mutation testing in CI tests the diff from the commit before the push (`BASE`), as `make mutants`
  does locally.
- `make check` stays the merge gate for workers. CI is the second run, not a replacement.

Shared compile cache:

- The dev shell sets `RUSTC_WRAPPER=sccache`. The cache is in `~/.cache/sccache` (under `/home`), and
  all worktrees share it. Dependencies compile once; workspace crates still use incremental builds.
- CI uses the sccache GitHub Actions cache backend.
- Nix package builds (`nix build`) do not use sccache.

Crates: the workspace has two crates, `psh` and `psh-syntax`, until M2. M2 adds `psh-editor` again.

## Consequences

- A push to `main` can turn red after a local green run. Fix it with a new commit.
- The dev shell has new tools: `sccache`, `actionlint`, `zizmor`, `statix`, `deadnix`, `nixfmt`.
