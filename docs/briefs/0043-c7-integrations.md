# 0043: C7a Built-in integrations

bd: psh-cvo.5

## Goal

The five integrations of decision 0016, turned on with `psh.use(name)` in `config.lua`. Checklist
lines: the M3 lines for starship, zoxide, fzf, direnv and atuin (fill their Proof cells). The M3 exit
port of the user's `.zshrc` is a later slice (C7b), not this one.

## Design

- `psh.use(name)`: loads the built-in plugin `name`, embedded in the binary with `include_str!`, in the
  C6 plugin format (decision 0015: the integrations use the same format). A name that is not one of the
  five is an error with the name. When the program is not on `PATH`, `psh.use` does nothing and prints
  nothing (0016). Interactive only (0010), like `psh.plugin`.
- `starship`: the prompt is `starship prompt` with `--status`, `--cmd-duration` (ms), `--jobs` and
  `--terminal-width`, and `STARSHIP_SHELL=psh`, through an async segment of C2, so a slow starship never
  blocks the keys; the right prompt from `starship prompt --right`. If the async segment of C2 can not
  take arguments that change at each prompt, let `async` also be a function that gives the argv (the
  smallest change in `prompt.rs`/`lua.rs`). The duration comes from the `post_exec` hook, which already
  gives the seconds.
- `zoxide`: the `cd` hook runs `zoxide add -- "$PWD"`; command `z ARGS` runs `zoxide query -- ARGS` and
  `cd`s to the result (no args: `cd ~`; one arg that is a folder: `cd` to it); `zi` uses
  `zoxide query -i`.
- `fzf`: Ctrl-R puts the history (newest first) into `fzf` and replaces the line with the choice; Ctrl-T
  inserts the chosen file (`fzf` default command, or `FZF_CTRL_T_COMMAND`), quoted; Alt-C `cd`s to the
  chosen folder (`FZF_ALT_C_COMMAND`). fzf needs the terminal: use the bind-to-program path of C3
  (the editor gives the terminal back while it runs). Esc in fzf changes nothing.
- `direnv`: at each `prompt` event, `direnv export json`; set and unset the variables it gives
  (exported). Its error output goes to stderr as direnv writes it.
- `atuin`: `pre_exec` runs `atuin history start -- CMD` and keeps the id; `post_exec` runs
  `atuin history end --exit STATUS --duration NS ID` in the background; Ctrl-R runs `atuin search -i`
  (it writes the choice to stderr: read it from there) and puts the choice in the line. When both
  `fzf` and `atuin` are used, the last `psh.use` owns Ctrl-R.
- Bench (0035 bench shell): add `starship` to `devShells.bench` and rows "first prompt with starship"
  for psh (`psh.use("starship")`) and zsh (`eval "$(starship init zsh)"`), with the same
  `starship.toml`. Bench and test only packages are allowed in the flake without asking.

## Files to read

- AGENTS.md, spec/decisions/0009, 0010, 0015, 0016, 0033
- `crates/psh/src/plugin.lua`, `crates/psh/src/builtin/plugin.rs` (how a plugin loads), `crates/psh/src/lua.rs`
  (PRELUDE, `psh.bind`, `psh.hook`, `psh.prompt`, `psh.run`, `psh.spawn`), `crates/psh/src/prompt.rs`
  (async segments), `crates/psh/src/script.rs` (hook events), `bench/`, `flake.nix` (`benchShell`)

## Plan

Red first, one row each, with fake programs (small `sh` scripts) on `PATH` in the scratch folder: each
integration does nothing when its program is missing; starship prompt text and the arguments it got
(status after `false`, duration, jobs); zoxide `add` after `cd`, `z foo` goes to the folder the fake
gives; fzf Ctrl-R puts the fake's choice in the line, Ctrl-T inserts a quoted file name, Alt-C changes
folder; direnv sets and unsets a variable; atuin `start`/`end` get the command and the status, Ctrl-R
gives the choice; `psh.use('nope')` is an error. Commit the red rows before the code and quote their
failure in the report.

Budget: 250 net Rust source lines; the embedded integration Lua files: 300 lines, counted apart.

## Your role: one worker on dev-02

One worker, in the `tdm` space `c7-integrations` on dev-02, branch `c7-integrations`. Start no other agents. Commit and
push the branch at each green step; never push `main`. Do not run `bd sync` or write bd: the orchestrator
writes bd. Write your report to
`~/reports/build-c7-integrations.md`, then stop. A question for the user goes in this terminal.
No other worker runs now;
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
  `.github/`. `flake.nix` only for the bench shell (this brief).
- A check that fails twice: stop and ask the user in this terminal.

## Done when:

- On branch `c7-integrations`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed.
- `make bench-check` passes (first prompt and redraw within 0017 and the baseline).
- The Proof cells of the checklist lines named in the Goal are filled.
- A vhs tape `docs/evidence/c7-integrations.tape` shows the new behavior and one error case; record it with
  `docs/evidence/record.sh c7-integrations` and put the GIF line and the last transcript frame in the report.
- The report gives the red and green result per behavior and the net source and test lines.
