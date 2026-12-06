# 0048: M4 B1, arrays, `local`, `declare`/`typeset`, `source`

bd: psh-cz5.1.4

## Goal

The bash variable model of 0008 L2: indexed and associative arrays (0-based), `local`, the
`declare`/`typeset` subset and `source`. Most other M4 slices (B2, B3, Z1, Z2, K1) build on it. Proof:
the B1 files of `tests/l2/targets.txt` (`make l2`, B1 15/238 now).

## Design

1. Value model (`crates/psh/src/shell.rs`): `Var.value: Option<Value>` with
   `enum Value { Scalar(Vec<u8>), Indexed(BTreeMap<usize, Vec<u8>>), Assoc(BTreeMap<Vec<u8>, Vec<u8>>) }`.
   `BTreeMap` because indexed arrays are sparse and `${!a[@]}` lists keys in order; assoc keys list in
   sorted order (deterministic; bash's hash order is not a contract). Lookup stays one `HashMap` get on
   `sh.vars`. `sh.var(name)` keeps its signature and gives element 0 of an indexed array (bash `$a`),
   so the callers that read scalars (`PATH`, `IFS`, prompt, Lua) do not change. Arrays are not
   exported (as bash).
2. Attributes on `Var`: `integer` (`-i`: an assignment evaluates the value with the existing
   `arith` code) next to `exported` and `readonly`. `-a`/`-A` are the `Value` kind, not flags.
3. `local`: dynamic scope as bash. Each function call pushes a frame of saved variables
   (`Vec<Vec<(Vec<u8>, Option<Var>)>>` on `Shell`); `local NAME` saves the old `Var` in the top frame
   once, and `call` in `exec.rs` restores the frame when the function ends (copy `restore_var`, which
   does this for `a=1 cmd`). `local` outside a function is an error, status 1.
4. Syntax (`psh-syntax`, 0008 covers it, 0009 lossless): an assignment value is a word or an array
   literal `( item... )`, item = a word or `[key]=word`; an assignment name can have a subscript
   (`a[i]=v`, `a[$k]+=v`) and `+=`. The words after `declare`, `typeset`, `local`, `export` and
   `readonly` parse as assignments when they have the assignment form (bash does the same), so
   `declare -A m=([x]=1)` works. Incomplete input (`a=(1`) stays a continuation, not an error.
5. Expansion (`param.rs`, `field.rs`): a `Parameter` gets an optional subscript: `${a[i]}` (an
   arithmetic index for indexed arrays, negative from the end; a string key for assoc), `${a[@]}` and
   `${a[*]}` (fields like `"$@"` and `"$*"`), `${#a[@]}`, `${#a[i]}`, `${!a[@]}`, and the existing
   operators on them (`${a[@]:-x}`, `${a[i]#p}`). `$a[1]` stays POSIX (`$a` then `[1]`).
6. Builtins (`builtin/vars.rs`): `declare` and `typeset` (one function) with `-a -A -i -r -x -g -p -f`
   (`-p` prints in bash's form: `declare -a a=([0]="x" [1]="y")`; `-f` lists functions); in a function
   they act as `local` unless `-g`. `unset 'a[i]'` and `unset -v a`. `source` is `.`; its extra operands
   are the positional parameters while the file runs (bash). `set` lists arrays in the `declare -p` form.
7. Posix mode (0034): an array literal or a subscript in an assignment or expansion is an error at run
   time in posix mode (status 2, "arrays are off in posix mode"); the builtins stay (they change no
   valid POSIX script). One suite case for the off state.

Not in B1: `declare -n` (namerefs), `-l -u -t`, `mapfile`, `${!prefix*}`, `${a[@]:o:l}` (B3 slices),
array arithmetic inside `(( ))` (B2), zsh array flags (Z2).

## Files to read

- AGENTS.md; spec/decisions/0008, 0009, 0028, 0034; docs/roadmap.md "M4 slices"
- `crates/psh/src/shell.rs` (`Var`, `set_var`, `restore_var`), `exec.rs` (`call`, the assignments
  before a command), `param.rs`, `field.rs`, `expand.rs`, `builtin/vars.rs`, `builtin.rs` (`.`)
- `crates/psh-syntax/src/tree.rs` (`Assignment`, `Parameter`), `parse/simple.rs`, `parse/param.rs`,
  `parse/lexer*`
- The B1 files of `tests/l2/targets.txt` in `$PUMICE_OILS_TESTS`

## Plan

Red first: commit the new rows and suite cases alone, run them, quote their failure in the report;
then the code. Work in this order, each step green before the next: the `Value` type with no
behavior change; the syntax; indexed arrays and their expansions; assoc arrays; `local`;
`declare`/`typeset`; `unset`, `source`; posix mode. Behavior is suite data: B1 L2 cases plus own cases
(`tests/posix/ext/` or a new `tests/l2`-style own folder: pick the one the existing ext cases use) for
what Oils does not cover. Parser rows go in the `psh-syntax` table tests. After each step, add the new
passing cases to `tests/l2/must-pass.txt` (`PSH_POSIX_PASSLIST=file make l2`).

Target: at least 80% of the B1 cases pass; each B1 case that still fails has a line in
`tests/l2/skip.txt` with its reason (a later slice, or "not in B1" from the list above).

Budget: 450 net Rust source lines (psh and psh-syntax together); 80 lines of Rust test rows. Report the
count after each step; over budget: stop and say why.

## Your role: one worker on dev-02

One worker, in the `tdm` space `m4-arrays` on dev-02, branch `m4-arrays`. Start no other agents. Commit
and push the branch at each green step; never push `main`. Do not run `bd sync` or write bd: the
orchestrator writes bd. Write your report to `~/reports/build-m4-arrays.md`, then stop. A question for
the user goes in this terminal. No other worker runs now; before you report, `git merge origin/main`
if `main` moved, and resolve conflicts by keeping both sides. If `git commit` or `git push` is denied,
say so in the report and leave the work staged.

## Constraints

- Copy the repo patterns: `restore_var` for saved variables, the `Modifier`/`ParamOp` shape for the
  subscript, the builtin table in `builtin.rs`, the table tests of `psh-syntax` and
  `crates/psh/tests/`. Search (`rg`) before you add a helper.
- No new crate. No `unsafe`. No `pub` beyond `pub(crate)`. `#[expect]` with a reason, never `#[allow]`.
- Valid POSIX scripts must not change: `make posix` (yash-m1 4009/4009, smoosh target 153/153 and 5/5,
  own 524/524) stays the same.
- `psh-syntax/src/parse/**` and `field.rs` are critical modules: zero missed mutants (`make mutants`).
- The first prompt stays within 0017 (`make bench-check`).
- Scratch folders: remove them by a literal path (`rm -rf /home/omega24/tmp/x`), never by a variable.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `flake.nix`,
  `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `m4-arrays`, on dev-02, once: `make check MUTANTS_JOBS=8`, `make bench-check` and
  `nix build .#psh` pass; the branch is pushed.
- `make l2`: the B1 rate (and the others, which must not go down); `make posix` as above.
- The checklist line for L2 (docs/v1-checklist.md) names the B1 part of its proof.
- The report gives the red and green result per step, the `make l2` rates, and the net source and
  test lines.
