# 0049: M4 B2, `[[ ]]`, `=~`, `(( ))`, `let`, `for (( ; ; ))`

bd: psh-cz5.1.2

## Goal

bash's conditional command and arithmetic of 0008 L2. Proof: the B2 files of `tests/l2/targets.txt`
(`arith bool-parse dbracket dparen for-expr let regex`) and the `# B2:` lines of `tests/l2/skip.txt` (35 cases).

## Design

1. `[[ expr ]]` is a `CompoundKind` with its own expression tree in `psh-syntax` (not, and, or, unary,
   binary, one word; parentheses; `<` and `>` are operators inside). It has redirections like other compound
   commands. `]]` and `[[` are reserved words only at a command start. Newlines are allowed around `&&` and `||`.
2. No field splitting and no pathname expansion in `[[ ]]`. The right side of `==`, `=`, `!=` is a pattern
   (a quoted part is literal): use `Pattern` with the `Field` origins. `-eq` and the other numeric operators
   evaluate with `arith`. The unary operators and `-nt -ot -ef` reuse the code of `builtin/test.rs`: share
   it, do not copy it. `-v` (a set variable or element) works in `[[ ]]` and in `test`; `-o` is an option name.
3. `=~`: POSIX ERE through `regcomp`, `regexec` and `regfree` of `nix::libc` (safe wrapper in `sys.rs`; no new
   crate; bash uses the same functions). A quoted part of the pattern is literal. A match sets the array
   `BASH_REMATCH` (element 0 is the whole match, unset groups are empty). A bad pattern gives status 2.
4. Arithmetic (`arith.rs`): `++ --` (prefix and postfix), `,`, `**`, `base#n`, elements `a[i]` and `m[key]` as
   values and as targets (the B1 subscript code), and a variable whose text is an expression
   (`i='1+0'; $((i))`), with a depth limit. Data is never run as code: the recursion evaluates text without
   `$(...)`, backquotes or `${...}`; those are an error there (write a suite case). A subscript is arithmetic too.
5. `(( expr ))` is a compound command: status 0 when the value is not 0. `((` is tried first; when no
   matching `))` follows, it is a nested subshell (as in bash). `for ((init; cond; step))` with `do ... done`;
   an empty part is allowed; `break` and `continue` work. `let` takes each operand as one expression.

Not in B2: `[[ -a ]]` (bash's old `-e` spelling is allowed in `test` only if it is already there), `printf -v`,
`extglob` patterns, `select`.

## Files to read

- AGENTS.md; spec/decisions/0006, 0008, 0009, 0028, 0034; docs/roadmap.md "M4 slices"
- `crates/psh-syntax/src/tree.rs`, `parse/compound.rs`, `parse/lexer.rs`, `parse/list.rs`
- `crates/psh/src/arith.rs` and its tests, `array.rs`, `builtin/test.rs`, `pattern.rs`, `field.rs`, `exec.rs`
  (`run_compound`), `sys.rs`

## Plan

Red first: commit the new rows and suite cases alone, run them, quote their failure in the report; then
the code. Each step green before the next. Behavior is suite data: the L2 or L3 cases of the slice, plus
own cases in `tests/posix/ext/` (expected output from bash or zsh, as in the B1 cases there) for what they
do not cover. Parser rows go in the `psh-syntax` table tests. After each step add the cases that pass now
to the must-pass list, and delete the skip lines of this slice (`PSH_POSIX_PASSLIST=file make l2`).
No percentage target: report the raw rate (with an empty skip list) before and after. Each case of the slice that still fails has a
line in `tests/l2/skip.txt` with its true reason; a bug is not a reason.

Budget: 620 net Rust source lines (psh and psh-syntax together); 100 lines of Rust test rows. Report
the count after each step. Over budget: stop and say why in this terminal before you go on.

## Your role: one worker on dev-02

One worker, in the `tdm` space `m4-tests` on dev-02, branch `m4-tests`. Start no other agents. Commit and
push the branch at each green step; never push `main`. Do not run `bd sync` or write bd: the orchestrator
writes bd. Write your report to `~/reports/build-m4-tests.md`, then stop. A question for the user goes in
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

- On branch `m4-tests`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed.
- The raw rate before and after, `make l2`, `make l3` and `make posix` results are in the report.
- The checklist line (docs/v1-checklist.md) names the proof of this slice.
- The report gives the red and green result per step, differences from the reference shell, and the net
  source and test lines.
