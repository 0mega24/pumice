# 0022: I1 Prompt: interactive mode and `psh-editor`

bd: psh-xhl.5 (epic psh-xhl, M2). Roadmap: M2 slice I1.

## Goal

`psh` with a terminal on stdin (or `-i`) gives a prompt, reads a command line with a small line editor,
runs it, and gives the next prompt. A command that is not complete continues on the next line with
`PS2`. Errors do not end the shell. This is the first part of U2.

## Your role: lead on dev-02

One lead worker, in the `tdm` space `i1-prompt` on dev-02, branch `i1-prompt`. Start no other agents.
Commit and push the branch at each green step; never push `main`. `bd sync` (under zsh) at start and
end; append notes to psh-xhl.5; never close a task. When you are done, the orchestrator opens the PR and
a separate reviewer reads it (docs/review.md). Write your report to `~/reports/build-i1-prompt.md`, then
stop. A question for the user goes in this terminal.

## Files to read

- AGENTS.md, docs/review.md, spec/decisions/0006, 0009 (line editor), 0020, 0024, 0028
- `crates/psh/src/main.rs` (`start`: the "interactive mode is not available yet" error),
  `crates/psh/src/script.rs` (`run_loop`, `read_line`), `crates/psh/src/sys.rs` (signals)
- `crates/psh/tests/common/mod.rs`, the yash harness in `tests/posix/run.sh` (the `-i` cases are M2)
- XCU 2.5.3 (`PS1`, `PS2`, `ENV`), 2.8.1 (errors in an interactive shell), 2.11 (signals), `sh`
  (interactive mode)

## Plan

1. Pty test helper, first. In `crates/psh/tests/common/`: start `psh -i` on the slave side of a
   pseudo-terminal (`nix::pty`), write keys, read the output until a given text or a time limit. One
   table test file `crates/psh/tests/interactive.rs`, one row per case (keys in, text expected). The
   first row fails now (interactive mode gives an error).
2. Interactive mode in `psh`: a terminal on stdin with no operands, or `-i`. `$-` has `i`. Source the
   file that `$ENV` names (after parameter expansion) before the first prompt. Ignore SIGTERM and
   SIGQUIT; SIGINT discards the line being edited and gives a new prompt. The errors of XCU 2.8.1 that
   end a script do not end an interactive shell. EOF (Ctrl-D on an empty line) ends it with the last
   status.
3. Reuse `run_loop`: its line source becomes the editor in interactive mode and `read_line` otherwise
   (two callers, so a parameter is right; no trait for it). `PS1` before the first line of a command,
   `PS2` before each next line. `PS1` gets parameter expansion; default `$ ` (`# ` for uid 0), `PS2`
   default `> `.
4. Crate `crates/psh-editor` (0006 and 0009 name it). It exports only what `psh` uses: a type that reads
   one line with a prompt and gives the line, Ctrl-C, or EOF. Raw mode with `nix` termios; the terminal
   goes back to its old mode before the line is given back (so before each command), on exit and on a
   panic. Keys: printable characters (UTF-8), Backspace, Delete, Left, Right, Home, End, Ctrl-A, Ctrl-E,
   Enter, Ctrl-C, Ctrl-D. Rendering: redraw the prompt and the line on each key.

## Constraints

- Data structures: the line is a `String` and a cursor byte index on a char boundary. One redraw is
  O(line length).
- Not in this slice: history, job control, `-m`, keymaps beyond the keys above, multi-line editing of one
  buffer, wide characters, resize, kitty protocol, highlighting, `.pshrc`, Lua. A known limit gets a
  `shortcut:` comment that names the slice that removes it.
- No new crate dependency. If you need one, stop and ask (a decision record is necessary).
- Script mode and `-c` behave as before: `make posix` counts do not change, except more yash `-i`
  cases pass.
- Budget: 600 net source lines. Over it, stop and say why.
- Lean rules and 0028: script behavior is a suite case; interactive behavior is a row in
  `interactive.rs`. Critical modules: `sys.rs` changes keep zero missed mutants.
- Scratch folders: remove them by a literal path (`rm -rf /home/omega24/tmp/x`), never by a variable.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `flake.nix`,
  `.config/` or `.github/`. If the new crate needs a `flake.nix` change, stop and ask.
- A check that fails twice: stop and ask the user in this terminal.

## Done when:

- On branch `i1-prompt`, on dev-02, once: `make check MUTANTS_JOBS=8`, `nix build .#psh` and
  `nix build .#psh-static-x86_64` pass; the branch is pushed.
- `make posix PSH_POSIX_SUITES="yash smoosh own m2"`: yash-m1, the smoosh target and own stay at 100%;
  the report gives yash-m2 before and after, and how many of the `-i` cases pass.
- docs/v1-checklist.md: the Proof cell of "Raw mode is restored on exit, on suspend and before each
  command" names the test (suspend comes in I2; say so in the cell).
- The report gives the red and green results, the net source and test lines, and the design of the
  `psh-editor` interface in a few lines (I2 to I6 build on it).
