# 0007: What a comment may say

Status: accepted, 2026-11-15

## Context

Comments that give history, origin or process ("Decision 0006", "taken from lode", "for now") become wrong
when the code changes, and they do not help a reader of the code. The global placement rules (definition
blocks, 100 columns) say where a comment goes, not what it says.

## Decision

These rules apply to comments in all code and config files: Rust, TOML, Nix, Makefile, shell.

A comment may only say:

- Why the code is like this, when a reader would otherwise change it and break something.
- An invariant or constraint that the types can not show. `// SAFETY:` on each `unsafe` block is one.
- A reference to an external standard: a POSIX section, a man page, an RFC.

A comment must not:

- Say where the code came from, who wrote it, or when (`taken from`, `copied from`, `ported from`).
- Refer to project process: decision records, bd ids, briefs, reviews.
- Describe change or time (`for now`, `previously`, `no longer`, `new`, `temporary`, `later`).
- Repeat what the next line says.
- Contain code that is commented out.
- Hold a task (`TODO`, `FIXME`, `XXX`, `HACK`). Make a bd task.

Doc comments:

- `//!` crate docs: one line that names the crate.
- `///` on an item only when its name and types do not tell the reader what it does or what it requires.

Config files have no comments, unless a value would look wrong without one.

Rationale goes in decision records and commit messages, never in comments.

## Enforcement

- `make comments` searches comment lines for the banned words and for code that is commented out. It is a
  word check, so it can not find a comment that repeats the code. Review finds those.
- A replacement tool (comment-lint, which also checks placement) is a separate task.
