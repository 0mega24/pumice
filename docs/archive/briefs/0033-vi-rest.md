# 0033: The rest of the vi commands

bd: psh-xhl.9

## Goal

The vi mode has the XCU vi-mode commands that I4b (PR 10) left out: `r`, `~`, `.`, `n`, `N`, `v`,
`O`, Backspace as a move left in command mode, and a count with `cw` (`2cw`). Each works as in the
XCU `sh` page, "vi Line Editing Command Mode", and as in dash `-o vi` where the page leaves a detail
open.

- `r c`: replace the character under the cursor with `c` (with a count: that many characters).
- `~`: toggle the case of the character and move right (with a count).
- `.`: repeat the last command that changed the line, with its count, or with a new count.
- `n`, `N`: repeat the last `/` or `?` search, in the same or the other direction.
- `v`: edit the line in `fc -e ${VISUAL:-${EDITOR:-vi}}` and run it. The editor crate does not run
  commands: return an action to the shell, as `ViSearch` does, and let the shell use the `fc` code.
- `O`: psh-xhl.9 names it, but the orchestrator finds no `O` in the XCU vi mode. Check the page. If it
  is not there, leave it out and say so in the report.
- Backspace in command mode moves left, as `h`.

## Your role: one worker on dev-02

One worker, in the `tdm` space `vi-rest` on dev-02, branch `vi-rest`. Start no other agents. Commit
and push the branch at each green step; never push `main`. `bd sync` (under zsh) at start and end;
append notes to psh-xhl.9 with `--append-notes` (never `--notes`); never close a task. Write your
report to `~/reports/build-vi-rest.md`, then stop. A question for the user goes in this terminal.

## Files to read

- AGENTS.md, spec/decisions/0028
- `crates/psh-editor/src/vi.rs` (`command`, `simple`, `operate`, `motion`, `repeat`, `MAX_COUNT`),
  `crates/psh-editor/src/keymap.rs` (the `Action` enum and the tables)
- `crates/psh/src/builtin/fc.rs` (the edit path for `v`), `crates/psh/tests/interactive.rs` `vi_rows`
- XCU `sh`, "Command Line Editing", vi mode

## Plan

One command at a time: a row in `vi_rows` first (red), then the code (green), then the next. Copy the
pattern of `vi.rs`: an `Action` in the table, one arm in `simple` or `operate`, counts through
`repeat`. `.` keeps the last changing command and its count in the `Vi` state; no second table.

## Constraints

- Budget: 150 net source lines. Tests: rows in `vi_rows` only.
- No new module or trait. No new crate.
- Record evidence: a vhs tape `docs/evidence/vi-rest.tape` that shows `r`, `~`, `.`, `n` and `v`; run
  `docs/evidence/record.sh vi-rest` on dev-02 after `make build` and put the printed GIF line and the
  last frame of the transcript in your report.
- Scratch folders: remove them by a literal path (`rm -rf /home/omega24/tmp/x`), never by a variable.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `flake.nix`,
  `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when:

- On branch `vi-rest`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed.
- `nix develop -c cargo nextest run -p psh --test interactive` passes with the new rows.
- The M2 vi Proof cell in docs/v1-checklist.md names the new rows.
- The report gives the red and green results per command, and the net source lines.
