# 0122: bracketed paste (psh-68c.18)

## Goal

A paste of several lines runs each line at once: the user's zsh history has about 440 lines of pasted output (Gradle
stack traces `at org.gradle...`, `INFO:`, `Caused`) that ran as commands. A tmux test: psh ran all three lines of a
paste; fish and zsh kept them in the editor until Enter. A paste must go into the line, and nothing runs until the
user presses Enter.

## Design

1. When the editor reads a line, it turns on bracketed paste (`\x1b[?2004h`) and turns it off (`\x1b[?2004l`) when the
   line is done, also on Ctrl-C, Ctrl-D, a panic and while a command runs. Put this where the keyboard mode of kitty
   is pushed and popped (`Raw::enter` and its drop, and `Raw::suspend` in `crates/psh-editor/src/lib.rs`), so that the
   terminal never stays in the mode outside the editor.
2. `read_key` reads `\x1b[200~ ... \x1b[201~` as one new key, `Key::Paste(String)`. The text goes into the line at the
   cursor as it is: a newline stays a newline (the screen draws it as a new row), a tab stays a tab, `\r\n` and `\r`
   become `\n`. Other control bytes in the paste are dropped. A paste does not run keys, bindings, the menu or vi
   commands that its bytes would be: it is text. In vi command mode it goes in as in insert mode after the cursor.
3. Enter after a paste runs the whole line, as a script of several lines: the existing path for an accepted line.
   A trailing newline of the paste is removed, so the line does not run by itself.
4. In the Ctrl-R search and the menu search (Ctrl-S), a paste is typed text of one line: newlines become spaces.
5. A terminal that does not send the brackets gives the old behavior; that is fine.

Not in this slice: a confirmation dialog, highlighting the pasted part, a Lua option to turn it off (add only if a
test or the code shows a need, and ask first), changes to `--agent` or scripts (no editor there).

Budget: about 120 lines of source; tests as rows.

## Tests (red first)

Rows in the pty tests (`crates/psh/tests/interactive.rs`, the existing helpers that write bytes to psh in a pty):

- The bytes `\x1b[200~echo one\necho two\n\x1b[201~` give no output until `\r` is sent; after `\r`, `one` and `two`.
- A paste of `at org.gradle.Foo(Bar.java:12)\n` writes no syntax error before Enter.
- The editor writes `\x1b[?2004h` before the prompt is read and `\x1b[?2004l` before a command runs.
- A paste in the Ctrl-R search of `a\nb` searches `a b`.
- A unit row for the parse of `read_key` (if `read_key` takes bytes from a reader in tests; else the pty rows only).

## Your role: one worker on dev-01

One worker, in the `tdm` space `paste` on dev-01, branch `paste`. Start no other agents. Commit and push the branch at
each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-paste.md`, then stop. Ask questions for the user in this terminal, one at a time. Git: a fix to an
earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main
into the branch. Make file edits with the Edit or Write tool, not shell heredocs. Quote paths in `rm`
(`rm -f -- "${d:?}"/x`) and put no command substitution in an `rm` line. Run long checks as
`cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line, never for a pattern that a clean run may not print.
Run tests that start psh in a pty through `~/.config/herdr-core/sigclear setsid -w`. Before you write a function,
search for one that does the job (`rg`).

## Constraints

- No new crate, no flake input, no CI change.
- Do not edit AGENTS.md, docs/progress.md, docs/roadmap.md or `.github/`. Do not weaken, skip or delete a test. An
  existing pty test that breaks because the editor now writes `\x1b[?2004h`: stop and ask the user in this terminal
  before you change it, with the test name and the line.
- Docs: one paragraph in the book part on the line editor (`docs/book/src/interactive.md` or the file that describes
  keys).
- Before you report: `make quick`, `cargo nextest run -p psh-editor -p psh`, `cargo clippy --workspace --all-targets
  -- -D warnings`, and `make mutants` once (zero missed in the critical modules).
- If you go over the budget, stop and ask the user with the numbers. If a check fails twice, stop and ask the user in
  this terminal.

## Done when

- Each new row was red before the change and is green after; the commands above pass; the branch is pushed.
- The report gives net source and test lines and the red and green output.
