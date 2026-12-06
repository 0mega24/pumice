# 0057: M4 K3a, extended patterns (`extglob`)

bd: psh-cz5.3.3

## Goal

`?(a|b)`, `*(a|b)`, `+(a|b)`, `@(a|b)` and `!(a|b)` work in `[[ ]]`, `case`, globs, `${v#p}` and the other pattern operators, and
`compgen -X`, as spec/decisions/0036-extglob.md says. bash-completion itself is K3b, not this slice.

## Design

1. `psh-syntax`: in `word_parts` (parse/word.rs), an unquoted `(` after one of `? * + @ !` is a part of the word up to its `)`, with the
   nested groups balanced. Inside, blanks, `|`, `&`, `;`, `<`, `>` and newline are text; quotes, `$`, backquotes and backslash
   keep their meaning, so a group can hold `"$x"`. Use the depth that the loop already has. The glob qualifiers of Z1 (`qualifier_len`) keep
   their behavior. Not in posix mode. `!(` at the start of a command and `[[ !( ... ) ]]` before an operand stay negation; an
   empty `X()` at the start of a command stays a function definition. Unfinished input is `Incomplete` (0009).
2. The option: `extglob` in `Options`, `shopt` (`NAMES`, in the order of bash) and `setopt` if the table gives it at no cost. Off at the
   start. One place reads it for a pattern; do not add the check to each caller twice.
3. `pattern.rs`: one new `Item` for a group (its kind and its alternatives, each a list of items). `Pattern` keeps the two
   fast loops (`matches`, `longest`) for a pattern with no group. With a group, both come from one function that maps a set of
   text offsets to the set of offsets after the items (a set of offsets, not backtracking), so the cost is polynomial:
   `+(+(+(a)))` on 5,000 bytes ends at once. `!(...)` at an offset gives each end that its alternatives do not give. `fold`
   applies in groups.
   `matches` is "the end of the text is in the set", `longest` is the largest offset.
   A limit on the depth of nested groups, so that a pattern from data cannot overflow the stack: deeper text is plain. Choose it and say why.
4. A `(`, `|` or `)` counts only when it is not quoted, also when it comes from an expansion (as bash: `g='@(a|b)'; [[ a == $g ]]`).
5. Globs: a component with a group is a pattern (`is_pattern`). With the option on, `*(...)` and `?(...)` at the end are groups and
   not qualifiers. The rule for a leading dot: compare with bash and record what it does (`@(.a|b)`, `.@(a|b)`, `!(x)`,
   `dotglob`). A `/` in a group: as bash (it cuts the component).
6. `compgen -X` uses the option, so `builtin-completion` 036 and 037 pass: remove their lines from `tests/l2/skip.txt`.

Red first, in one commit with rows only, with each failure quoted in the report: the L2 files `extglob-match` (29 cases) and `extglob-files`
(23) as slice `K3` in `tests/l2/targets.txt`; rows in the tables of `pattern/tests.rs`, `glob/tests.rs` and the syntax tests; suite
cases in `tests/posix/ext/` only for what those do not cover: posix mode off, the option off, the two `!(` rules, quoted groups.
Compare with `bash` 5.3 (`/run/current-system/sw/bin/bash` on dev-02); list each difference in the report.

Not in K3a: `globskipdots`, `failglob`, `GLOBIGNORE`, `extglob` in `=~`, the alternatives of zsh (`(a|b)`), bash-completion.

Budget: 230 source lines net, 60 Rust test lines net (tables; suite cases do not count). Over it: stop and ask with the numbers from
`git diff --numstat origin/main -- crates` (say what could be left out). Count with it, not by estimate.

## Files to read

- AGENTS.md; docs/review.md; spec/decisions/0008, 0009, 0028, 0034, 0036; docs/briefs/0051-m4-globs.md
- `crates/psh/src/pattern.rs` and its tests, `glob.rs`, `builtin/shopt.rs`, `builtin/test.rs`, `param.rs`, `exec.rs` (`case`),
  `builtin/compgen.rs`, `shell.rs` (`Options`); `crates/psh-syntax/src/parse/word.rs`
- `$PUMICE_OILS_TESTS/extglob-match.test.sh`, `extglob-files.test.sh`

## Your role: one worker on dev-02

One worker, in the `tdm` space `m4-extglob` on dev-02, branch `m4-extglob`. Start no other agents. Commit and
push the branch at each green step; never push `main`. Do not run `bd sync` or write bd. Write your report to
`~/reports/build-m4-extglob.md`, then stop. A question for the user goes in this terminal. No other worker runs. Do not
merge `main` unless the orchestrator asks. If `git commit` or `git push` is denied, say so in the report and leave the work staged.

## Constraints

- Copy the repo patterns and search (`rg`) before you add a helper. No helper for one caller. Keep the code small.
- No new crate, no flake input, no lock file change. No `pub` beyond `pub(crate)`, except tree types that `psh` needs. `#[expect]`
  with a reason, never `#[allow]`.
- Valid POSIX scripts must not change (0008, 0034): `make posix` stays yash-m1 4009/4009, smoosh target
  153/153 and 5/5, own all. L2 and L3 counts do not go down.
- `psh-syntax` stays lossless and accepts incomplete input (0009). The fast loops of `pattern.rs` keep their speed.
- Zero missed mutants in the critical modules (`parse/**`, `pattern.rs` and `glob.rs` are critical).
- Never print the environment or a secret: no `env`, `printenv`, `export -p`, `declare -x` or `set` without a filter. Comparison
  scripts run with `env -i PATH="$PATH" HOME=/nonexistent`.
- Scratch folders: remove them by a literal path (`rm -rf /home/omega24/tmp/x`), never by a variable.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `m4-extglob`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; the branch is pushed. Wait for the lock only; no load gate, never plain `flock`. A mutant is caught only by a test that is
  not a known flake (psh-cmt, psh-nwl): if a log names only such a test, say so.
- `make posix`, `make l2`, `make l3` and `make compat` once at the end, with counts before and after in the report.
- A recording (docs/review.md): `docs/evidence/m4-extglob.tape` with the settings of `m4-compat.tape`, then
  `docs/evidence/record.sh m4-extglob`: a glob with `!(...)`, a `case`, `[[ ]]`, `${v%%+( )}`, and one case in posix mode. Keep the tape short:
  a long tape lost its end in the last slice. Read the last part of the transcript and the last frame yourself.
- The checklist line (docs/v1-checklist.md) names the proof.
- The report gives red and green per step, differences from bash, net source and test lines, and the time of the `+(+(+(a)))` row.
