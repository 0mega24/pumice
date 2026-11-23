# 0025: I4a Editor: emacs keymap, multi-line buffer, wide characters, resize

bd: psh-xhl.2 (epic psh-xhl, M2). Roadmap: M2 slice I4, first half (I4b: vi keymap and the kitty
keyboard protocol).

## Goal

The editor of `psh` edits like the emacs mode of bash and zsh, shows a command of many lines as many
lines, puts the cursor right with wide characters, and redraws after a resize. Its keys are named
actions in one keymap table, so vi (I4b) and Lua (M3) bind the same actions.

## Your role: lead on dev-02

One lead worker, in the `tdm` space `i4a-editor` on dev-02, branch `i4a-editor`. Start no other agents.
Commit and push the branch at each green step; never push `main`. `bd sync` (under zsh) at start and
end; append notes to psh-xhl.2; never close a task. When you are done, the orchestrator opens the PR and
a separate reviewer reads it. Write your report to `~/reports/build-i4a-editor.md`, then stop. A
question for the user goes in this terminal.

## Files to read

- AGENTS.md, docs/review.md (also "Evidence"), spec/decisions/0009 (line editor), 0010 (Lua API: named
  actions), 0017 (redraw budget), 0028
- `crates/psh-editor/src/lib.rs`; the three `shortcut:` comments that name I4 (remove each one)
- `crates/psh/tests/interactive.rs` and its pty helper

## Plan

1. Red first: rows in `interactive.rs` for the keys below, a two-line command recalled from history,
   a line with a wide character, and a resize.
2. Keymap: one table from a key to a named action (`backward-char`, `kill-line`, `yank`, ...; the
   readline names). Actions: move by char, word and line (Ctrl-B/F, Alt-B/F, Ctrl-A/E); delete and kill
   (Ctrl-D, Ctrl-H, Ctrl-K, Ctrl-U, Ctrl-W, Alt-D, Alt-Backspace); yank (Ctrl-Y); transpose (Ctrl-T);
   clear screen (Ctrl-L). One kill ring entry is enough.
3. ESC: a lone ESC waits a short time (50 ms, `poll`) for the rest of a sequence; remove that shortcut.
4. Multi-line buffer: a buffer with newlines (from history or a `PS2` continuation recalled) draws on
   many lines; a prompt with a newline redraws all its lines. Up and Down move between lines of the
   buffer and go to history only at the first or last line.
5. Wide characters and resize: the column of each character from its display width; long lines wrap at
   the terminal width; `SIGWINCH` redraws with the new width (`TIOCGWINSZ`).

## Constraints

- Data structures: the buffer stays a `String` with a byte cursor. A redraw writes only the rows from
  the first changed row down; give the cost in the report.
- Display width: the user chose the crate `unicode-width`. Write decision record 0030 for it first.
  `make deny` must pass with it.
- Redraw budget (0017): a key press on a 1,000-character buffer redraws in under 16 ms. Measure it once
  in a test or a bench and give the number.
- Not in this slice: vi keymap and the kitty protocol (I4b), highlighting and suggestions (I5), Lua
  bindings (M3).
- Budget: 600 net source lines. Over it, stop and say why.
- Lean rules and 0028. Evidence: a recording (`docs/evidence/i4a-editor.tape`) that shows word moves,
  kill and yank, a recalled two-line command, a wide-character line, and Ctrl-L.
- Scratch folders: remove them by a literal path (`rm -rf /home/omega24/tmp/x`), never by a variable.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `flake.nix`,
  `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when:

- On branch `i4a-editor`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed.
- `make posix PSH_POSIX_SUITES="yash smoosh own m2"`: no count goes down.
- docs/v1-checklist.md: the Proof cells of "emacs and vi keymaps" (emacs part) and "Multi-line edit,
  wide characters, resize" name the tests.
- The report gives the red and green results, the net source and test lines, the redraw time, the
  evidence Markdown and the last transcript frame.
