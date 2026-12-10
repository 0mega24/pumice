# 0156: two completion display bugs (complete-ui, psh-8a9, psh-d6f)

## Goal

1. psh-8a9: `nix build .#<Tab>` lists and inserts `.\#psh`. `#` starts a comment only at the start of a word
   (XCU 2.3), so a `#` after other bytes of the word needs no backslash. The lone candidate `.#` (an empty name)
   must not show either.
2. psh-d6f: on a host with one very long candidate (`systemctl --user status <Tab>` lists a device unit of about
   140 characters), the name column takes the whole width and every description is cut off. Cap the name column at
   half the terminal width; a longer name is cut with `…` in the menu (the inserted word stays whole).

## Files to read

- Where a candidate is quoted before it is shown and inserted (`rg -n 'fn quote|escape' crates/psh/src/complete* crates/psh/src/assist.rs crates/psh-editor/src`).
- The menu layout in `crates/psh-editor/src` (`text_width`, `push_fit`), and the completion rows in
  `crates/psh/tests/interactive.rs` (`completion_rows`) and the editor's own tests.

## Tests (red first)

- A row: a candidate `.#psh` after `.` inserts `.#psh`; a candidate starting with `#` still gets `\#`.
- A row or editor unit row: one 140-character name and short names with descriptions in an 80-column menu: the
  descriptions show, the long name ends with `…`.

Budget: about 60 lines.

## Your role

One worker on dev-02, topic `complete-ui`. The rules for every worker: [`_worker.md`](_worker.md).

## Done when

- The rows were red first and are green; the gate passes; the branch is pushed; the report is written.
