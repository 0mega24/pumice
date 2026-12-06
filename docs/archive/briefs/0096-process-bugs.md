# 0096: process bugs (Q4)

bd: psh-o14, psh-5f4, psh-w0p, psh-2h0.13, psh-51p, psh-a2b

## Goal

Zero open beads before the daily-drive trial (the user's goal). Q4 closes the beads about processes, jobs and the executor.

## Beads

- **psh-o14** (P2): pipefail in a command substitution: `set -o pipefail; x=$(false | env printf 1); echo $?` gives 0,
  bash gives 1. Find where the status of `$(...)` comes from and use the pipeline status with pipefail.
- **psh-5f4** (P3): process substitution: `$!` and `wait` do not see it, and it stays a zombie until the next command. bash:
  `: <(sleep 0.1; exit 7); wait $!` gives 7. psh: `Illegal number`. Set `$!` to the process of the last `<( )` or `>( )`,
  let `wait` find it, and reap it with the other child events.
- **psh-w0p** (P3): `psh.spawn`: a helper that ends while its handle is kept (no call, no close) is not reaped until close
  or GC. Reap it in the path where the shell reaps children. Keep its status for the handle.
- **psh-2h0.13** (P2): no allocation after fork. S2 moved path, argv and envp before fork (`exec.rs` `Program`). Still in
  the child: redirection expansion and apply, and error messages. psh has no second thread (the IPC socket is a source of
  the prompt wait, 0044), so allocation after fork is safe today. First find what moving the redirection expansion
  before fork costs. If it is about 80 source lines or less, do it. If it is more, write the single-thread precondition
  where it is true (a comment at the fork, and a debug assertion that the process has one thread, if that is cheap), and
  ask the user before you go on.
- **psh-51p** (P3): `printf '%3000000000d'` (a huge fixed width) aborts psh when memory is short (the allocation fails).
  Compare with bash. Give an error with status 1 and do not abort (for example `try_reserve`, or a limit with a clear
  error). Row: a width that can not be allocated.
- **psh-a2b** (P3): agent mode: when the drain passes the run deadline, the waiting process sleeps 50 ms so that the
  supervisor in `main.rs` sees its deadline before the script ends. On a loaded host the script can end first: status
  124, but no timeout line. Fix it without the sleep (the bead suggests: the supervisor treats an end at or after its
  deadline with status 124 from a capped drain as a timeout, or a pipe or a flag from the child). The `--agent` JSON
  schema must not change (0012).

## Budget

About 250 source lines and 180 test lines, net.

## Files to read

AGENTS.md, docs/review.md, spec/decisions/0006, 0007, 0012, 0015, 0044; `crates/psh/src/exec.rs`, `subst.rs`, `sys.rs`,
`builtin/jobs.rs`, `builtin/printf.rs`, `helper.rs`, `main.rs`; `tests/posix/`.

## Your role: one worker on dev-02

One worker, in the `tdm` space `q4-proc` on dev-02, branch `q4-proc`. Start no other agents. Commit and push the branch at each
green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-q4-proc.md`, then stop. Ask questions for the user in this terminal, one at a time. Other workers run at the
same time on other branches (the gate lock makes the gates take turns).

## Method

For each bead, in this order: reproduce it, write one red row (a suite case in `tests/posix/` or `tests/posix/ext/` for script
behavior, or a row in the Rust table of the area), see it fail for the expected reason, write the least code that makes
it pass, then run the tests of the area. One commit per bead (`fix(<area>): ...`, with the bead id in the body). Compare
with bash 5.3 (and zsh for zsh features) in the dev shell before you decide what is right. If a bead is already fixed on
main, or the bead is wrong, prove it with a row and say so in the report: do not change code for it.

## Constraints

- Change POSIX behavior on purpose only with a decision record (AGENTS.md). If a fix needs one, or bash and POSIX
  disagree, stop and ask the user.
- No new crate, no flake input, no new feature flag. No `pub` beyond `pub(crate)`. Use `#[expect]` with a reason, never
  `#[allow]`. Search for an existing function before you write one (`rg`).
- Other workers run on other branches at the same time. Touch only the files that your beads need. Do not reformat or
  rename code outside them.
- Mutants: zero missed in the critical modules that the diff touches (`.cargo/mutants.toml`).
- Never print the environment or a secret. Never use `sudo`. Never use `pkill -f`. Put scratch folders in `mktemp -d` only.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- If you go over the budget, stop and ask the user with the numbers. The user accepts up to +20% for fixes that a review
  finds. If a check fails twice, stop and ask the user in this terminal.

## Done when

- Each bead has a red and a green row, or a proof that it needs no change.
- On the branch, once: `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"`
  and `nix build .#psh` pass, and the branch is pushed.
- `make posix`, `make l2`, `make l3` and `make compat` run once at the end. Counts are the same as base or higher, and
  the report gives both.
- The report gives, per bead: the cause, the red and green rows, and the commit. It also gives the net source and test
  lines.
