# 0064: small bash gaps

bd: psh-r3j, psh-m3k, psh-daq, psh-36y, psh-20v, psh-cvj, psh-i8g

## Goal

Close seven small differences from bash 5.3 that were found in PRs 53, 57 and 58. Each one has a reproduction in its bd task
(`bd --readonly show <id>`). psh-z06 (`unset 'FUNCNAME[0]'`) is not in scope: the user deferred it.

## Items

1. psh-r3j: `EUID` and `UID` are set at startup outside posix mode, as `PPID` is (`Shell` startup in shell.rs, `sys::user`). They are
   read-only, as in bash. Then bash-completion `_comp_as_root` is false for a normal user: `chown roo<Tab>` offers nothing.
2. psh-m3k: `type -P name` gives the remembered (hashed) path first, as bash 5.3 does; `hash -p /bin/sh tool` then `type -P tool` gives
   `/bin/sh`. `builtin/search.rs` `type_`: today `force` searches `PATH` again. Use the hash table that `hash` and command search use.
3. psh-daq: `x=g; f() { x=t local x=in; echo $x; }; f; echo $x` gives `in g` (bash), not `g t`. The assignment before `local` makes a
   temporary frame (exec.rs, `Frame { temporary: true }`, decision 0038); `local` must make the variable in the function's frame, and
   the restore of the temporary frame must not write over it. Fix it in the place that 0038 names; update 0038 if its text changes.
4. psh-36y: first prove what bash-completion calls with `help` for `kill -S<Tab>` (`_comp_compgen_help`, `bash_completion` 2.16) and
   whether the missing `help` is the cause of status 1. If it is: the smallest `help` that gives bash-completion what it parses, for the
   builtins it asks about, at most 40 source lines. If it is not, or it needs more: stop this item, write the cause in the report.
5. psh-20v: `mapfile` (builtin/read.rs) reads with `sys::read_once` and runs `trap::run_pending` when a signal stops the read, as `read`
   does since PR 57: `trap 'exit 9' USR1; { sleep 0.2; kill -s USR1 $$; sleep 2; } | mapfile x` ends after about 0.2 s with status 9.
   Copy the loop of `read`; if the same loop is now in two builtins, use one function for both (no third copy).
6. psh-cvj: `trap exit USR1` sets the action `exit` for USR1 (bash). Today `exit` matches the condition `EXIT` without case, so psh resets
   the traps. XCU 2.14 `trap`: the first operand is a condition only when it is an unsigned decimal integer (or `-`), else it is the
   action when more operands follow. Compare with dash (the own suite records from dash) and bash: keep POSIX behavior; a case where
   dash and bash differ goes in the report.
7. psh-i8g: `printf '%d\n' 99999999999999999999` prints the i64 limit, `printf: 99999999999999999999: Numerical result out of range` on
   stderr after the output, and status 1, as bash. The same for the other integer conversions and a negative overflow. `number` in
   builtin/printf.rs; copy how the float range error of PR 58 gives its note.

## Red first

One commit with rows only, each failure quoted in the report. Suite cases in `tests/posix/ext/` recorded with bash 5.3
(`/run/current-system/sw/bin/bash` on dev-02) for items 1, 2, 3, 5, 6, 7; item 6 also in the own POSIX cases if dash agrees. A compat row
in `tests/compat/bash-completion/` for item 1 (and item 4 if it is done). Then one `feat` or `fix` commit for each item, so one revert
removes one item.

Not in scope: psh-z06, other `help` texts, other special variables of bash, the flaky `plugin_git_rows` (psh-9tm).

Budget: 150 source lines net, 40 Rust test lines net (suite cases do not count). Over it: stop and ask with the numbers from
`git diff --numstat origin/main -- crates`.

## Files to read

- AGENTS.md; docs/review.md; spec/decisions/0006, 0028, 0037, 0038
- `crates/psh/src/shell.rs` (startup variables, `Frame`, `set_var`), `exec.rs` (`assign_temporary`, the temporary frame),
  `builtin/search.rs` (`type_`, `hash`), `builtin/read.rs` (`read`, `mapfile`), `builtin/trap.rs`, `builtin/printf.rs` (`number`, `float`),
  `sys.rs` (`signal_number`, `read_once`), `tests/compat/bash-completion/`

## Your role: one worker on dev-02

One worker, in the `tdm` space `bash-gaps` on dev-02, branch `bash-gaps`. Start no other agents. Commit and push the branch at each green
step; never push `main`. Do not run `bd sync` or write bd. Write your report to `~/reports/build-bash-gaps.md`, then stop. A question
for the user goes in this terminal. No other worker runs. Do not merge `main` unless the orchestrator asks.

## Constraints

- Copy the repo patterns and search (`rg`) before you add a helper. No helper for one caller. Keep the code small.
- No new crate, no flake input, no lock change. No `pub` beyond `pub(crate)`. `#[expect]` with a reason, never `#[allow]`.
- Valid POSIX scripts must not change: `make posix` stays yash-m1 4009/4009, smoosh target 153/153 and 5/5, own all. L2, L3, compat do
  not go down.
- Zero missed mutants in the critical modules (0028).
- Never print the environment or a secret. Comparison scripts run with `env -i PATH="$PATH" HOME=/nonexistent`. Never use `pkill -f`.
- Scratch folders through `mktemp -d` only, removed with `rm -rf "${d:?}"`.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `bash-gaps`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; the branch is pushed.
- `make posix`, `make l2`, `make l3`, `make compat` once at the end, counts before and after in the report.
- No recording: these are small fixes with suite cases as proof. The report gives red and green per item, differences from bash, net
  source and test lines.
