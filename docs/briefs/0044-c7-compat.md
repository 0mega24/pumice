# 0044: C7c Compatibility additions

bd: psh-9bv (mise), psh-q8g (carapace), psh-br0 (not found), psh-cq5 (history search); C7 is psh-cvo.5

## Goal

Five small additions that the user chose after a survey of common shell plugins, in the patterns of
C7a (brief 0043, `crates/psh/integrations/`). Checklist: add a Proof to the line "Integrations:
starship, zoxide, fzf, direnv, atuin" for the new integrations, and to the M2 history line for the
search (or add one M3 line "History search by the typed text" if no line fits).

## Design

1. `psh.use("mise")`: runs `mise env --json` once at load, in the `cd` hook, and in the `post_exec`
   hook when the command's first word is `mise`. It sets each variable that the JSON gives (exported).
   It keeps the value that each variable had before mise first changed it, and puts that value back
   (or unsets it) when a later result no longer has the variable. Not at every prompt: the user chose
   `cd` plus `mise` commands. A comment in `mise.lua` says that mise's shims on `PATH` are the
   zero-cost choice.
2. `psh.use("carapace")`: a command with no psh spec (user, plugin or shipped) gets its matches from
   `carapace <command> export <command> <words...> <current>` (JSON: `Values` with `Value`, `Display`,
   `Description`; check the real format with `nix shell nixpkgs#carapace` and say it in the report).
   No match from carapace: the file fallback of C5 as now. One `carapace` run per Tab. Add one
   fallback hook in `crates/psh/src/complete.lua` (where `lookup` finds no spec); do not change the
   spec format.
3. `not_found` event: `psh.hook("not_found", fn(name, args))` runs after the "not found" message, in
   the interactive shell (find where the 127 of `crates/psh/src/exec.rs:777` is decided; when that is
   in a child after fork, the hook runs there, which is fine for a message). `psh.use("command-not-found")`
   adds a hint: with `pkgfile` on `PATH`, `pkgfile -b -- NAME` gives the packages (`NAME is in REPO/PKG`);
   else with `nix-locate`, the attribute of `bin/NAME` (`nix shell nixpkgs#ATTR`); else nothing.
4. History search on Up and Down (fish style): when the line is not empty at the first Up, Up and Down
   move only through history entries that contain that text, newest first, with no repeats and not the
   text itself; Down past the newest gives back the typed text. With an empty line, Up and Down step
   through all entries as now. In `step` of `crates/psh-editor/src/lib.rs`; no new key, no highlight.
5. Async segments wait for their first result for up to 30 ms before the prompt draws the
   placeholder, so a fast `starship` (about 8 ms) never shows `$ ` first. A slower one shows the
   placeholder and redraws as now (C2, `crates/psh/src/prompt.rs`). Keys typed during the wait are kept.

## Files to read

- AGENTS.md, spec/decisions/0009, 0010, 0016, 0017
- `crates/psh/integrations/*.lua` and how `psh.use` loads them (`crates/psh/src/lua.rs`, `plugin.lua`),
  `crates/psh/src/complete.lua`, `crates/psh/src/exec.rs` (not found), `crates/psh/src/prompt.rs`,
  `crates/psh-editor/src/lib.rs` (`step`), `crates/psh/src/script.rs` (hook events)
- The rows of `integration_rows` and `rows` in `crates/psh/tests/interactive.rs`

## Plan

Red first: commit the new rows alone, run them, and quote their failure in the report; then the code.
One row each, fake programs on `PATH` as in C7a: mise sets a variable at load, after `cd` into another
folder, after a `mise` command, and puts the old value back when the result drops it; carapace
matches with descriptions for a command with no spec, nothing for a command with a spec, the file
fallback when carapace gives none; `not_found` hook gets the name and the args; the pkgfile hint and
the nix-locate hint; Up with `gi` typed goes to the newest entry that contains `gi`, skips repeats,
Down comes back to `gi`; Up on an empty line is as before; the prompt of an async segment that
answers in 5 ms shows no placeholder, one that answers in 200 ms shows it first.

Budget: 120 net Rust source lines; new integration Lua: 150 lines, counted apart.

## Your role: one worker on dev-02

One worker, in the `tdm` space `c7-compat` on dev-02, branch `c7-compat`. Start no other agents. Commit and
push the branch at each green step; never push `main`. Do not run `bd sync` or write bd: the orchestrator
writes bd. Write your report to
`~/reports/build-c7-compat.md`, then stop. A question for the user goes in this terminal.
No other worker runs now;
before you report, `git merge origin/main` if `main` moved, and resolve such conflicts by keeping both.
If `git commit` or `git push` is denied, say so in the report and leave the work staged.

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
  `.github/`. No change to `flake.nix`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when:

- On branch `c7-compat`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed.
- `make bench-check` passes (first prompt and redraw within 0017 and the baseline).
- The Proof cells of the checklist lines named in the Goal are filled.
- A vhs tape `docs/evidence/c7-compat.tape` shows the new behavior and one error case; record it with
  `docs/evidence/record.sh c7-compat` and put the GIF line and the last transcript frame in the report.
- The report gives the red and green result per behavior and the net source and test lines.
