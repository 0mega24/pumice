# 0115: trial batch B: a fish-style completion pager (psh-68c.14, psh-68c.15)

## Goal

The user drives psh daily in the trial and wants the completion menu to work as fish's pager (the user's choice:
"match fish"). Their fish example: `cd <Tab>` shows a grid of folders only; the arrows move a highlight; the chosen
folder shows in the line at once (`cd Recordings/`), and typing goes on from it. Batch A (PR 119, this branch's base)
added the arrow keys and Ctrl-N/Ctrl-P; letters already go to the line.

## Design

1. **Live preview** (psh-68c.14; `crates/psh-editor/src/lib.rs` `menu_key`, `menu.rs`). When an entry is chosen (Tab,
   an arrow, Ctrl-N/P), the line shows it at once in place of the typed word, and the cursor is at its end. Then:
   - a letter or any other key that is not a menu key closes the menu, keeps the chosen entry in the line, and goes on
     from there (the key is given back, as now);
   - Enter closes the menu and keeps the entry (it does not run the line), as fish;
   - Esc and Ctrl-C close the menu and put back the typed word (keep the text before the menu in `Menu.typed`, which
     exists).
2. **Into a folder** (psh-68c.14). When the chosen entry is a folder (it ends in `/`) and the user presses Tab after
   Enter took it, a new completion starts inside it: that falls out of item 1 if Enter keeps the entry and Tab
   completes again. Check that it does with a row; add code only if it does not.
3. **Search** (psh-68c.14). Ctrl-S in an open menu starts a search, as fish's pager search: the typed text filters the
   entries (a substring of the entry, case-insensitive), Backspace removes from the filter, the arrows still move,
   Enter takes the chosen entry, Esc ends the search and closes the menu. Show the filter on the menu's first line (for
   example `search: rec`). Without Ctrl-S, letters go to the line as now.
4. **Folders only for `cd`** (psh-68c.15; `crates/psh/src/assist.rs` near the file walk). The argument of `cd`,
   `pushd` and `z` completes only folders (and the folders of `CDPATH` for `cd`). Copy how the completion of other
   commands chooses files; one place decides it. `z` is the zoxide integration's command
   (`crates/psh/integrations/zoxide.lua`): a spec for it with `psh.complete` there is fine if it is the smaller change.
5. **Docs.** The menu part of `docs/book/src/interactive.md`.

Not in this slice: mouse, a pager theme, fish's `Alt-Right` of the suggestion, other trial beads.

Budget: source about 150 lines; tests about 60 lines.

## Tests (red first)

Rows in the existing tables of `crates/psh/tests/interactive.rs` (the `COMPLETION_ROWS` table and its pattern): the
preview after Down (line shows the entry before Enter), a letter after a preview goes on from the entry, Esc puts back
the typed word, Enter keeps the entry without running, Tab after a folder lists its contents, Ctrl-S and a filter, and
`cd <Tab>` in a folder with a file and a folder lists only the folder.

## Your role: one worker on dev-01

One worker, in the `tdm` space `trial-b` on dev-01, branch `trial-b` (it starts on `origin/trial-a`; after PR 119
merges, rebase onto `origin/main`). Start no other agents. Commit and push the branch at each green step. Never push
`main`. Do not run `bd sync` and do not write to bd. Write your report to `~/reports/build-trial-b.md`, then stop. Ask
questions for the user in this terminal, one at a time. Git: a fix to an earlier commit of the branch is
`git commit --fixup=<sha>`; before you report, fold them with `GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash
origin/main` and push with `--force-with-lease`. Never merge main into the branch. Make file edits with the Edit or
Write tool, not shell heredocs. Quote paths in `rm` (`rm -f -- "${d:?}"/x`) and put no command substitution in an `rm`
line. Run long checks as `cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line, never for a pattern that a
clean run may not print. Run tests that start psh in a pty through `~/.config/herdr-core/sigclear setsid -w`.

## Constraints

- No new crate, no flake input, no CI change. Do not edit AGENTS.md, docs/progress.md, docs/roadmap.md or `.github/`.
- Do not weaken, skip or delete a test. If an existing row needs a change because the menu now previews, stop and ask
  the user in this terminal with the row and the reason.
- Before you report: `make quick`, `cargo nextest run -p psh-editor`, `cargo nextest run -p psh --test interactive`,
  `cargo clippy --workspace --all-targets -- -D warnings`, and `make mutants` once (zero missed in the critical
  modules).
- If you go over the budget, stop and ask the user with the numbers. If a check fails twice, stop and ask the user in
  this terminal.

## Done when

- Each new row was red before its change and is green after; the commands above pass; the branch is pushed.
- The report gives net source and test lines and the red and green output.
