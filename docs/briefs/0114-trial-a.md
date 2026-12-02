# 0114: trial batch A: menu keys and a bad sourced file (psh-68c.12, psh-68c.8)

## Goal

The user started the one-week trial (psh-68c.3) with a port of their `.zshrc`. Two problems block daily use:

1. **psh-68c.12.** In the completion menu (`cd /usr/l<Tab>`), only Tab and Shift-Tab move the selection. The user wants
   the arrow keys and the vim keys to move it, and Enter to accept, as zsh menu-select.
2. **psh-68c.8.** A syntax error in a file that `~/.pshrc` sources (`source FILE` or `. FILE`) ends all of `~/.pshrc` in
   an interactive shell, so every function after it is missing. bash and zsh fail only that `source` (status 1 or 2,
   with the error message) and go on with the next command.

## Design

1. **Menu keys** (`crates/psh-editor/src/lib.rs` `menu_key`, `crates/psh-editor/src/menu.rs`). The menu is a grid of
   columns. Copy the pattern of `menu.step`:
   - Right and Left: the next and the previous item (as Tab and Shift-Tab). Down and Up: the item one row lower and one
     row higher in the same column, from the column count that the screen uses to draw the menu (do not compute it a
     second way). Ctrl-N and Ctrl-P: as Tab and Shift-Tab.
   - h, j, k and l move as Left, Down, Up and Right **only while an item is chosen** (after a Tab or an arrow chose
     one). With no item chosen, a letter goes to the line as now, so typing narrows nothing and changes nothing.
   - Enter puts the chosen item in the line (as now). Esc closes. Any other key closes the menu and is given back (as
     now). Keys in the kitty encoding come through the same tables (`kitty_key`), so test one arrow in each encoding.
   - Update the key table of `docs/book/src/interactive.md` (the menu rows).
2. **Sourced file** (the `.` and `source` builtins, `crates/psh/src/builtin.rs` and the code they call). In an
   interactive shell, a syntax error in the sourced file writes the error, makes that `.` or `source` return a
   non-zero status, and the caller goes on. Non-interactive shells keep the POSIX rule (a syntax error in a special
   built-in ends the shell): check XCU 2.8.1 and the existing suite cases before you change it; if POSIX says the
   interactive shell does not exit, the fix is to apply that rule to startup files too. Write which rule you followed
   in the report.

Not in this slice: other trial beads, a menu filter, mouse, a menu theme.

Budget: source about 80 lines; tests about 40 lines.

## Tests (red first)

- Menu: rows in the interactive pty test table near the existing Tab menu rows (`crates/psh/tests/interactive.rs`):
  Down then Enter, `j` after a Tab, Ctrl-N, and one arrow in the kitty encoding.
- Sourced file: a row with a `~/.pshrc` that sources a file with a syntax error and then defines a function; the
  function exists in the interactive shell and the error was written. A script-mode case shows the non-interactive
  rule did not change (suite case or a row in the same table).

## Your role: one worker on dev-01

One worker, in the `tdm` space `trial-a` on dev-01, branch `trial-a`. Start no other agents. Commit and push the branch
at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-trial-a.md`, then stop. Ask questions for the user in this terminal, one at a time. Git: a fix to an
earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main into
the branch. Make file edits with the Edit or Write tool, not shell heredocs. Quote paths in `rm`
(`rm -f -- "${d:?}"/x`) and put no command substitution in an `rm` line. Run long checks as
`cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line, never for a pattern that a clean run may not print.
Run tests that start psh in a pty through `~/.config/herdr-core/sigclear setsid -w`.

## Constraints

- No new crate, no flake input, no CI change. Do not edit AGENTS.md, docs/progress.md, docs/roadmap.md or `.github/`.
- Do not weaken, skip or delete a test.
- Before you report: `make quick`, `cargo nextest run -p psh-editor`, `cargo nextest run -p psh --test interactive`,
  the affected suite (`PSH_POSIX_SUITES=own make posix` if you touch the dot rule), `cargo clippy --workspace
  --all-targets -- -D warnings`, and `make mutants` once (zero missed in the critical modules).
- If you go over the budget, stop and ask the user with the numbers. If a check fails twice, stop and ask the user in
  this terminal.

## Done when

- Each new row was red before its fix and is green after; the commands above pass; the branch is pushed.
- The report gives net source and test lines, the red and green output, and the POSIX rule for the sourced file.
