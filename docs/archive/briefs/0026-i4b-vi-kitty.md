# 0026: I4b Editor: vi keymap and the kitty keyboard protocol

bd: psh-xhl.2 (epic psh-xhl, M2). Roadmap: M2 slice I4, second half.

## Goal

`set -o vi` gives a vi mode in the editor (insert and command mode, as `sh` defines for `set -o vi`),
and `set -o emacs` gives back the emacs keymap of I4a. On a terminal that supports it, the editor uses
the kitty keyboard protocol, so keys such as Ctrl-I and Tab, or Alt with any key, are told apart; other
terminals keep the legacy sequences.

## Your role: lead on dev-02

One lead worker, in the `tdm` space `i4b-vi-kitty` on dev-02, branch `i4b-vi-kitty`. Start no other
agents. Commit and push the branch at each green step; never push `main`. `bd sync` (under zsh) at start
and end; append notes to psh-xhl.2; never close a task. When you are done, the orchestrator opens the PR
and a separate reviewer reads it. Write your report to `~/reports/build-i4b-vi-kitty.md`, then stop. A
question for the user goes in this terminal.

## Files to read

- AGENTS.md, docs/review.md (also "Evidence"), spec/decisions/0009 (kitty: query with `CSI ? u`,
  push the flags at the prompt, pop them before a command runs), 0010 (named actions), 0028
- `crates/psh-editor/src/keymap.rs` (the `EMACS` table, `Action`, `apply`), `lib.rs`, `screen.rs`
- `crates/psh/src/shell.rs` (the option table), `crates/psh/tests/interactive.rs`
- XCU `sh`, section "Command Line Editing (vi-mode)"; the kitty keyboard protocol (progressive
  enhancement, flags 1: disambiguate escape codes)

## Plan

1. Red first: rows in `interactive.rs` for `set -o vi` (ESC to command mode, `h l w b 0 $`, `x`, `dw`,
   `cw`, `i a A I`, `u`, `p`, `k j` for history, `/` search), `set -o emacs` back, and a kitty-encoded
   key (the pty answers the `CSI ? u` query).
2. Options `vi` and `emacs` in the option table (`set -o`, `set +o`); one is on at a time; emacs is the
   default. The editor gets the active keymap from the shell at each `read`.
3. vi keymap: insert mode reuses the emacs actions where they match; command mode is a second table
   plus counts (`3w`) and the operators `d`, `c`, `y` with a motion. New actions get readline vi names.
   `u` undoes the last change of the line (one level is enough for XCU).
4. Kitty: at the first prompt, send `CSI ? u` with a short wait; when the terminal answers, push flags
   1 at each prompt and pop them before the line is given back (so before each command and on exit).
   Decode `CSI <code> ; <mods> u` into the same keys the tables use. No answer: legacy sequences only.

## Constraints

- One key decoder: kitty and legacy keys both become the key values that the tables match; no second
  table per encoding.
- The terminal is always left as it was found: flags popped and raw mode off on every path (exit, error,
  panic, suspend of I2).
- Not in this slice: Lua bindings and a user keymap (M3), highlighting (I5), a vi visual mode, more than
  one undo level.
- No new crate dependency. If you need one, stop and ask.
- Budget: 500 net source lines. Over it, stop and say why.
- Lean rules and 0028. Evidence: a recording (`docs/evidence/i4b-vi-kitty.tape`) of `set -o vi` with
  command mode edits (`cw`, `dw`, `x`, `u`, `p`), history with `k`, and `set -o emacs`. vhs has no kitty
  protocol, so the kitty part is shown by the pty test and its output in the PR.
- Scratch folders: remove them by a literal path (`rm -rf /home/omega24/tmp/x`), never by a variable.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `flake.nix`,
  `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when:

- On branch `i4b-vi-kitty`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed.
- `make posix PSH_POSIX_SUITES="yash smoosh own m2"`: no count goes down.
- docs/v1-checklist.md: the Proof cells of "emacs and vi keymaps" and "kitty keyboard protocol, with
  fallback" name the tests.
- The report gives the red and green results, the net source and test lines, the evidence Markdown and
  the last transcript frame.
