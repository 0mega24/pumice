# 0040: Completion menu in the fish style

bd: psh-49q

## Goal

The completion menu of C5 (PR 25) looks like the fish pager. The user compared both
(`https://github.com/0mega24/pumice/blob/evidence/c5-psh-vs-fish.png?raw=true`) and chose the fish style.
Checklist line: "Completion menu with descriptions" (update its Proof cell).

## Design

1. One entry per flag. A flag with more than one form (`short`, `long`, `old`) is one menu entry. The
   entry shows the forms that match the typed word, two spaces between them: after `-` it shows
   `-n  --dry-run`, after `--` only `--dry-run`. Tab, Enter and the common prefix use the first form
   that matches (`-` inserts `-n`, `--d` inserts `--dry-run`). Data: each match gets an optional display
   text next to its word and description (`nil`/`None` for every match that is not a flag). The words
   stay what the line gets; only the menu shows the display text.
2. The typed prefix. In each shown form, the part that equals the typed word is bold and underlined
   (`\e[1;4m`), as in fish. A match whose text does not start with the typed word gets no mark.
3. The description goes in parentheses after two spaces: `-n  --dry-run  (Show what would run)`, in
   the color of the new theme style `description`, default yellow `\e[33m`. The chosen match uses the
   new theme style `chosen`, default reverse `\e[7m` (the `CHOSEN` constant now). The `DIM` color of the
   menu goes away.
4. `psh.theme { description = "...", chosen = "..." }` sets them: two rows in the `STYLES` table of
   `crates/psh-editor/src/screen.rs`; `set_theme` in lua.rs needs no change.
5. No change: the order (down the columns), paging and its footer, the keys, the width rules of
   `Menu::rows` (descriptions are cut first, a cut description keeps its closing parenthesis only when
   it fits; say what you chose in the report).

Not in this slice: search inside the menu, a prefix color in the theme, other fish pager colors.

## Files to read

- AGENTS.md, spec/decisions/0010, 0017
- `crates/psh-editor/src/menu.rs` (`Menu::rows`), `crates/psh-editor/src/screen.rs` (`Style`, `STYLES`,
  `Theme`), `crates/psh-editor/src/lib.rs` (`Found`, `Host::complete`, the common prefix)
- `crates/psh/src/complete.lua` (the `add` function and the flag loop at its end), `crates/psh/src/lua.rs`
  (`lua::complete`, `set_theme`), `crates/psh/src/assist.rs`
- The rows of `completion_rows` and `highlight_suggestion_and_completion` in `crates/psh/tests/interactive.rs`

## Plan

Red first, one row each, in the existing tables:
- `deploy -<Tab>` shows `-n  --dry-run  (Show what would run)` as one entry and inserts `-n`.
- `deploy --<Tab>` shows only the long forms; `deploy --d<Tab>` inserts `--dry-run`.
- The typed prefix has `\e[1;4m` in the menu bytes.
- The description is in parentheses with `\e[33m`; the chosen match has `\e[7m`.
- `psh.theme { description = "\27[35m", chosen = "\27[4m" }` changes both; `psh.theme { chosen = "x" }`
  gives the existing error.
- A one-column and a ten-column terminal still draw (the rows of PR 25).
Update the rows of PR 25 that expected the old bytes; say which in the report.

Budget: 80 net source lines.

## Your role: one worker on dev-02

One worker, in the `tdm` space `menu-fish` on dev-02, branch `menu-fish`. Start no other agents. Commit and
push the branch at each green step; never push `main`. Do not run `bd sync` or write bd: the orchestrator
writes bd. Write your report to
`~/reports/build-menu-fish.md`, then stop. A question for the user goes in this terminal. Another worker (C3)
runs on dev-02 at the same time and edits the editor and lua.rs:
before you report, `git merge origin/main` if `main` moved, and resolve such conflicts by keeping both.

## Constraints

- Copy the C1 pattern: an API is one entry in the `PRELUDE` of `crates/psh/src/lua.rs` and one `op`
  arm in `lua::call`; Lua values that must live across entries (functions, tables) stay in the Lua
  state (a table of the prelude), never in Rust globals. Lua reaches the shell only through
  `Lua::scope` entries (decision 0032). No `unsafe`.
- The Lua API exists only in an interactive shell (0010); script mode does not change.
- Tests: rows of the table tests in `crates/psh/tests/interactive.rs`, with a `config.lua` in a scratch
  `XDG_CONFIG_HOME` (the C1 rows show how). No copied test bodies.
- Scratch folders: remove them by a literal path (`rm -rf /home/omega24/tmp/x`), never by a variable.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `.config/` or
  `.github/`. `flake.nix` only where this brief says so.
- A check that fails twice: stop and ask the user in this terminal.

## Done when:

- On branch `menu-fish`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed.
- `make bench-check` passes (first prompt and redraw within 0017 and the baseline).
- The Proof cells of the checklist lines named in the Goal are filled.
- A vhs tape `docs/evidence/menu-fish.tape` shows the new behavior and one error case; record it with
  `docs/evidence/record.sh menu-fish` and put the GIF line and the last transcript frame in the report.
- The report gives the red and green result per behavior and the net source and test lines.
