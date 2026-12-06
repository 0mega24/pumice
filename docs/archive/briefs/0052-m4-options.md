# 0052: M4 Z2, `setopt`, zsh parameter flags, `print`, AUTO_CD

bd: psh-cz5.2.2

## Goal

zsh's parameter flags and options of 0008 L3. Proof: L3 cases in `tests/l3/param/`, `tests/l3/print/` and
`tests/l3/setopt/` recorded from zsh (`tests/posix/record.sh`); a pty row for AUTO_CD.

## Design

1. `setopt [name...]` and `unsetopt name...` on the one table `OPTS` in `shell.rs` (the table of `set -o`).
   A name is compared without case and `_`, and a `no` prefix inverts it. Rows: the options that psh has under their zsh
   names (`ERR_EXIT`, `NO_UNSET`, `XTRACE` and others: map to the same fields) and `AUTO_CD`. Z1 adds the glob options
   (`nullglob`, `dotglob`, `nocaseglob`, `globstar`) to `OPTS`; where a row exists after the merge, `NULL_GLOB`,
   `GLOB_DOTS` and `NO_CASE_GLOB` map to its field. Without a name, `setopt` lists the options that are on. An unknown
   name is an error with status 1.
2. Parameter flags: `${(flags)name}` in `psh-syntax` (`parse/param.rs`, a field on `Parameter`): `j:x:` (join),
   `s:x:` (split), `f` (split on newlines), `F` (join with newlines), `U` and `L` (case), `k` and `v` (keys, values of
   an associative array), `@` (in quotes: one field per element), `q` (quote for reuse as shell input), `Q` (remove
   one level of quotes). The delimiter can be any character, or `(x)`, `[x]`, `{x}`, `<x>`. With flags an array name means
   all its elements (without them `$a` stays element 0: 0008). Order of the flags as in zsh: split and join after the
   value is read, then case, then quotes. Write the order in the L3 cases and say it in the report.
3. `print`: `-r` (no escapes), `-n` (no newline), `-l` (one per line), `--`, `-P`. Without `-r` the escapes of zsh's
   `print` (as `echo` in zsh). `-P` expands the prompt escapes `%n %m %M %~ %/ %d %c %# %? %% %B %b %U %u %S %s %F{c} %f
   %K{c} %k` in one function of a new file. There is no such code in psh now: the prompt of psh is Lua
   (`prompt.rs`), so this does not change it. A command or a function that the user has called `print` keeps its place.
4. AUTO_CD (interactive only): a command line that is one word, names no command and is a folder runs `cd` to it. It comes
   before the `not_found` hook. It is off by default. `setopt` sits in `.pshrc`, so the option works when that file runs it.
   `psh -c 'setopt AUTO_CD'` is valid and does nothing.

Not in Z2: the dir stack options (Z3), `emulate`, `setopt local_options`, the other flags, `print -s`, `-z`, `-u`, `-C`.

## Files to read

- AGENTS.md; spec/decisions/0003, 0008, 0009, 0034; docs/roadmap.md "M4 slices"
- `crates/psh/src/shell.rs` (`Options`, `OPTS`), `param.rs`, `field.rs`, `exec.rs` (the lookup of a command and the
  `not_found` hook), `builtin.rs`, `builtin/vars.rs`, `builtin/cd.rs`; `crates/psh-syntax/src/tree.rs`, `parse/param.rs`
- `tests/l3/`, `tests/posix/record.sh`, `tests/posix/run.sh` (`run_l3`)

## Plan

Red first: commit the new rows and suite cases alone, run them, quote their failure in the report; then
the code. Each step green before the next. Behavior is suite data: the L2 or L3 cases of the slice, plus
own cases in `tests/posix/ext/` (expected output from bash or zsh, as in the B1 cases there) for what they
do not cover. Parser rows go in the `psh-syntax` table tests. After each step add the cases that pass now
to the must-pass list, and delete the skip lines of this slice (`PSH_POSIX_PASSLIST=file make l2`).
No percentage target: report the raw rate (with an empty skip list) before and after. Each case of the slice that still fails has a
line in `tests/l2/skip.txt` with its true reason; a bug is not a reason.

Budget: 440 net Rust source lines (psh and psh-syntax together); 100 lines of Rust test rows. Report
the count after each step. Over budget: stop and say why in this terminal before you go on.

## Your role: one worker on dev-02

One worker, in the `tdm` space `m4-options` on dev-02, branch `m4-options`. Start no other agents. Commit and
push the branch at each green step; never push `main`. Do not run `bd sync` or write bd: the orchestrator
writes bd. Write your report to `~/reports/build-m4-options.md`, then stop. A question for the user goes in
this terminal. Three other M4 workers run now (`m4-tests` B2, `m4-expand` B3, `m4-globs` Z1, `m4-options`
Z2): they also edit `tree.rs`, `parse/param.rs`, `shell.rs` (`OPTS`), `skip.txt`, `must-pass.txt` and the
checklist. Before you report, `git merge origin/main` if `main` moved, and resolve conflicts by keeping both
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
  `flake.nix`, `.config/` or `.github/`. No `make bench`: four workers load the VM; the orchestrator
  measures after the merges.
- A check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `m4-options`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed.
- The raw rate before and after, `make l2`, `make l3` and `make posix` results are in the report.
- The checklist line (docs/v1-checklist.md) names the proof of this slice.
- The report gives the red and green result per step, differences from the reference shell, and the net
  source and test lines.
