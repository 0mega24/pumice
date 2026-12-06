# 0042: C6b psh.spawn

bd: psh-uei

## Goal

`psh.spawn` of 0010 and 0015: a helper program with a JSON-lines channel. Checklist line: "Lua:
commands, aliases, abbreviations, options, variables, `psh.run`, `psh.spawn`" (its `psh.spawn` part is
open).

## Design

- `local h = psh.spawn(argv)`: `argv` is a list of strings; `argv[1]` is a program name with no `/`,
  found on `PATH` only. A program whose real path is under `$XDG_DATA_HOME/pumice/plugins` is refused
  (0015: pumice never runs a binary from a plugin download). The helper gets pipes for stdin and stdout,
  `/dev/null` for stderr, its own process group, and the default signal dispositions and mask (copy how
  the async prompt commands of C2 start in `crates/psh/src/prompt.rs`).
- `h:call(method, params)`: writes one line `{"id": N, "method": method, "params": params}` (N counts up
  per handle), then reads lines until the one with that `id`. Gives `result`; a reply with `error` raises
  a Lua error with its text. Lines with another `id` or that are not JSON are skipped. Lua values to JSON
  and back: nil/null, booleans, numbers, strings, tables (a sequence is an array, else an object with
  string keys); a value that can not convert is a Lua error.
- Ctrl-C while `call` waits: the call raises an error ("interrupted"), the handle closes.
- `h:close()`: closes stdin, waits up to 100 ms, then SIGKILL to the group, and reaps it. A handle that is
  garbage-collected or open when the shell exits is closed the same way (use the exit path of the C2
  prompt commands). A call on a closed handle, or after the helper ended, is an error.
- Interactive shell only (0010). No async calls, no notifications from the helper (not in this slice).

## Files to read

- AGENTS.md, spec/decisions/0009, 0010, 0015, 0029, 0032
- `crates/psh/src/lua.rs` (PRELUDE, `lua::call`, how `psh.run` and async segments reach Rust),
  `crates/psh/src/prompt.rs` (process group, signals, descriptors, reaping, exit path),
  `crates/psh/src/sys.rs`

## Plan

Red first, one row each (pty rows, helpers are small `sh` scripts written to a scratch folder on
`PATH`): a call and its result (nested table); an `error` reply; lines with another id and non-JSON lines
are skipped; a helper that ends gives an error; Ctrl-C during a call that never replies; `close` ends a
helper that ignores SIGTERM and stdin EOF; a name with `/` and a program under the plugins folder are
refused; a value that can not convert (a function) is an error; no stray process after `exit`.

Budget: 200 net source lines.

## Your role: one worker on dev-02

One worker, in the `tdm` space `c6-spawn` on dev-02, branch `c6-spawn`. Start no other agents. Commit and
push the branch at each green step; never push `main`. Do not run `bd sync` or write bd: the orchestrator
writes bd. Write your report to
`~/reports/build-c6-spawn.md`, then stop. A question for the user goes in this terminal. One other M3
worker (C6a) runs on dev-02 at the same time and also adds `op` arms to `lua::call` and lines to the prelude:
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
- Use `serde_json::Value` (0029); no new crate. Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `.config/` or
  `.github/`. `flake.nix` only where this brief says so.
- A check that fails twice: stop and ask the user in this terminal.

## Done when:

- On branch `c6-spawn`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed.
- `make bench-check` passes (first prompt and redraw within 0017 and the baseline).
- The Proof cells of the checklist lines named in the Goal are filled.
- A vhs tape `docs/evidence/c6-spawn.tape` shows the new behavior and one error case; record it with
  `docs/evidence/record.sh c6-spawn` and put the GIF line and the last transcript frame in the report.
- The report gives the red and green result per behavior and the net source and test lines.
