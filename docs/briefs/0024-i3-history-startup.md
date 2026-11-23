# 0024: I3 History and startup files

bd: psh-xhl.4 (epic psh-xhl, M2). Roadmap: M2 slice I3. With I1 and I2 this gives U2.

## Goal

An interactive `psh` keeps a history file that sessions share (0011), recalls lines with Up, Down and
Ctrl-R, and has `fc`. It reads the startup files of 0003 that need no Lua: `~/.profile` for a login
shell and `~/.pshrc` with its guard.

## Your role: lead on dev-02

One lead worker, in the `tdm` space `i3-history` on dev-02, branch `i3-history`. Start no other agents.
Commit and push the branch at each green step; never push `main`. `bd sync` (under zsh) at start and
end; append notes to psh-xhl.4; never close a task. When you are done, the orchestrator opens the PR and
a separate reviewer reads it. Write your report to `~/reports/build-i3-history.md`, then stop. A
question for the user goes in this terminal.

## Files to read

- AGENTS.md, docs/review.md (also "Evidence"), spec/decisions/0003 (startup files), 0011 (history),
  0028
- `crates/psh-editor/src/lib.rs` (`Editor`: history goes here), `crates/psh/src/script.rs` (the
  interactive loop, the `PS1` shortcut), `crates/psh/src/main.rs` (options)
- `crates/psh/tests/interactive.rs` and its pty helper
- XCU `fc`, 2.5.3 (`HISTFILE`, `HISTSIZE`, `PS1` and `!`), `sh` (login shell: `-l` is not POSIX; a
  login shell is one whose `argv[0]` starts with `-`)

## Plan

1. Red first: rows in `interactive.rs` for Up, Down, Ctrl-R, a second session that sees the first one's
   line, `fc -l`, `~/.pshrc` loaded, the guard. Each row runs with its own `HOME` and
   `XDG_DATA_HOME` in a scratch folder.
2. History file, 0011: `$XDG_DATA_HOME/pumice/history` (default `~/.local/share`), mode 0600, JSON
   lines `{"t", "cmd", "cwd", "exit", "dur_ms", "sid"}`. Append under `flock`. At each prompt, read the
   entries that other sessions appended after this session's offset. Over `history_size` entries
   (default 10,000; `HISTSIZE` sets it), write a compact copy and rename it over the file.
   `ignore_dups` and `ignore_space` are on by default (options come with Lua in M3).
3. Editor: Up and Down walk the history; Ctrl-R searches back for a substring, Enter takes the match,
   Ctrl-G or Ctrl-C leaves the search. The line being edited comes back after Down past the newest
   entry.
4. `fc` (XCU): `-l`, `-n`, `-r`, `-s` with `old=new`, `-e` and `FCEDIT`. `!` in `PS1` is the history
   number, `!!` a literal `!`; remove that `shortcut:` comment.
5. Startup (0003, no Lua): a login shell (`argv[0]` starts with `-`) reads `~/.profile` first. An
   interactive shell reads `$ENV` (POSIX, as now), then `~/.pshrc`, whole. A script (`-c`, a file,
   stdin) reads `~/.pshrc` until the guard: a top-level `return` ends the file, as in a dot script.
   `--pure` reads no startup file. New builtin `is-interactive`.

## Constraints

- JSON: the user chose the crate `serde_json` (no `serde` derive; use `serde_json::Value` or `json!`).
  Write decision record 0029 for it first (reason: 0011 here, and later the `--agent` errors of 0012
  and the data pipeline of 0004). `make deny` must pass with it.
- The history file can hold another user's commands only if the mode is wrong: create it 0600 and do
  not follow a symlink you did not create. A bad line in the file is skipped, never fatal.
- `make posix` must not read a real `~/.pshrc`: the suites run with a scratch `HOME`, or `--pure`;
  find which and say so. Counts for yash-m1, the smoosh target and own do not go down.
- Not in this slice: `psh history import` (I6), `config.lua` and Lua options (M3), keymaps (I4).
- Budget: 600 net source lines. Over it, stop and say why.
- Lean rules and 0028. Evidence: a recording (`docs/evidence/i3-history.tape`) with two sessions that
  share history, Up, Ctrl-R, `fc -l`, and `.pshrc` loaded.
- Scratch folders: remove them by a literal path (`rm -rf /home/omega24/tmp/x`), never by a variable.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `flake.nix`,
  `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when:

- On branch `i3-history`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed.
- `make posix PSH_POSIX_SUITES="yash smoosh own m2"`: yash-m1, the smoosh target and own stay at 100%;
  the report gives yash-m2 before and after, and the `fc` cases.
- docs/v1-checklist.md: the Proof cell of the history line names the tests.
- The report gives the red and green results, the net source and test lines, the evidence Markdown and
  the last transcript frame.
