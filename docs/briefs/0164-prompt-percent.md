# 0164: zsh prompt escapes in PS1 and PS2 (prompt-percent)

## Goal

A zsh user can keep `PROMPT='%n@%m %~ %# '` or `PS1='%F{blue}%~%f %# '`: psh shows it as zsh does. Today only
`print -P` reads these escapes (`crates/psh/src/promptfmt.rs`, `expand`); `PS1` and `PS2` get only the POSIX
expansions (`crates/psh/src/prompt.rs`, `expand_var`, around line 444).

- After the POSIX expansion of `PS1` and `PS2`, run `promptfmt::expand` on the result (zsh's order:
  `PROMPT_SUBST`, then `PROMPT_PERCENT`). The width of the drawn prompt must count the escape sequences as zero
  width, as it does for other colored prompts.
- Off with `--posix` (POSIX `PS1` has no `%` escapes).
- A `%` with no escape after it (for example the common `PS1='% '`) and `%%` give a literal `%`, as zsh does.
  Check what `promptfmt::expand` does today for these and fix it there if needed, so `print -P` agrees.
- If zsh's `PROMPT` or `RPROMPT` names are not read today, do not add them in this slice; report it.

## Steps

- Red: a pty row in `crates/psh/tests/interactive.rs` (the existing prompt rows, `PROMPT_ROWS`) that sets
  `PS1='%~ %# '` in a folder under `HOME` and expects `~/x % `. Run it, see it fail. Then rows for `%F{red}`
  and for a literal `% `, and a `--posix` row that keeps the `%`.
- Green: the least code.
- Docs: `docs/book/src/batteries/prompt-and-tables.md` (the paragraph on `PS1`) and the zsh table row in
  `docs/book/src/cookbook.md` ("PROMPT='%~ %# '") say that `PS1` takes the zsh escapes. Public text: say what
  the user gets, no words from the test or development process.

Budget: about 60 lines of source and tests.

## Your role

One worker on dev-02, topic `prompt-percent`. The rules for every worker: [`_worker.md`](_worker.md).
Fast test: `nix develop -c cargo nextest run -p psh --features test-hooks --test interactive prompt`.

## Done when

- The red and green rows are in the report; the gate passes; the branch is pushed.
