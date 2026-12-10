# 0159: reference rows for the special and POSIX built-ins (docs-ref-posix)

## Goal

`crates/psh/src/builtin/docs.rs` has a `Doc` row for 11 of the 65 built-ins; `TODO` in `crates/psh/tests/docs.rs`
lists the rest. From these rows `help`, the book reference (`docs/book/src/reference/`), its index, the
`SUMMARY.md` block and the man page block come (`make docs` writes them).

Add a row for each special built-in (XCU 2.15: `.`, `:`, `break`, `continue`, `eval`, `exec`, `exit`, `export`
(has a row), `readonly`, `return`, `set`, `shift`, `times`, `trap`, `unset`) and each POSIX built-in in the TODO
list (`alias`, `bg`, `command`, `false`, `fc`, `fg`, `getopts`, `jobs`, `read`, `true`, `type`, `umask`,
`unalias`, `wait`, `test`, `[`, `echo`, `printf`, and the others of XCU that psh has). Remove each from `TODO`.

## Constraints

- Each row: the real usage of psh (read the builtin's code: the option letters it takes), a one-sentence summary,
  every option it takes, and one to three examples with exact output that the test runs. Examples show common
  use, not edge cases. Say where psh goes past POSIX (bash or zsh forms it takes).
- The text is for a public user: no decision numbers, no history.
- `set`: the options table lists the short flags and the `-o` names psh has.
- Rows in the order of the table (the current order: keep it; add new rows by kind, then name).
- Then `make docs` and commit the generated files with the rows.
- Do not change `docs.rs`'s types or the test's logic. The rows of bash, zsh and pumice built-ins are the next
  slice: leave them in `TODO`.

Budget: rows are data; about 700 lines in `docs.rs`, plus the generated files.

## Your role

One worker on dev-02, topic `docs-ref-posix`. The rules for every worker: [`_worker.md`](_worker.md).
Fast test: `nix develop -c cargo nextest run -p psh --features data,test-hooks --test docs`. Gate as `_worker.md`.

## Done when

- The listed built-ins have rows and are gone from `TODO`; `help <name>` prints them; the docs test passes; the
  gate passes; the branch is pushed.
