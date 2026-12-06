# 0036: C2 Prompt

bd: psh-cvo.2

## Goal

`config.lua` draws the prompt: `psh.prompt { left, right, transient }`, `psh.theme`, and async
segments that redraw when their command ends. Checklist lines: "Transient prompt", "Async prompt
segments", "Lua: prompt and theme".

## Design

- `psh.prompt { left = seg, right = seg, transient = seg }`. A segment is a string, a Lua function
  that gives a string (it runs before each prompt), or a list of segments joined in order. Escape
  sequences in the text are colors (the editor already measures prompts without them).
- `right`: drawn at the right edge of the first prompt line; left out when the line is too narrow.
- `transient`: after Enter, the accepted line is drawn again with this prompt in place of `left`, so
  the scrollback stays short (fish/starship behavior).
- Async segment: `{ async = { "git", "status", "--porcelain" }, render = function(out, status) ... end,
  placeholder = "" }`. Before each prompt the shell starts the command without waiting (no shell, an
  argv; stdin `/dev/null`), draws the prompt with the last text of that segment (or `placeholder`),
  and redraws the prompt in place when the command ends: its stdout fd goes into the one `poll` of
  the editor (0009). A new prompt kills the command of the old one. A Lua state is not `Send`
  (0009): no threads.
- `psh.theme { command = "\27[32m", unknown = ..., keyword, string, variable, operator, comment,
  error, suggestion }`: SGR strings for the `Style` of `psh-editor`.
- Which prompt is in effect: the one set last, so a `PS1` that `~/.pshrc` sets after `config.lua`
  wins (0003). A segment function that fails prints the error once (file and line) and the prompt
  falls back to `PS1`.
- `psh.spawn` (the JSON-lines helper of 0015) is not in this slice: C6 brings it.

## Files to read

- AGENTS.md, spec/decisions/0009, 0010, 0017, 0032
- `crates/psh/src/lua.rs`, `crates/psh/src/script.rs` (`read_next`, prompts), `crates/psh-editor/src/`
  (`lib.rs` `read`, `Session`, the event loop and `wake`, `screen.rs` layout and `escapes`)

## Plan

Red first, one row each: a string left prompt; a function segment that shows `$?`; a right prompt
(and its drop on a narrow terminal); the transient prompt after Enter; an async segment (a fake
command that sleeps 0.2 s and prints `X`): the prompt shows the placeholder, then `X` with no key
press; a failing segment: error once, `PS1` used; `PS1` in `.pshrc` wins; a theme color in the
highlighted line.

Budget: 350 net source lines.

## Your role: one worker on dev-02

One worker, in the `tdm` space `c2-prompt` on dev-02, branch `c2-prompt`. Start no other agents. Commit and
push the branch at each green step; never push `main`. `bd sync` (under zsh) at start and end; append
notes to psh-cvo.2 with `--append-notes` (never `--notes`); never close a task. Write your report to
`~/reports/build-c2-prompt.md`, then stop. A question for the user goes in this terminal. Four other M3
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

- On branch `c2-prompt`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed.
- `make bench-check` passes (first prompt and redraw within 0017 and the baseline).
- The Proof cells of the checklist lines named in the Goal are filled.
- A vhs tape `docs/evidence/c2-prompt.tape` shows the new behavior and one error case; record it with
  `docs/evidence/record.sh c2-prompt` and put the GIF line and the last transcript frame in the report.
- The report gives the red and green result per behavior and the net source and test lines.
