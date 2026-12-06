# 0095: text and pattern bugs (Q3)

bd: psh-0as, psh-9xz, psh-um8, psh-ze1, psh-4od, psh-dk1, psh-z06

## Goal

Zero open beads before the daily-drive trial (the user's goal). Q3 closes the beads about text, patterns and expansions.

## Beads

- **psh-0as** (P2): characters are bytes. `${#v}` of `éab` is 4, and `?` in a pattern does not match `é`. The user chose to
  implement 0023: `${#v}`, `${v:offset:length}`, `?` and bracket expressions in patterns (case, `[[ ]]`, globs,
  `${v#p}` and the others), and case change (`${v^}`, `${v^^}`, `${v,}`, `${v,,}`, `typeset -u/-l` if present) work on
  UTF-8 characters. A byte that is not valid UTF-8 counts as one character, as in bash. Find the shared place first (one
  helper that steps one character), and use it everywhere. Do not add a copy for each form. Rows for each form, with
  `é`, a 4-byte character, and an invalid byte. Check the cost: patterns on ASCII text must not get slower (give a
  number). Update 0023 only if its text does not already say this.
- **psh-9xz** (P3): with globstar, `**/**` and `s/**/**` list folders (`s/`, `s/u/`) that bash does not. Compare with
  bash 5.3 `shopt -s globstar`, add rows to the glob table, fix.
- **psh-um8** (P3): `=~` with `r='\'` and `^${r}[a"."]$` against `[ax]` gives 1, bash 5.3 gives 0. The guard in
  `pattern.rs` `regex()` (about line 357: `special && b == b'\\' && next not quoted`). Fix it to match bash, with the row
  in `tests/posix/ext/regex.sh` that kills mutant `pattern.rs:357:21`.
- **psh-ze1** (P3): `compgen -W $'\377'` is a syntax error (`parse_word_list` wants UTF-8), and `compgen -f` and the menu
  leave out a file name that is not UTF-8 (`assist::files` gives `String`). bash keeps the bytes. Fix compgen. For the
  menu, keep the bytes if the change is small. If not, say why in the report.
- **psh-4od** (P4): three small B3 forms: `cat ${x:-<(printf ok)}` (process substitution in a parameter operand),
  `function export { }` is refused (export is a special builtin; check what bash does in and out of posix mode), and
  `{Z..a}` (bash writes an empty word for the backslash). Fix each that bash does differently and POSIX allows.
- **psh-dk1** (P4): `OPTIND=1 cmd` (an assignment before a command, no `local`) does not restore the place of getopts.
  Compare with bash, add the row, fix.
- **psh-z06** (P4): `unset 'FUNCNAME[0]'` in a function has no effect. bash removes the element. About 15 to 20 lines.

## Budget

About 300 source lines and 200 test lines, net.

## Files to read

AGENTS.md, docs/review.md, spec/decisions/0006, 0007, 0008, 0023; `crates/psh/src/param.rs`, `pattern.rs` and
`pattern/`, `glob.rs` and `glob/`, `builtin/compgen.rs`, `assist.rs` (`files`), `tests/posix/ext/`.

## Your role: one worker on dev-02

One worker, in the `tdm` space `q3-text` on dev-02, branch `q3-text`. Start no other agents. Commit and push the branch at each
green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-q3-text.md`, then stop. Ask questions for the user in this terminal, one at a time. Other workers run at the
same time on other branches (the gate lock makes the gates take turns).

## Method

For each bead, in this order: reproduce it, write one red row (a suite case in `tests/posix/` or `tests/posix/ext/` for script
behavior, or a row in the Rust table of the area), see it fail for the expected reason, write the least code that makes
it pass, then run the tests of the area. One commit per bead (`fix(<area>): ...`, with the bead id in the body). Compare
with bash 5.3 (and zsh for zsh features) in the dev shell before you decide what is right. If a bead is already fixed on
main, or the bead is wrong, prove it with a row and say so in the report: do not change code for it.

## Constraints

- Change POSIX behavior on purpose only with a decision record (AGENTS.md). If a fix needs one, or bash and POSIX
  disagree, stop and ask the user.
- No new crate, no flake input, no new feature flag. No `pub` beyond `pub(crate)`. Use `#[expect]` with a reason, never
  `#[allow]`. Search for an existing function before you write one (`rg`).
- Other workers run on other branches at the same time. Touch only the files that your beads need. Do not reformat or
  rename code outside them.
- Mutants: zero missed in the critical modules that the diff touches (`.cargo/mutants.toml`).
- Never print the environment or a secret. Never use `sudo`. Never use `pkill -f`. Put scratch folders in `mktemp -d` only.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- If you go over the budget, stop and ask the user with the numbers. The user accepts up to +20% for fixes that a review
  finds. If a check fails twice, stop and ask the user in this terminal.

## Done when

- Each bead has a red and a green row, or a proof that it needs no change.
- On the branch, once: `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"`
  and `nix build .#psh` pass, and the branch is pushed.
- `make posix`, `make l2`, `make l3` and `make compat` run once at the end. Counts are the same as base or higher, and
  the report gives both.
- The report gives, per bead: the cause, the red and green rows, and the commit. It also gives the net source and test
  lines.
