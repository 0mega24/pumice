# 0054: posix mode `((` parsed as a subshell; `unset` does not run data

bd: psh-b89, psh-m7l

## Goal

1. In posix mode `((` is a nested subshell (0034, dash). B2 parses `((` as arithmetic and the executor runs its text again as
   a script. That breaks a here-document whose body follows the `))` line (the body lines run as commands), has no depth
   limit, and costs the square of the depth. The parser gets the mode instead.
2. `ref='a[$(cmd)]'; unset "$ref"` runs `cmd` (data as code, B1). It must be refused as `$((ref))` and `printf -v` are.

## Design

1. `parse_next` and `Parser` get a `posix` flag. With it `at_arithmetic(2)` is false in `compound_command`, so `((` is two
   subshells, `for ((` stays an error and `enter()` limits the depth as for `( (`. `$((` does not change. The inner parsers
   (backquotes, here-document bodies, the `Parser::new` in `subst.rs`) inherit the flag. The highlighter and completion
   keep the default mode. Callers pass `sh.options.posix`: text is read command by command, so `set -o posix` takes effect at
   the next command, as now. Find every caller with `rg`.
2. Delete the `run_text` part of the `CompoundKind::Arithmetic` arm in `exec.rs` and what it makes dead. The net source lines
   of this slice are at most 20.
3. `unset`: use `array::data_subscript` (B3 made it read the parsed word), as `data_key` in `array.rs` does.
   `unset 'a[$i]'` with a plain `$i` and an assoc key must keep working as in bash.

Red first, as suite data (tests/posix/ext, dash or bash as reference): `((cat <<E))` with the body after it and with the
body inside, a nesting of 400 (clean "nesting too deep"), `((` in `$(..)`, a backquote, a function body and `eval` in posix
mode; `unset "$ref"` with `$(..)`, a backquote, `$((..))`, `${x:=$(..)}`, a quoted one, and a line continuation inside `$(`:
no command runs. All cases of `ext/paren-posix` stay as they are.

## Files to read

- AGENTS.md; docs/review.md; spec/decisions/0034; docs/briefs/0049-m4-tests-arith.md
- `crates/psh-syntax/src/lib.rs`, `parse/{lexer,compound,subst,heredoc}.rs`; `crates/psh/src/exec.rs`, `array.rs`, `script.rs`,
  `builtin/vars.rs`


## Plan

Red first: commit the new rows and suite cases alone, run them, quote their failure in the report; then
the code. Each step green before the next. Behavior is suite data: the L2 or L3 cases of the slice, plus
own cases in `tests/posix/ext/` (expected output from bash or zsh, as in the B1 cases there) for what they
do not cover. Parser rows go in the `psh-syntax` table tests. Add the new cases to `tests/posix/must-pass.txt`.

Budget: 20 net Rust source lines (psh and psh-syntax together); 30 lines of Rust test rows. Report
the count after each step. Over budget: stop and say why in this terminal before you go on.

## Your role: one worker on dev-02

One worker, in the `tdm` space `posix-paren` on dev-02, branch `posix-paren`. Start no other agents. Commit and
push the branch at each green step; never push `main`. Do not run `bd sync` or write bd: the orchestrator
writes bd. Write your report to `~/reports/build-posix-paren.md`, then stop. A question for the user goes in
this terminal. No other worker runs. Before you report, `git merge origin/main` if `main` moved, and resolve conflicts by keeping both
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
  `flake.nix`, `.config/` or `.github/`. No `make bench`: the orchestrator measures.
- A check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `posix-paren`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; the branch is pushed. Wait for the lock only; no load gate, never plain `flock`. A mutant is caught only by a
  test that is not a known flake (psh-cmt, psh-nwl): if a log names only such a test, say so.
- A short recording (docs/review.md): `docs/evidence/posix-paren.tape` with the settings of `m4-options.tape`, then
  `docs/evidence/record.sh posix-paren`: `psh --posix` with the here-document case, deep nesting, and `unset "$ref"`
  refused in the default mode. Look at the frames.
- `make l2`, `make l3` and `make posix` results are in the report.
- The report gives the red and green result per step, differences from the reference shell, and the net
  source and test lines.
