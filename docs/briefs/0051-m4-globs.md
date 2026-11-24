# 0051: M4 Z1, recursive globs, glob qualifiers, `shopt`

bd: psh-cz5.2.1

## Goal

zsh's globs of 0008 L3, and bash's `shopt` glob options (moved here from B3, which has no other use for them).
Proof: L3 cases in `tests/l3/glob/` recorded from zsh (`tests/posix/record.sh`), and the L2 files `glob-bash` and
`globstar`.

## Design

1. `**/` (`glob.rs`): a component `**` before `/` matches zero or more folders. It does not follow symbolic links and
   does not enter folders whose name starts with `.`; `dotglob` also enters those. A last `**` is `*` unless
   `globstar` is on, then it also matches all files and folders below. Iterate with an explicit stack, no recursion
   that can overflow on a deep tree. Off in posix mode, where `**` is `*` (0034): own suite case.
2. Qualifiers: `PATTERN(quals)` at the end of a word, unquoted, when the part before it has an unquoted
   pattern character. psh-syntax reads it as part of the word (in POSIX it is a syntax error, so no valid
   script changes; a function definition `name()` and a `case` pattern must stay as they are: add parser rows).
   Types `.` (file), `/` (folder), `@` (link), `*` (executable file); `^` or `-` in front of a type is
   not supported: report an error. `N` makes a pattern without a match expand to nothing; sort `on` `om` `oL`
   `On` `Om` `OL` (`o` ascending, `O` descending; `om` newest first, `oL` smallest first, as zsh); range `[n]` and
   `[n,m]` counted from 1, negative from the end (zsh). Several can stand together: `*(.om[1,3])`. An unknown
   qualifier is an error with status 1.
3. `shopt [-s|-u|-q|-p] [name...]` over `nullglob`, `dotglob`, `nocaseglob` and `globstar`: fields of
   `Options` and rows of `OPTS` in `shell.rs`, not listed by `set -o` (as the `hashall` row shows; keep the recorded
   `set/option-table` case as it is). `shopt` lists them in bash's form and gives status 1 when a named option is off
   (bash). Z2 adds `setopt` on the same table.

Not in Z1: `extglob`, `failglob`, the other zsh qualifiers (time, size, owner, `e`, `+`), `glob_star_short`.

## Files to read

- AGENTS.md; spec/decisions/0008, 0009, 0034; docs/roadmap.md "M4 slices"
- `crates/psh/src/glob.rs` and its tests, `expand.rs` (the caller), `pattern.rs`, `shell.rs` (`Options`, `OPTS`),
  `builtin.rs`; `crates/psh-syntax/src/parse/word.rs`, `parse/lexer.rs`, `parse/list.rs` (function definitions)
- `tests/l3/`, `tests/posix/record.sh`, `tests/posix/run.sh` (`run_l3`)

## Plan

Red first: commit the new rows and suite cases alone, run them, quote their failure in the report; then
the code. Each step green before the next. Behavior is suite data: the L2 or L3 cases of the slice, plus
own cases in `tests/posix/ext/` (expected output from bash or zsh, as in the B1 cases there) for what they
do not cover. Parser rows go in the `psh-syntax` table tests. After each step add the cases that pass now
to the must-pass list, and delete the skip lines of this slice (`PSH_POSIX_PASSLIST=file make l2`).
No percentage target: report the raw rate (with an empty skip list) before and after. Each case of the slice that still fails has a
line in `tests/l2/skip.txt` with its true reason; a bug is not a reason.

Budget: 280 net Rust source lines (psh and psh-syntax together); 90 lines of Rust test rows. Report
the count after each step. Over budget: stop and say why in this terminal before you go on.

## Your role: one worker on dev-02

One worker, in the `tdm` space `m4-globs` on dev-02, branch `m4-globs`. Start no other agents. Commit and
push the branch at each green step; never push `main`. Do not run `bd sync` or write bd: the orchestrator
writes bd. Write your report to `~/reports/build-m4-globs.md`, then stop. A question for the user goes in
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

- On branch `m4-globs`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed.
- The raw rate before and after, `make l2`, `make l3` and `make posix` results are in the report.
- The checklist line (docs/v1-checklist.md) names the proof of this slice.
- The report gives the red and green result per step, differences from the reference shell, and the net
  source and test lines.
