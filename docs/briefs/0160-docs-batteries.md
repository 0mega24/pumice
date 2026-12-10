# 0160: "Batteries included" chapter (docs-batteries)

## Goal

A public chapter that explains everything that is built into `psh`, so a user knows what they get with no setup.
Fill the "Batteries included" stub that `docs-style` made in `docs/book/src/` (one page per part is fine):

1. **Integrations**: each one in `crates/psh/integrations/*.lua` (17). For each: what it gives, the program it
   needs, how to turn it on (`psh.use("name")`), its keys or commands, and options it reads.
2. **Completions**: the built-in specs (the table in `crates/psh/src/lua.rs`, files in `crates/psh/completions/`):
   a list by group with what each completes. Then the other sources and their order: bash-completion scripts,
   `psh --update-completions` (from man pages), `complete --from-help`, carapace, your own `complete`.
3. **Table themes and prompt segments**: the themes that `table --themes` lists (show two or three), the prompt
   segments and options of `psh.prompt` (read `crates/psh/src/prelude.lua` and `promptfmt.rs`).
4. **Example configs**: `examples/config.lua`, `examples/config-batteries.lua`, `examples/pshrc`,
   `examples/restricted.toml`, and `psh --init-config`. What each turns on.

## Constraints

- Facts from the code only. Each example must work with `psh` at this commit; check each one.
- Public tone, lively, an example per section. Code-block lines at 80 columns or less. No emoji.
- Do not edit `docs/book/src/reference/*`, `crates/` or other chapters (only links to them).

Budget: about 500 lines of docs.

## Your role

One worker on dev-02, topic `docs-batteries`. The rules for every worker: [`_worker.md`](_worker.md). Gate:
docs-only, `make quick` and `make book` with no warning. No `make check` and no `nix build`.

## Done when

- The chapter covers all 17 integrations, all built-in completions and the other sources, the themes and segments,
  and the example configs; the gate passes; the branch is pushed.
