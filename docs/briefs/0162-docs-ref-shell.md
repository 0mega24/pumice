# 0162: reference rows for the bash, zsh and pumice built-ins (docs-ref-shell)

## Goal

After `docs-ref-posix`, `TODO` in `crates/psh/tests/docs.rs` lists the bash, zsh and pumice built-ins (for
example `builtin`, `compgen`, `compopt`, `dirs`, `pushd`, `popd`, `doc`, `history`, `is-interactive`, `let`,
`local`, `lua`, `mapfile`, `readarray`, `plugin`, `print`, `setopt`, `unsetopt`, `shopt`, `source`, `timings`,
`typeset`, `unguarded`). Add a `Doc` row in `crates/psh/src/builtin/docs.rs` for each, remove it from `TODO`, so
`TODO` is empty. Then `make docs` and commit the generated files with the rows.

## Constraints

- Same row rules as `docs-ref-posix` (brief 0159; page names for symbols go through `file()`): the real usage from the code, a one-sentence summary, every
  option, one to three examples with exact output that the test runs, public text.
- `Kind::Bash` or `Kind::Zsh` by origin. pumice-only built-ins (`doc`, `is-interactive`, `lua`, `plugin`,
  `timings`, `unguarded`): add a `Kind::Pumice` variant with the title "pumice built-ins" in `KINDS` of the test.
  This is the one type change this slice may make.
- When `TODO` is empty, remove the const and its use in the test.

Budget: rows are data; about 600 lines in `docs.rs`, plus the generated files.

## Your role

One worker on dev-02, topic `docs-ref-shell`. The rules for every worker: [`_worker.md`](_worker.md).
Fast test: `nix develop -c cargo nextest run -p psh --features data,test-hooks --test docs`. Gate as `_worker.md`.

## Done when

- All 65 built-ins have rows; `TODO` is gone; the docs test passes; the gate passes; the branch is pushed.
