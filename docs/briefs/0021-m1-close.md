# 0021: Close M1: no nested trap actions

bd: psh-zxr

## Goal

psh does not crash when a signal arrives again and again while its trap action runs. Now the test
`wait/trapped-signal` crashed once with SIGSEGV in `make check` (dev-02).

## Cause to verify first

`trap::run_pending` runs an action with `script::run_text`. That checks for pending signals between
commands, so a signal that arrives during the action runs its action inside the first one. A signal
storm then nests actions with no limit, until the stack overflows. `sys::init` sets SIGSEGV to the
default action, so a stack overflow shows as SIGSEGV with no message.

A test that shows it with no timing: the action sends its own signal again.

```sh
n=0
trap 'n=$((n + 1)); [ "$n" -lt 100000 ] && kill -s USR1 $$' USR1
kill -s USR1 $$
echo "$n"
```

dash prints 100000 (it runs the next action after the current one ends). If psh crashes, the cause is
confirmed. If not, find the real cause before you change code (`coredumpctl` on dev-02 has the crashes,
a debug build under `gdb` or `rr` gives the stack), and tell the user in this terminal.

## Your role: one worker on dev-02

One worker, in the `tdm` space `m1-close` on dev-02, branch `m1-close`. Start no other agents. Commit
and push the branch at each green step; never push `main`. `bd sync` (under zsh) at start and end;
append notes to psh-zxr; never close a task. Write your report to `~/reports/build-m1-close.md`, then
stop. A question for the user goes in this terminal.

## Files to read

- AGENTS.md, spec/decisions/0028
- `crates/psh/src/builtin/trap.rs` (`run_pending`, `run_action`), `crates/psh/src/sys.rs` (signals)
- XCU 2.12 and the `trap` page: when a trap action runs

## Plan

1. Red: an own suite case `trap/action-resends-signal` with the script above, recorded from dash. See it
   fail.
2. Green: while an action runs, the shell does not start another action. A signal that arrives stays
   pending and its action runs after the current one ends, in the loop of `run_pending`. Use the shell
   state that exists (`trap_status` tells that an action runs, or one flag next to it); no new module.
3. Run `wait/trapped-signal` 200 times under load (for example while `make mutants-all` runs) to
   check that it does not crash.

## Constraints

- Budget: 15 net source lines. One suite case; no Rust test.
- Scratch folders: remove them by a literal path (`rm -rf /home/omega24/tmp/x`), never by a variable.
- Record on dev-02 only. Never write an expected file by hand.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `flake.nix`,
  `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when:

- On branch `m1-close`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed.
- `make posix`: yash-m1, the smoosh target and own at 100%.
- The report gives the red and green results, the stress run result, and the net source lines.
