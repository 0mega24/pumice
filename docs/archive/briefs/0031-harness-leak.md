# 0031: The POSIX harness leaves no processes

bd: psh-xhl.7

## Goal

After `PSH_POSIX_SUITES="yash m2 smoosh own" make posix`, no process of the run is left. Now a yash `-m`
case that reaches its time limit leaves its job, in its own process group, stopped. The kill of the
runner reaches only the runner's group. dev-02 had 1,390 such processes on 2026-11-22 and 93 on
2026-11-23. A case that ends with jobs that are still stopped leaves them too.

## Design

Each yash file runs in its own session: `ptwrap` makes one (it is the session leader of the pty).
After the file ends, or at its time limit, the runner kills every process of that session with
SIGKILL (`pkill -KILL -s <sid>`, or the pids from `ps -o pid= -s <sid>`). Find the session id
without a race: for example, let the runner start the file under `setsid` and use the pid that it
gets. Do the same for the smoosh cases (`tests/posix/limit.c`) and the own cases, where a case can
start jobs. One place for the rule: a shell function in `run.sh` or one helper next to `limit.c`,
used by all three suites.

## Your role: one worker on dev-02

One worker, in the `tdm` space `harness-leak` on dev-02, branch `harness-leak`. Start no other
agents. Commit and push the branch at each green step; never push `main`. `bd sync` (under zsh) at
start and end; append notes to psh-xhl.7 with `--append-notes` (never `--notes`); never close a task.
Write your report to `~/reports/build-harness-leak.md`, then stop. A question for the user goes in
this terminal. Two other workers run on dev-02 at the same time: count only the processes of your
own run (by session or by the work folder), and never kill a process that is not of your run.

## Files to read

- AGENTS.md, `tests/posix/run.sh`, `yash-one.sh`, `smoosh.sh`, `limit.c`
- yash `tests/ptwrap.c` (how it makes the session)

## Plan

1. Red: count the processes that one run of `PSH_POSIX_SUITES="yash m2" make posix` leaves (by the
   session of each file, or by the `psh-posix.*` work folder in their command line). Expected: more
   than zero. If it gives zero, make one case that leaves a stopped job (a `-m` case with
   `kill -s STOP` and no `fg`) to show it.
2. Green: the kill after each file. The same count gives zero.
3. The run time of `make posix` must not grow by more than 5%.

## Constraints

- Budget: 30 net lines in `tests/posix/`. No Rust change.
- Ask the user before you add a dependency (a new program in `flake.nix`).
- Scratch folders: remove them by a literal path (`rm -rf /home/omega24/tmp/x`), never by a variable.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `flake.nix`,
  `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when:

- `PSH_POSIX_SUITES="yash m2 smoosh own" make posix` on dev-02: the same counts as `main` (yash-m1
  4009/4009, yash-m2 7041/7041, smoosh target 153/153, target-m2 5/5, own 100%), and zero processes
  of the run left after it. The report gives the count before and after, and the run time before
  and after.
- `make quick` passes (this change has no Rust). The branch is pushed.
