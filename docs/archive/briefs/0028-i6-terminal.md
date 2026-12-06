# 0028: I6 Terminal integration, history import, event loop, bench

bd: psh-xhl.3 (epic psh-xhl, M2), psh-xhl.8 (the resize poll). Roadmap: M2 slice I6. The transient
prompt and async segments moved to M3 (the user's choice: they need the Lua prompt API).

## Goal

Terminals that know OSC 133 and OSC 7 see where each prompt, command and output starts, and the
current folder. `psh history import` brings in old zsh, bash and fish history. The editor waits on one
`poll` for keys and signals, so a resize is drawn at once and an idle shell does not wake up. `make
bench` measures the budgets of 0017, and `make bench-check` fails on a regression.

## Your role: lead on dev-02

One lead worker, in the `tdm` space `i6-terminal` on dev-02, branch `i6-terminal`. Start no other
agents. Commit and push the branch at each green step; never push `main`. `bd sync` (under zsh) at start
and end; append notes (`--append-notes`, never `--notes`) to psh-xhl.3 and psh-xhl.8; never close a
task. When you are done, the orchestrator opens the PR and a separate reviewer reads it. Write your
report to `~/reports/build-i6-terminal.md`, then stop. A question for the user goes in this terminal.

## Files to read

- AGENTS.md, docs/review.md (also "Evidence"), spec/decisions/0009 (OSC 133/7, event loop), 0011
  (history, import), 0017 (budgets, `make bench`), 0028
- `crates/psh-editor/src/lib.rs` and `screen.rs` (`RESIZE_POLL`, the `SIGWINCH` flag),
  `crates/psh/src/history.rs` (or where the history file code is), `crates/psh/src/script.rs`
- `Makefile` (the `##@` groups and the `$(DEV)` pattern), `flake.nix` (dev shell packages)

## Plan

1. Red first: pty rows for the OSC 133 marks (A before the prompt, B after it, C before the command
   output, D with the status after it) and OSC 7 (`file://host/path`, percent-encoded) after a `cd`;
   a resize drawn at once (no 250 ms wait); a test per import format.
2. OSC 133 and OSC 7: written only when `TERM` is not `dumb`. OSC 7 at each prompt.
3. Event loop: `poll` on the terminal and a self-pipe that the `SIGWINCH` handler (and the other caught
   signals at the prompt) write one byte to. Remove `RESIZE_POLL` and the 250 ms wait (psh-xhl.8).
   The handler only writes the pipe; the pipe is non-blocking and close-on-exec.
4. `psh history import zsh|bash|fish [file]`: read `~/.zsh_history` (extended and plain), `~/.bash_history`
   (with `#<time>` lines), `~/.local/share/fish/fish_history`; append the entries in time order with
   `sid` `import`; skip lines that do not parse; print the count. Running it twice adds no duplicates.
5. `make bench` and `make bench-check` (the user approved both targets): `hyperfine` runs `psh -c true`
   next to dash, bash and zsh, the start to the first prompt (a pty), and a 10,000-line script; results to
   `target/bench`. The redraw time comes from the existing redraw tests in release. `bench-check`
   compares with `bench/baseline.json` and fails over 20% in a budget measure (0017). Add `hyperfine` (and
   the shells it compares, if missing) to the dev shell in `flake.nix`: that edit is allowed in this
   brief, and only that one.

## Constraints

- Not in this slice: transient prompt and async segments (M3), Lua, themes.
- No new crate dependency. If you need one, stop and ask.
- Budget: 450 net source lines (the Makefile and the bench script count apart; give them).
- Lean rules and 0028. Evidence: a recording (`docs/evidence/i6-terminal.tape`) of `psh history import
  bash` and the imported lines with Up; the OSC marks are not visible, so the PR shows the pty test output
  with the escape bytes. Give the `make bench` table in the report.
- Scratch folders: remove them by a literal path (`rm -rf /home/omega24/tmp/x`), never by a variable.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when:

- On branch `i6-terminal`, on dev-02, once: `make check MUTANTS_JOBS=8`, `nix build .#psh` and
  `nix build .#psh-static-x86_64` (the flake changed) pass; `make bench` and `make bench-check` run; the
  branch is pushed.
- `make posix PSH_POSIX_SUITES="yash smoosh own m2"`: no count goes down.
- docs/v1-checklist.md: the Proof cells of "OSC 133 and OSC 7" and "`psh history import`" name the tests.
- The report gives the red and green results, the net lines, the bench table, the evidence Markdown and
  the last transcript frame.
