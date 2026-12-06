# 0050: M4 B3, brace expansion, bash parameter operators, `<<<`, `<( )`, `function`

bd: psh-cz5.1.3

## Goal

bash's expansions of 0008 L2. Proof: the B3 files of `tests/l2/targets.txt` and the `# B3:` lines of
`tests/l2/skip.txt` (26 cases). `glob-bash` and `globstar` belong to Z1's glob options: leave their skip lines as
they are and do not count them. The `shopt` subset is Z1's (moved from this slice).

## Design

1. Brace expansion (new file `crates/psh/src/brace.rs`): on word parts, before the other expansions, for command
   words, `for` words and array literal items; not for assignments, redirect targets, `case` or `[[ ]]`. `{a,b}`,
   nested, `{1..5}`, `{01..10}`, `{a..e}`, `{1..9..2}`, with prefix and suffix. A quoted or escaped `{` `,` `}`
   is literal. Limit the number of results so that `{1..1000000000}` fails with an error and not a full memory.
   Off in posix mode, where the word stays as it is (0034): add the own suite case.
   A case of `make posix` that fails only for this reason goes in `tests/posix/skip.txt` with the reason "0034", and must
   pass with `--posix` (say in the report how you ran it).
2. Parameter operators (`param.rs`): `${v/p/r}`, `${v//p/r}`, `${v/#p/r}`, `${v/%p/r}` (longest match, `Pattern`;
   `&` in the replacement as bash 5.3 does it); `${v:o}` and `${v:o:l}` with arithmetic operands, negative offsets
   and lengths, on scalars, `${a[@]:o:l}` and `${@:o:l}`; `${v^}`, `${v^^}`, `${v,}`, `${v,,}` with an optional
   pattern; `${!name}` (indirect; `${!a[@]}` stays the keys). They apply to each element of `${a[@]}`.
   ParamOp and Modifier grow in the B1 style.
3. Here string: `<<<word` is a `RedirectKind` whose input is the expanded word and a newline. It uses the same
   file or pipe code as the here-document.
4. Process substitution `<(list)` and `>(list)`: a `WordPart`; it expands to `/dev/fd/N`. The pipe end stays
   open for the command that gets the name (no close-on-exec for that command) and closes in the shell when the
   command ends. The process is a child of the shell; its end is reaped and does not set `$?`. fd handling goes
   through `sys.rs` and the helpers in `redir.rs` and `subst.rs`: search them first.
5. `function name [()] compound`: any word without quotes or expansions can be the name.

Not in B3: `${!prefix*}`, `${v@Q}`, `coproc`, `extglob`, `shopt`, `mapfile`.

## Files to read

- AGENTS.md; spec/decisions/0008, 0009, 0028, 0034; docs/roadmap.md "M4 slices"
- `crates/psh/src/param.rs`, `expand.rs`, `field.rs`, `pattern.rs`, `redir.rs`, `subst.rs`, `exec.rs`, `sys.rs`
- `crates/psh-syntax/src/tree.rs`, `parse/param.rs`, `parse/word.rs`, `parse/lexer.rs`, `parse/heredoc.rs`, `parse/list.rs`

## Plan

Red first: commit the new rows and suite cases alone, run them, quote their failure in the report; then
the code. Each step green before the next. Behavior is suite data: the L2 or L3 cases of the slice, plus
own cases in `tests/posix/ext/` (expected output from bash or zsh, as in the B1 cases there) for what they
do not cover. Parser rows go in the `psh-syntax` table tests. After each step add the cases that pass now
to the must-pass list, and delete the skip lines of this slice (`PSH_POSIX_PASSLIST=file make l2`).
No percentage target: report the raw rate (with an empty skip list) before and after. Each case of the slice that still fails has a
line in `tests/l2/skip.txt` with its true reason; a bug is not a reason.

Budget: 560 net Rust source lines (psh and psh-syntax together); 100 lines of Rust test rows. Report
the count after each step. Over budget: stop and say why in this terminal before you go on.

## Your role: one worker on dev-02

One worker, in the `tdm` space `m4-expand` on dev-02, branch `m4-expand`. Start no other agents. Commit and
push the branch at each green step; never push `main`. Do not run `bd sync` or write bd: the orchestrator
writes bd. Write your report to `~/reports/build-m4-expand.md`, then stop. A question for the user goes in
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

- On branch `m4-expand`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed.
- The raw rate before and after, `make l2`, `make l3` and `make posix` results are in the report.
- The checklist line (docs/v1-checklist.md) names the proof of this slice.
- The report gives the red and green result per step, differences from the reference shell, and the net
  source and test lines.
