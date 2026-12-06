# 0030: M2 exit: the last yash and smoosh cases

bd: psh-xhl.11

## Goal

`PSH_POSIX_SUITES="yash m2 smoosh own" make posix` gives yash-m2 7041/7041 and smoosh target-m2 5/5.
After PR #13, three cases fail:

| Case | Expected | psh | Where |
|---|---|---|---|
| smoosh `builtin.readonly.assign.interactive` | `psh -i script` reports the readonly error and goes on with the next command (XCU 2.8.1) | exits 2 at the first error | `script::run` gives the error of `run_loop` back, and the rest of the file is lost |
| yash `fg-p.tst:34` "resumed job is in foreground" | `fg` gives the job the terminal; `checkfg` prints `fg` | no output | `jobs::monitor` looks for a terminal only on fd 2 and fd 0; in the test both are files |
| yash `job-p.tst:8` "job result is not lost when reported automatically (+b)" | `wait $pid` gives 17 | sometimes 127 | `jobs::notify` before the prompt reports the job as done and removes it, so `wait $pid` does not know the pid. Flaky: it depends on when the job ends |

## Design

1. **Interactive script file.** `run_loop` gets one private `bool` parameter that is true only when
   it reads the shell's own input: from `run` (script file) and `run_stdin`. False from `run_text`
   (`eval`, traps, `fc`, command substitution) and `run_sourced` (`.`). When it is true and the shell
   is interactive, an error of a command (`Flow::Error` or `Flow::Fatal`) sets `$?` and the loop goes
   on with the next command at `next.end`. A syntax error still ends the file. `.` and `eval` keep
   their rule: the error ends them and goes up to the caller. Do not change the outer loop of
   `run_stdin` unless the new parameter makes a part of it dead.
2. **Terminal of a job-control shell.** Find the terminal as dash does (`setjobctl` in dash
   `jobs.c`): first `/dev/tty`, then fd 2. A fallback to `/dev/tty` made shells spin in
   `sys::take_terminal`. Find out why before you change code. The suspect: `take_terminal` sends
   SIGTTIN in a loop, and since PR #13 a `-m` shell can keep SIGTTIN ignored from its start, so the
   signal does not stop it. A shell that can not get the terminal must give up job control with one
   message (dash: "can't access tty; job control turned off"), never loop. Prove "no spin": run the
   fg-p and job-p files and check the load and the left-over processes after them.
3. **Status of a reported job.** After `notify` reports and removes a done job, `wait` with the pid
   of that job still gives its status (yash and dash keep it). Keep only what `wait` needs: the pid
   and the status. Look at how dash and yash keep it, and copy the smallest form. Prove it: run
   job-p.tst 200 times with zero failures (before the fix, count the failures on the same loop).

## Your role: one worker on dev-02

One worker, in the `tdm` space `m2-last` on dev-02, branch `m2-last`. Start no other agents. Commit and
push the branch at each green step; never push `main`. `bd sync` (under zsh) at start and end; append
notes to psh-xhl.11 with `--append-notes` (never `--notes`); never close a task. Write your report to
`~/reports/build-m2-last.md`, then stop. A question for the user goes in this terminal.

Processes that a test leaves behind are yours: after each suite run, kill the ones your run started,
by the pids of that run only (psh-xhl.7 tracks the harness leak).

## Files to read

- AGENTS.md, spec/decisions/0028
- `crates/psh/src/script.rs` (`run`, `run_stdin`, `run_loop`, `source`)
- `crates/psh/src/builtin/jobs.rs` (`monitor`, `notify`, `update`, `wait`), `crates/psh/src/sys.rs`
  (`take_terminal`, `job_signals`)
- yash `tests/fg-p.tst`, `tests/job-p.tst`, smoosh `shell/builtin.readonly.assign.interactive.test`
- XCU 2.8.1 (consequences of shell errors), 2.11 (job control), `wait`

## Plan

Red first for each case, in the order of the Design: run the case and see it fail. Then the fix, then
the case and the files near it (`PSH_POSIX_SUITES=own make posix`, the yash `fg-p`, `bg-p`, `job-p`,
`exec-p` files). Commit each case alone.

## Constraints

- Budget: 50 net source lines. No Rust test: the suite cases are the proof.
- No new module, trait or option. No `skip.txt` entry without the user's word.
- Scratch folders: remove them by a literal path (`rm -rf /home/omega24/tmp/x`), never by a variable.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `flake.nix`,
  `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when:

- On branch `m2-last`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed.
- `PSH_POSIX_SUITES="yash m2 smoosh own" make posix`: yash-m1 4009/4009, yash-m2 7041/7041, smoosh
  target 153/153 and target-m2 5/5, own 100%.
- job-p.tst 200 runs: zero failures; the report gives the count before the fix.
- After the suite run: no left-over psh processes of your run, and the load is back to its start.
- The report gives the red and green results, the cause of the spin, and the net source lines.
