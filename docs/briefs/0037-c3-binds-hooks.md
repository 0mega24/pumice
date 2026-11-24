# 0037: C3 Binds and hooks

bd: psh-cvo.6

## Goal

`config.lua` binds keys and reacts to shell events. Checklist lines: "Lua: keybinds and editor
options", "Lua: hooks (`startup`, `prompt`, `pre_exec`, `post_exec`, `cd`, `history_add`, `exit`)".

## Design

- `psh.bind(key, action)`: `key` is one chord: `"ctrl-g"`, `"alt-x"`, `"f5"`, `"ctrl-left"` (no key
  sequences). `action` is the name of an `Action` of `psh-editor` (the names exist for this, 0009) or
  a Lua function `fn(line, cursor)` that gives the new `line, cursor` (nil: no change). The function
  runs with the terminal in its normal mode, so it can run a full-screen program (fzf, C7), and the
  prompt and line are drawn again after it. A bad key or action name is a Lua error with the place.
- `psh.editor { mode = "vi" | "emacs" }`, the same as `set -o vi` / `set -o emacs`.
- `psh.hook(event, fn)`, more than one function per event, in order:

  | Event | Arguments | When |
  |---|---|---|
  | `startup` | - | after all startup files |
  | `prompt` | status | before each prompt |
  | `pre_exec` | command text | after Enter, before the command runs |
  | `post_exec` | command text, status, duration (seconds) | after it ends |
  | `cd` | old dir, new dir | after the directory changes (also `cd` in a function) |
  | `history_add` | line | before the line is saved; `false` skips it |
  | `exit` | status | before the `EXIT` trap |

  An error prints the file and line. A function that fails 3 times in a row is turned off for the
  session, with one message (0010).
- `psh.history.search(text, limit)` gives the newest matching lines; `psh.history.add(line)` adds one.

## Files to read

- AGENTS.md, spec/decisions/0009, 0010, 0011, 0032
- `crates/psh/src/lua.rs`, `crates/psh/src/script.rs` (`run_stdin`, `run_loop`, history),
  `crates/psh/src/history.rs`, `crates/psh/src/builtin.rs` (`cd`), `crates/psh-editor/src/keymap.rs`
  (`Action`, the tables), `crates/psh-editor/src/lib.rs`

## Plan

Red first, one row each: a bind to an action name; a bind to a Lua function that changes the line; a
Lua bind that runs a program (`psh.run("printf x")` or `os.execute`) and the prompt comes back; mode
vi; each hook event once (one row can cover several); `history_add` returning `false`; a hook that
fails 3 times is turned off; `psh.history.search`.

Budget: 350 net source lines.

## Your role: one worker on dev-02

One worker, in the `tdm` space `c3-hooks` on dev-02, branch `c3-hooks`. Start no other agents. Commit and
push the branch at each green step; never push `main`. `bd sync` (under zsh) at start and end; append
notes to psh-cvo.6 with `--append-notes` (never `--notes`); never close a task. Write your report to
`~/reports/build-c3-hooks.md`, then stop. A question for the user goes in this terminal. Four other M3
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

- On branch `c3-hooks`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed.
- `make bench-check` passes (first prompt and redraw within 0017 and the baseline).
- The Proof cells of the checklist lines named in the Goal are filled.
- A vhs tape `docs/evidence/c3-hooks.tape` shows the new behavior and one error case; record it with
  `docs/evidence/record.sh c3-hooks` and put the GIF line and the last transcript frame in the report.
- The report gives the red and green result per behavior and the net source and test lines.
