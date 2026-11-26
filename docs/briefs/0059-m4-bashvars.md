# 0059: M4 K3b, bash syntax and variables for bash-completion

bd: psh-cz5.3.5

## Goal

The parts of bash that `bash_completion` 2.16 needs before its functions can run, as spec/decisions/0037-bash-call-stack-and-shopt.md says:
`;;&`, `FUNCNAME`, `BASH_SOURCE`, `printf -v`, `printf %q` and the `shopt` names. `declare -F`, `mapfile`, `bind -v` and
the file itself are K3c.

## Design

1. `;;&`: a third `CaseTerminator` (`Continue`) in `psh-syntax` (lexer.rs, compound.rs, tree.rs, list.rs, and the printer
   in `tests/syntax/common.rs`); in exec.rs the `case` loop goes on with the test of the items after it. `;;&` in posix mode is the
   error of now. Unfinished input is `Incomplete` (0009).
2. The call stack: `Shell::calls`, a `Vec` of name and file for each function call and each sourced file. `exec::call` and
   `script::run_sourced` push and pop it; a `Flow` that leaves the function pops it too. The name and the file are
   `Rc`, so that a call does not allocate. `Function` gets the file that defined it. Do not use `Frame`: a sourced file is not a scope of `local`.
   `FUNCNAME` and `BASH_SOURCE` are read from the stack where the values of a variable are read (`Shell::element` and the one place
   that lists the values of an array, param.rs). `$FUNCNAME`, `${FUNCNAME[1]}`, `${#FUNCNAME[@]}`, `${FUNCNAME[@]}`, `${FUNCNAME-x}`,
   `${!v}`, `[[ ]]` and `(( ))` work. Compare with bash for: the last element `main` (only in a script), a sourced file (`source`), a
   function that a sourced file defines, `unset` at top level, a trap action, a subshell, `return`, `set -u`, interactive mode.
   The order is by the stack, not by the text (`BASH_SOURCE[1]` is the file of the caller).
   `BASH_LINENO` and `caller` are not in scope.
3. `printf -v name`: the value goes to the variable (also `name[i]`, through the code that the other built-ins use for such a name),
   nothing is written, a readonly name or a bad name gives status 1 or 2 as in bash. `%q` in `render`: use `param::quote_for_input`;
   the empty text is `''`, control characters are as `quote_for_input` gives (compare with bash and list the differences).
   Precision and width are as in `%s`. Posix mode: `-v` and `%q` stay as now.
4. `shopt`: the fixed names of 0037 as one table with the real names. `failglob`: a glob with no match is an error (status 1, the
   command does not run; a non-interactive shell goes on with the next command as bash does: compare). `nocasematch`: `[[ ==`, `!=`, `=~`
   and `case` match without case (`Pattern::folded`); not the globs or `${v#p}`. Both options are in `Options` as `nocaseglob` is.
   `compgen -A shopt` lists the names.

Red first, in one commit with rows only, with each failure quoted in the report: the syntax tables for `;;&`; suite cases in
`tests/posix/ext/` (recorded with bash through `make posix-record` if that is what the other extension cases use) for the rest; a Rust table row only
where a suite case cannot show it. Use a file that a case makes itself for `BASH_SOURCE`.

Not in K3b: `declare -F`, `mapfile`, `bind -v`, `local -`, `local -n`, `BASH_VERSINFO`, `BASH_LINENO`, `caller`, `type -P`, `compopt`.
If you see that one of them is needed for a case of this brief, say so in the report; do not add it.

Budget: 230 source lines net, 50 Rust test lines net (suite cases do not count; builtin/test.rs is source). Over it: stop and ask with the numbers from
`git diff --numstat origin/main -- crates`.

## Files to read

- AGENTS.md; docs/review.md; spec/decisions/0008, 0009, 0028, 0034, 0036, 0037; docs/briefs/0057-m4-extglob.md
- `crates/psh-syntax/src/{tree.rs,parse/lexer.rs,parse/compound.rs,parse/list.rs}`; `crates/psh/src/{exec.rs,shell.rs,param.rs,script.rs,builtin.rs}`,
  `builtin/{printf.rs,shopt.rs,test.rs,vars.rs,declare.rs,compgen.rs}`, `glob.rs`, `pattern.rs` (`folded`)

## Your role: one worker on dev-02

One worker, in the `tdm` space `m4-bashvars` on dev-02, branch `m4-bashvars`. Start no other agents. Commit and
push the branch at each green step; never push `main`. Do not run `bd sync` or write bd. Write your report to
`~/reports/build-m4-bashvars.md`, then stop. A question for the user goes in this terminal. No other worker runs. Do not
merge `main` unless the orchestrator asks. If `git commit` or `git push` is denied, say so in the report and leave the work staged.

## Constraints

- Copy the repo patterns and search (`rg`) before you add a helper. No helper for one caller. Keep the code small.
- No new crate, no flake input, no lock file change. No `pub` beyond `pub(crate)`, except tree types that `psh` needs. `#[expect]`
  with a reason, never `#[allow]`.
- Valid POSIX scripts must not change (0008, 0034): `make posix` stays yash-m1 4009/4009, smoosh target
  153/153 and 5/5, own all. L2 and L3 counts do not go down.
- `psh-syntax` stays lossless and accepts incomplete input (0009). A function call must not get slower: no allocation for each call.
- Zero missed mutants in the critical modules (0028).
- Never print the environment or a secret: no `env`, `printenv`, `export -p`, `declare -x` or `set` without a filter. Comparison
  scripts run with `env -i PATH="$PATH" HOME=/nonexistent`. Never use `pkill -f`.
- Scratch folders: remove them by a literal path (`rm -rf /home/omega24/tmp/x`), never by a variable.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `m4-bashvars`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; the branch is pushed. Wait for the lock only; no load gate, never plain `flock`. A mutant is caught only by a test that is
  not a known flake (psh-cmt, psh-nwl): if a log names only such a test, say so.
- `make posix`, `make l2`, `make l3` and `make compat` once at the end, with counts before and after in the report.
- A recording (docs/review.md): `docs/evidence/m4-bashvars.tape` with the settings of `m4-extglob.tape`, then
  `docs/evidence/record.sh m4-bashvars`: `;;&`, a function with `FUNCNAME[@]`, a sourced file with `BASH_SOURCE`, `printf -v` with `%q`, `shopt`, and one
  error (a fixed name). Keep the tape short. Read the last part of the transcript and the last frame yourself.
- The checklist line (docs/v1-checklist.md) names the proof.
- The report gives red and green per step, differences from bash, net source and test lines, and the time of 1,000,000 function calls
  before and after (`main` against the branch, a release build, 5 runs).
