# 0039: C5 Completion

bd: psh-cvo.3

## Goal

Completion with specs: `psh.complete` with the features of fish's `complete`, a menu with
descriptions, and specs for common commands that ship in the binary. Checklist lines: "Completion
specs with all fish `complete` features; file fallback", "Completion menu with descriptions".

## Design

- `psh.complete(command, spec)`, the format of 0010:
  - `flags`: `{ short = "v", long = "verbose", old = "name", desc = "...", arg = <args> }`
    (`old` is a one-dash long flag, `-name`; `arg` makes the flag take an argument);
  - `subcommands`: name to a nested spec with `desc`;
  - `args`: a list of words (or `{ word, desc }`), `psh.args.from("shell command")` (one word per line
    of its output, `word<TAB>desc` allowed), or a Lua function `fn(words, current)` that gives a list;
  - `condition = fn(words)`: the spec part applies only when it gives true;
  - `files = false`: no file completion; `wraps = "other"`: use the spec of another command too.
  - No spec: files and folders, as now (`assist.rs`).
- The editor menu: the first Tab inserts the common prefix (as now); with more than one match, the
  matches show below the line with their descriptions in aligned columns, and Tab and Shift-Tab move
  through them, Enter takes one, Esc or a typed key closes the menu. The redraw budget of 0017 holds.
  `psh_editor::Host::complete` gives each word with an optional description.
- Shipped specs: `git` (subcommands with descriptions, branches for `checkout`/`switch`), `cargo`,
  `make` (targets of the `Makefile` in the folder), `ssh` (hosts of `~/.ssh/config`). Lua files in
  `crates/psh/completions/`, embedded with `include_str!`, each loaded only at the first completion of
  its command (0017). A user spec for the same command replaces the shipped one.
- `flake.nix`: the source filter drops `.lua` files; add them (the user approved this edit). Run the
  static builds after it.
- Lua completion functions run in a `Lua::scope` entry from `Host::complete`.

## Files to read

- AGENTS.md, spec/decisions/0010, 0017, 0032
- `crates/psh/src/lua.rs`, `crates/psh/src/assist.rs` (completion now, quoting with `Quote::apply`),
  `crates/psh-editor/src/lib.rs` (`Host`), `crates/psh-editor/src/screen.rs`, `flake.nix` (the source
  filter)

## Plan

Red first, one row each: a short and a long flag with descriptions in the menu; a flag argument; a
subcommand, then its flags; args from a list, a command and a function; a condition; `files = false`;
`wraps`; the shipped `git checkout` branch list (a scratch git repo); `make` targets; Tab and
Shift-Tab and Enter in the menu; the file fallback; a completed word with a space or `;` is quoted.

Budget: 600 net source lines (the shipped `.lua` specs do not count).

Also: `nix build .#psh-static-x86_64` and `.#psh-static-aarch64` pass after the flake edit.

## Your role: one worker on dev-02

One worker, in the `tdm` space `c5-complete` on dev-02, branch `c5-complete`. Start no other agents. Commit and
push the branch at each green step; never push `main`. `bd sync` (under zsh) at start and end; append
notes to psh-cvo.3 with `--append-notes` (never `--notes`); never close a task. Write your report to
`~/reports/build-c5-complete.md`, then stop. A question for the user goes in this terminal. Four other M3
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

- On branch `c5-complete`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed.
- `make bench-check` passes (first prompt and redraw within 0017 and the baseline).
- The Proof cells of the checklist lines named in the Goal are filled.
- A vhs tape `docs/evidence/c5-complete.tape` shows the new behavior and one error case; record it with
  `docs/evidence/record.sh c5-complete` and put the GIF line and the last transcript frame in the report.
- The report gives the red and green result per behavior and the net source and test lines.
