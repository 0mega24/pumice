# 0053: M4 Z3, the directory stack and named directories

bd: psh-cz5.2.3

## Goal

The dir stack of 0008 L3: `pushd`, `popd`, `dirs`, `cd -N` and `cd +N`, the PUSHD options, and `hash -d`. Proof: L3
cases in `tests/l3/dirs/` recorded from zsh (`tests/posix/record.sh`), and the L2 file `builtin-dirs`.

## Design

1. The stack is one `Vec<Vec<u8>>` of `Shell`, without the current folder (entry 0 is always `PWD`). Push and
   pop are O(1) at one end; the list is short, so a linear scan for PUSHD_IGNORE_DUPS is correct. Every change of the
   folder goes through `cd` (`builtin/cd.rs`): split its core into a function that `pushd`, `popd` and `cd` call, so that
   `PWD`, `OLDPWD`, the `cd` hook and the errors have one source. A failed change leaves the stack as it was.
2. `pushd [dir|+N|-N]` (no operand: exchange the two top entries, or `HOME` with PUSHD_TO_HOME),
   `popd [+N|-N]`, `dirs [-clpv]`. bash is the reference for output and status, because the L2 file
   tests it: `pushd` and `popd` write the stack (not with PUSHD_SILENT), `dirs -v` writes ` N  path`, a wrong
   operand has status 2, an empty stack status 1. A path under `HOME` is written with `~` (not with `-l`); share the
   code of `%~` in `promptfmt.rs`.
3. `cd -N` and `cd +N` (digits only) go to a stack entry: it leaves the stack and the old folder enters it, as in zsh. PUSHD_MINUS
   exchanges the two signs. A folder called `+1` wins over the entry, because `cd +1` is a valid POSIX
   command. `cd -N` is an invalid option in POSIX, so it is free. Both are off in posix mode.
4. `~N` is a tilde-prefix for a stack entry (`home` in `expand.rs`); one that is out of range stays as
   typed. zsh also expands `~$n`. Do not change the order of expansion: POSIX scripts would change. Only `cd`
   and `pushd` take an operand that is exactly `~` and digits (the result of `cd ~$n`) as a stack entry,
   when no folder has that name.
5. AUTO_PUSHD: each `cd` to another folder pushes the old one, also through AUTO_CD and a function or plugin that
   calls `cd`. PUSHD_IGNORE_DUPS, PUSHD_SILENT, PUSHD_MINUS and PUSHD_TO_HOME are rows of `OPTS` and `ZSH`, not
   listed by `set -o`, as `autocd` is. A subshell has a copy of the stack; a script starts with an empty one.
6. `hash -d name=dir` defines `~name` (the value of `dir` after expansion); `hash -d` lists them sorted, as `name=dir`. A named
   dir comes before a user of the same name, as in zsh. `hash -d name` without `=` keeps the meaning of bash: it forgets
   the path of the command. The other forms of `hash` stay as they are.
7. In posix mode `pushd`, `popd`, `dirs`, the PUSHD options and `hash -d` are off, the same way that `setopt` and
   `print` are.

Not in Z3: `DIRSTACK` and `dirstack`, `cd -s`, `cd old new`, `unhash`, `~+`, `~-`, `~+N`, `~-N`, `pushd -n`, `pushd -q`, CHASE_LINKS,
DIRSTACKSIZE, named dirs in `%~` and `dirs`.

## Files to read

- AGENTS.md; docs/review.md; spec/decisions/0008, 0034; docs/roadmap.md "M4 slices"
- `crates/psh/src/builtin/cd.rs`, `builtin/zsh.rs`, `builtin/search.rs` (`hash`), `builtin.rs`, `promptfmt.rs`,
  `expand.rs` (`expand_tilde`, `home`), `exec.rs` (`auto_cd`), `shell.rs` (`Options`, `OPTS`)
