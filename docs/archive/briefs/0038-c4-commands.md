# 0038: C4 Commands, abbreviations and function docs

bd: psh-cvo.7

## Goal

`config.lua` adds commands written in Lua and abbreviations, and the shell lists documented
functions. Checklist lines: the commands and abbreviations part of "Lua: commands, aliases,
abbreviations, options, variables, `psh.run`, `psh.spawn`", and "Self-documenting functions
(`## name: text`) can be listed".

## Design

- `psh.command(name, fn, { desc = "..." })`: a regular builtin written in Lua. `fn(args)` gets the
  operands as a list, reads stdin with `io.read`, writes with `io.write`/`print` (redirections and
  pipes apply, as for any builtin), and gives the exit status (an integer; nil is 0; a Lua error
  prints the place and gives 1). Lookup order: special builtins, functions, builtins (with these),
  `PATH`. In a pipeline it runs in the forked child like any builtin.
- `psh.abbr(name, text, { anywhere = false })`: when the user types Space or Enter after the word
  `name` in command position (or anywhere, with the option), the word is replaced in the line by
  `text` (fish abbreviations). History saves the expanded line. Not in scripts.
- Function docs: while the shell reads a startup file or a `.` file, a line `## name: text` (the user's
  `.zshrc` style) records `name` and `text`. The builtin `doc` lists them as `name  text`, sorted;
  `doc name` gives one, status 1 when unknown. It also lists the `desc` of Lua commands. It works in
  every mode (the docs come from the shell files, not from Lua).

## Files to read

- AGENTS.md, spec/decisions/0010, 0026, 0032
- `crates/psh/src/lua.rs`, `crates/psh/src/builtin.rs` (the table, `run`), `crates/psh/src/exec.rs`
  (command lookup), `crates/psh/src/script.rs` (`source`, `run_sourced`), `crates/psh-editor/src/lib.rs`
  (where Space and Enter are handled)

## Plan

Red first, one row each: a Lua command with args, stdin and status; one in a pipeline; one that
errors; a function with the same name wins; an abbr at Space and at Enter (history has the
expansion); not in argument position unless `anywhere`. `doc`: own suite cases (a `.` file with
`## name: text` lines), since it works in scripts too.

Budget: 250 net source lines.

## Your role: one worker on dev-02

One worker, in the `tdm` space `c4-commands` on dev-02, branch `c4-commands`. Start no other agents. Commit and
push the branch at each green step; never push `main`. `bd sync` (under zsh) at start and end; append
notes to psh-cvo.7 with `--append-notes` (never `--notes`); never close a task. Write your report to
`~/reports/build-c4-commands.md`, then stop. A question for the user goes in this terminal. Four other M3
workers run on dev-02 at the same time and also add `op` arms to `lua::call` and lines to the prelude:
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

- On branch `c4-commands`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed.
- `make bench-check` passes (first prompt and redraw within 0017 and the baseline).
- The Proof cells of the checklist lines named in the Goal are filled.
- A vhs tape `docs/evidence/c4-commands.tape` shows the new behavior and one error case; record it with
  `docs/evidence/record.sh c4-commands` and put the GIF line and the last transcript frame in the report.
- The report gives the red and green result per behavior and the net source and test lines.
