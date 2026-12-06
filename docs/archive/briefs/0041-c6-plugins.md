# 0041: C6a Plugin manager

bd: psh-cvo.4

## Goal

Plugins as in 0015, changed by 0033: the `plugin` built-in, `plugins.lock` in JSON, `psh.plugin` in
`config.lua`, the `plugin.lua` manifest and lazy load. Checklist line: "Plugin manager: add, update,
remove, list; lock file; lazy load". `psh.spawn` is a separate slice (C6b, brief 0042).

## Design

- `plugin add SOURCE [TAG]`: SOURCE is a git URL, or `github.com/owner/repo` (gives
  `https://github.com/owner/repo`). It runs the `git` program: `git clone` into
  `$XDG_DATA_HOME/pumice/plugins/<name>` (`<name>` from `plugin.lua`; a clone with no valid manifest is
  removed and is an error), then `git checkout TAG` when given. It writes the name, URL and commit to
  `plugins.lock` (0033). `plugin update [NAME...]`: `git fetch`, then the tag of `psh.plugin`, else the
  default branch of the remote; it writes the new commit. `plugin remove NAME`: removes the folder and
  the lock entry. `plugin list`: one line per plugin, `name commit-short url` (a local path shows `local`).
  Errors go to stderr with status 1; git output goes to stderr. Works in every mode (it changes only
  files), but loads nothing.
- `git` must not ask for a password: run it with `GIT_TERMINAL_PROMPT=0`. No submodules, no hooks,
  nothing from the clone runs (0015).
- `psh.plugin(source, { tag = "v1.2" })` in `config.lua` (interactive only, 0010): declares a plugin. A
  source that is a folder path (starts with `/`, `~/` or `./`) loads from there, with no lock entry. A
  declared plugin that is not installed gives one line on stderr, `psh: plugin NAME is not installed: plugin add SOURCE`, and the shell goes on.
- `plugin.lua` (a Lua file that returns a table): `name` (required, `[a-z0-9_-]+`), `version`, `psh`
  (minimum psh version; a newer one than this psh is an error with the name), `requires` (programs; a
  missing one gives one warning, the plugin still loads), `lazy = { commands = {...}, completions =
  {...}, events = {...} }`. The manifest runs with no access to `psh` (an empty environment table).
- Load: `lua/<name>/init.lua` of the plugin runs; `require("<name>")` and `require("<name>.x")` find files
  under each loaded plugin's `lua/` (add the plugin to `package.path`); `completions/*.lua` of the plugin
  are completion specs, loaded like the shipped ones of C5.
- Lazy: with `lazy`, the plugin loads at the first use of one of its commands (a stub command that loads
  the plugin, then runs the real one with the same arguments), the first completion of one of its
  `completions`, or the first time one of its `events` fires (before the hooks of that event run). With
  no `lazy`, it loads at startup after `config.lua`. A plugin loads once; an error while it loads names
  the plugin and the file, and the shell goes on (as a `config.lua` error).
- Plugins load only in an interactive shell (0015); script mode, `-c`, `--pure`, `--agent` and restricted
  mode never read `psh.plugin` (they never read `config.lua`).

## Files to read

- AGENTS.md, spec/decisions/0010, 0015, 0017, 0029, 0032, 0033
- `crates/psh/src/lua.rs` (PRELUDE, `lua::call`, `lua::command`, `host.fire`, `lua::complete` and the
  shipped specs `include_str!` table), `crates/psh/src/complete.lua`, `crates/psh/src/builtin.rs` (the
  table of built-ins), `crates/psh/src/history.rs` (`serde_json` use, file writes)
- The rows of `lua_rows` and `completion_rows` in `crates/psh/tests/interactive.rs`

## Plan

Red first, one row each (pty rows with `config.lua` and local git repos made in the scratch folder; no
network): `plugin add` of a local repo writes the folder and the lock; `plugin list`; `plugin update`
moves to a new commit; `plugin remove`; a bad manifest; a lock file that is not JSON; `psh.plugin` of an
installed plugin loads it; a missing one warns; a folder path loads in place; lazy load by command, by
completion and by event (and not before); `require` of a plugin module; a load error names the plugin;
`psh -c` does not load plugins. Command-line cases of `plugin` (no pty needed) are own suite cases.

Budget: 450 net source lines.

## Your role: one worker on dev-02

One worker, in the `tdm` space `c6-plugins` on dev-02, branch `c6-plugins`. Start no other agents. Commit and
push the branch at each green step; never push `main`. Do not run `bd sync` or write bd: the orchestrator
writes bd. Write your report to
`~/reports/build-c6-plugins.md`, then stop. A question for the user goes in this terminal. One other M3
worker (C6b) runs on dev-02 at the same time and also adds `op` arms to `lua::call` and lines to the prelude:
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
- Use `serde_json::Value` for the lock (0029, 0033); no new crate. Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `.config/` or
  `.github/`. `flake.nix` only where this brief says so.
- A check that fails twice: stop and ask the user in this terminal.

## Done when:

- On branch `c6-plugins`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed.
- `make bench-check` passes (first prompt and redraw within 0017 and the baseline).
- The Proof cells of the checklist lines named in the Goal are filled.
- A vhs tape `docs/evidence/c6-plugins.tape` shows the new behavior and one error case; record it with
  `docs/evidence/record.sh c6-plugins` and put the GIF line and the last transcript frame in the report.
- The report gives the red and green result per behavior and the net source and test lines.