- `tests/l2/targets.txt`, `tests/l3/`, `tests/posix/record.sh`, `docs/evidence/m4-options.tape`


## Plan

Red first: commit the new rows and suite cases alone, run them, quote their failure in the report; then
the code. Each step green before the next. Behavior is suite data: the L2 or L3 cases of the slice, plus
own cases in `tests/posix/ext/` (expected output from bash or zsh, as in the B1 cases there) for what they
do not cover. Parser rows go in the `psh-syntax` table tests. After each step add the cases that pass now
to the must-pass list, and delete the skip lines of this slice (`PSH_POSIX_PASSLIST=file make l2`).
No percentage target: report the raw rate (with an empty skip list) before and after. Each case of the slice that still fails has a
line in `tests/l2/skip.txt` with its true reason; a bug is not a reason.

Budget: 240 net Rust source lines (psh and psh-syntax together); 50 lines of Rust test rows. Report
the count after each step. Over budget: stop and say why in this terminal before you go on.

## Your role: one worker on dev-02

One worker, in the `tdm` space `m4-dirstack` on dev-02, branch `m4-dirstack`. Start no other agents. Commit and
push the branch at each green step; never push `main`. Do not run `bd sync` or write bd: the orchestrator
writes bd. Write your report to `~/reports/build-m4-dirstack.md`, then stop. A question for the user goes in
this terminal. Other M4 workers may run
(`m4-tests` B2, `m4-expand` B3, K1): they edit `skip.txt`, `must-pass.txt` and the checklist too.
Before you report, `git merge origin/main` if `main` moved, and resolve conflicts by keeping both
sides; run the affected tests again after it. If `git commit` or `git push` is denied, say so in the report
and leave the work staged.

## Constraints

- Copy the repo patterns and search (`rg`) before you add a helper. B1 (`crates/psh/src/array.rs`,
  `Subscript` in `tree.rs`, `Shell::set_element`) shows the L2 style: every variable write goes through
  `set_element`.
- No new crate. No `pub` beyond `pub(crate)`, except tree types of `psh-syntax` that `psh` needs. `#[expect]`
  with a reason, never `#[allow]`. `unsafe` and `nix` only in `sys.rs` (0006).
- Valid POSIX scripts must not change (0008, 0034): `make posix` stays yash-m1 4009/4009, smoosh target
  153/153 and 5/5, own all. In posix mode each new feature is off: an error at run time (as B1 does for
  arrays) or the POSIX meaning, with one own suite case for the off state.
- `psh-syntax` stays lossless and accepts incomplete input (0009).
- Zero missed mutants in the critical modules (`make mutants`; list in `.cargo/mutants.toml`).
- Never print the environment or a secret to this terminal: no `env`, `printenv`, `export -p`,
  `declare -x` or `set` without a filter. Comparison scripts run with `env -i PATH="$PATH" HOME=/nonexistent`.
- Scratch folders: remove them by a literal path (`rm -rf /home/omega24/tmp/x`), never by a variable.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile,
  `flake.nix`, `.config/` or `.github/`. No `make bench`: the orchestrator measures after the merges.
- A check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `m4-dirstack`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8"` and
  `nix build .#psh` pass; the branch is pushed. Wait for the lock only; no load gate. Never plain `flock`:
  a leaked child keeps the lock.
- A recording (docs/review.md "A change that a person sees"): `docs/evidence/m4-dirstack.tape` with the
  settings of `m4-options.tape`, then `docs/evidence/record.sh m4-dirstack`. It shows AUTO_PUSHD with three
  `cd`, `dirs -v`, `cd -2`, `cd ~1`, `pushd`, `popd`, `hash -d` with `cd ~name`, and one error. Look at the
  frames yourself before you report.
- The raw rate before and after, `make l2`, `make l3` and `make posix` results are in the report.
- The checklist line (docs/v1-checklist.md) names the proof of this slice.
- The report gives the red and green result per step, differences from the reference shell, and the net
  source and test lines.
