# 0027: I5 Highlighting, autosuggestions and completion

bd: psh-xhl.3 (epic psh-xhl, M2). Roadmap: M2 slice I5.

## Goal

As the user types, the editor colors the line from the `psh-syntax` tokens and marks a command name
that does not exist. It shows a dim suggestion from history that Right or End accepts. Tab completes
command names, file names and variable names.

## Your role: lead on dev-02

One lead worker, in the `tdm` space `i5-highlight` on dev-02, branch `i5-highlight`. Start no other
agents. Commit and push the branch at each green step; never push `main`. `bd sync` (under zsh) at start
and end; append notes to psh-xhl.3; never close a task. When you are done, the orchestrator opens the PR
and a separate reviewer reads it. Write your report to `~/reports/build-i5-highlight.md`, then stop. A
question for the user goes in this terminal.

## Files to read

- AGENTS.md, docs/review.md (also "Evidence"), spec/decisions/0009 (highlighting from the token
  stream), 0017 (redraw budget), 0021 (syntax tree), 0028
- `crates/psh-syntax/src/lib.rs` (`parse`, tokens), `crates/psh-editor/src/` (`screen.rs`, `keymap.rs`),
  `crates/psh/src/builtin/search.rs` (the command search)
- `crates/psh/tests/interactive.rs`

## Plan

1. Red first: rows in `interactive.rs` that read the colors of the redraw (an unknown command, a known
   one, a quote, a keyword), a suggestion accepted with Right, and Tab completion of a command, a file in
   a folder, and `$HO`.
2. The editor gets the line's look from `psh` through one callback at each redraw (`psh-editor` must not
   depend on the shell): `psh` gives a list of (byte range, style) from the tokens of `psh_syntax::parse`
   and the command search. Styles: command, unknown command, keyword, string, variable, operator,
   comment, error. Colors are one table of SGR codes (themes come with Lua in M3).
3. A command name is unknown when it is not a builtin, a function, an alias or found in `PATH`. Cache the
   `PATH` lookups for the redraws of one line; a change of `PATH` drops the cache.
4. Autosuggestion: the newest history entry that starts with the buffer, drawn dim after the cursor when
   the cursor is at the end. Right and End accept all of it, Alt-F one word. No suggestion inside a
   multi-line buffer.
5. Tab: complete the word under the cursor. First word: builtins, functions, aliases and `PATH`
   commands. Other words: files (folders get `/`). `$name`: variable names. One match: insert it. Many:
   insert the common prefix; a second Tab lists them below the prompt and redraws.

## Constraints

- Redraw budget (0017): a key press on a 1,000-character buffer with highlighting and a suggestion
  stays under 16 ms. Measure it as I4a did, in debug and release, and give both.
- `psh-syntax` stays lossless and must not fail on incomplete input (0009): the highlight of a line
  that is not complete still colors what it can.
- Not in this slice: completion specs with descriptions and Lua (M3), fuzzy matching, themes, OSC 133
  (I6).
- No new crate dependency. If you need one, stop and ask.
- Budget: 550 net source lines. Over it, stop and say why.
- Lean rules and 0028. Evidence: a recording (`docs/evidence/i5-highlight.tape`) that shows the colors
  of a known and an unknown command, a suggestion accepted with Right, and Tab completion of a command
  and a file.
- Scratch folders: remove them by a literal path (`rm -rf /home/omega24/tmp/x`), never by a variable.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `flake.nix`,
  `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when:

- On branch `i5-highlight`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed.
- `make posix PSH_POSIX_SUITES="yash smoosh own m2"`: no count goes down.
- docs/v1-checklist.md: the Proof cells of "Syntax highlighting" and "Autosuggestions" name the tests.
- The report gives the red and green results, the net source and test lines, the redraw times, the
  evidence Markdown and the last transcript frame.
