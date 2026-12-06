# 0023: I2 Job control

bd: psh-xhl.1 (epic psh-xhl, M2). Roadmap: M2 slice I2.

## Goal

With `-m` (on by default in an interactive shell), each pipeline is a job in its own process group. The
foreground job owns the terminal. Ctrl-Z stops it; `jobs`, `fg`, `bg`, `wait` and `kill` work with job
IDs (`%1`, `%%`, `%+`, `%-`, `%name`, `%?text`). The shell reports a job that stops or ends.

## Your role: lead on dev-02

One lead worker, in the `tdm` space `i2-jobs` on dev-02, branch `i2-jobs`. Start no other agents.
Commit and push the branch at each green step; never push `main`. `bd sync` (under zsh) at start and
end; append notes to psh-xhl.1; never close a task. When you are done, the orchestrator opens the PR and
a separate reviewer reads it (docs/review.md). Write your report to `~/reports/build-i2-jobs.md`, then
stop. A question for the user goes in this terminal.

## Files to read

- AGENTS.md, docs/review.md, spec/decisions/0006, 0009, 0020, 0028
- `crates/psh/src/sys.rs` (`spawn`, signals), `crates/psh/src/exec.rs` (pipelines, `&`),
  `crates/psh/src/builtin/jobs.rs` (`wait`, `kill`), `crates/psh/src/script.rs` (the interactive loop),
  `crates/psh-editor/src/lib.rs` (raw mode)
- The `shortcut:` comments that name I2 (`rg 'shortcut:.*I2'`): remove each one.
- `crates/psh/tests/interactive.rs` and its pty helper
- XCU 2.11 (signals and job control), `jobs`, `fg`, `bg`, `wait`, `kill`, `sh` (`-m`), the job ID
  definition (XBD 3.204)

## Plan

1. Red: rows in `interactive.rs` (Ctrl-Z stops a job, `jobs` lists it, `fg` and `bg` resume it, the
   status message) that fail now.
2. Job table in the shell state: one entry per job (process group ID, its processes, state, the
   command text). Children get their process group in the child and in the parent (`setpgid` both
   sides, so there is no race). The foreground job gets the terminal (`tcsetpgrp`); the shell takes
   it back after the job stops or ends. The shell ignores SIGTSTP, SIGTTIN and SIGTTOU while `-m` is on;
   a child puts them back to the default.
3. `waitpid` with `WUNTRACED` for a foreground job; stopped jobs stay in the table. Report changes
   before the next prompt (and at once with `set -b`).
4. Builtins `jobs` (`-l`, `-p`), `fg`, `bg`; job IDs in `wait` and `kill`. On exit with stopped jobs,
   warn once (as dash does).
5. psh-editor: the terminal goes back to its old mode on suspend (the checklist line "restored on
   suspend"), and raw mode comes back when the shell gets the terminal again.

## Constraints

- Data structures: the job table is a `Vec` of jobs in creation order; the job numbers are the lowest
  free numbers, as in dash. Current and previous job are two indexes.
- The child of a `fork` keeps to what it does now (single thread, see `sys::spawn`).
- Not in this slice: history, the editor keymaps, `disown`, `suspend`, job control in a non-interactive
  shell beyond what `-m` asks in XCU.
- No new crate dependency. If you need one, stop and ask.
- Script mode without `-m` behaves as before: `make posix` counts for yash-m1, the smoosh target and own
  do not go down.
- Budget: 500 net source lines. Over it, stop and say why.
- Lean rules and 0028: script behavior is a suite case; interactive behavior is a row in
  `interactive.rs`. `sys.rs` and `redir.rs` keep zero missed mutants.
- Scratch folders: remove them by a literal path (`rm -rf /home/omega24/tmp/x`), never by a variable.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `flake.nix`,
  `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when:

- On branch `i2-jobs`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed.
- `make posix PSH_POSIX_SUITES="yash smoosh own m2"`: yash-m1, the smoosh target and own stay at 100%;
  the report gives yash-m2 and smoosh target-m2 before and after, and how many of the `-m` cases pass.
- docs/v1-checklist.md: the Proof cells of the job control line and of "restored on exit, on suspend
  and before each command" name the tests.
- The report gives the red and green results, the net source and test lines, and the job table design
  in a few lines.
