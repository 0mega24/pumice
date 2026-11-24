# 0046: Fixes from the M3 exit port

bd: psh-c6c (1), psh-0yr (2), psh-3kd (3), psh-vfd (4), psh-npi (5)

## Goal

The five psh bugs that the port of a real `.zshrc` found (brief 0045). The M3 exit waits for them.

## Design

1. psh-c6c: `alias cd=z` breaks `z`: zoxide.lua runs `cd -- DIR` through `psh.run`, and the alias makes it
   `z -- DIR`. Every shell command that an integration in `crates/psh/integrations/` runs through
   `psh.run` uses `command NAME` for a builtin or program (so no alias or function of the user can take
   its place). Do not change alias expansion in `psh.run` (POSIX: aliases expand in all shell code).
2. psh-0yr: the `pre_exec` and `post_exec` hooks get the command text after alias expansion
   (`crates/psh/src/script.rs:261`). They must get the text as the user typed it, as `history_add` does
   (zsh `preexec` does the same). This reaches atuin and window titles.
3. psh-3kd: `psh.use` in `config.lua` looks for its program before `.pshrc` sets `PATH` (0003 order).
   `psh.use` keeps the names in order; the integrations load after the last startup file, in that order
   (the last one still owns Ctrl-R), and the `PATH` check happens then. An unknown name stays an error at
   the `psh.use` call.
4. psh-vfd: a syntax error in a file read with `.` (also from `.pshrc` or `ENV`) gives `psh: line N:
   ...`. The message names the file: `psh: FILE: line N: ...`, as for a script file. The exit of 0031
   does not change.
5. psh-npi: `z` as zoxide's own init does it: no argument is `cd ~`; `-` is `cd -`; one argument that is
   a folder is `cd` to it; else `zoxide query --exclude "$PWD" -- ARGS`. (`z +N` needs the dir stack:
   M4, not here.)

## Files to read

- AGENTS.md, spec/decisions/0003, 0010, 0016, 0031
- `crates/psh/integrations/*.lua`, `crates/psh/src/lua.rs` (`psh.use`), `crates/psh/src/plugin.lua`,
  `crates/psh/src/script.rs` (startup, hooks), the error report of a script file (search for where
  `line N:` is formed)

## Plan

Red first: commit the new rows alone, run them, quote their failure in the report; then the code. One
row each: `alias cd=z` then `z DIR` changes folder; a `pre_exec` hook gets `ll a` for `alias ll='echo hi'`;
`psh.use("x")` in config.lua with `x` only on a `PATH` that `.pshrc` sets works; `psh -c` with a `.` of a
file with `a=(1 2)` names that file (own suite case); `z -`, and `z sub` with the current folder excluded.

Budget: 60 net Rust source lines; integration Lua: 30.

## Your role: one worker on dev-02

One worker, in the `tdm` space `port-fixes` on dev-02, branch `port-fixes`. Start no other agents. Commit and
push the branch at each green step; never push `main`. Do not run `bd sync` or write bd: the orchestrator
writes bd. Write your report to
`~/reports/build-port-fixes.md`, then stop. A question for the user goes in this terminal.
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

- On branch `port-fixes`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed.
- `make bench-check` passes (first prompt and redraw within 0017 and the baseline).
- A vhs tape `docs/evidence/port-fixes.tape` shows the new behavior and one error case; record it with
  `docs/evidence/record.sh port-fixes` and put the GIF line and the last transcript frame in the report.
- The report gives the red and green result per behavior and the net source and test lines.
