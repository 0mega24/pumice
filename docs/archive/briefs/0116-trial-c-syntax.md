# 0116: trial batch C: builtin, ${v@Q}, ${+v} and always (psh-68c.5, .6, .7, .9)

## Goal

Porting the user's `.zshrc` in the trial found four gaps. `zoxide init bash|zsh` and `starship init zsh` fail on the
first three, and the user's `~/.zshrc.fetch3d` fails on the fourth:

1. **psh-68c.5** `builtin NAME ARGS`: "builtin: not found". bash and zsh run the builtin NAME, never a function or
   alias of that name; with no such builtin: an error, status 1.
2. **psh-68c.6** `${v@Q}` and the other bash `@` operators: a syntax error. bash: `@Q` (quoted for reuse), `@E`
   (backslash escapes expanded), `@P` (prompt expansion), `@A` (an assignment), `@a` (attributes), `@U` `@u` `@L`
   (case), `@K` `@k` (assoc arrays).
3. **psh-68c.7** zsh `${+name}` and `${+name[key]}`: a syntax error. zsh: 1 when the parameter (or the element) is set,
   else 0. `${+functions[name]}` asks if a function exists: support the zsh special arrays that psh already has for
   lookups, and say in the report which ones (do not add new special arrays in this slice).
4. **psh-68c.9** zsh `{ list } always { list }`: a syntax error. zsh: the second list runs after the first, also when
   the first fails or `return`s or a signal ends it; the status is the first list's.

## Design

- The parser (`crates/psh-syntax`, `ParamOp` in `tree.rs`) stays lossless and accepts incomplete input (0009). Copy
  how the existing operators (`${v^^}`, `${v,,}`, slices) are lexed, parsed and expanded; one table of operators.
- `builtin`: in the builtin table (`crates/psh/src/builtin.rs`), dispatching to the builtin of the name.
- In `--posix` mode, `${v@...}`, `${+v}` and `always` keep the POSIX meaning or error as the other extensions do (copy
  how `[[` is turned off in posix mode).
- One decision record, `spec/decisions/0054-trial-syntax.md`: the four additions, the bash or zsh rule each follows,
  and what is left out (for example `@P` if it needs the prompt code: say so). AGENTS.md asks for a record when syntax
  is added.
- `docs/book/src/scripting.md`: add them to the tables of what works.

Not in this slice: `autoload`, `zle`, `add-zle-hook-widget`, `emulate`, `typeset -g` beyond what exists, other trial
beads.

Budget: source about 200 lines; tests as suite cases (data) plus a parser row or two.

## Tests (red first)

Script behavior is a suite case (`tests/posix/` layout and the own cases of bash and zsh extensions; find where `[[`
and `${v^^}` cases live and copy the pattern). Cases: `builtin echo hi`, `builtin` of a name that is a function too,
`builtin nosuch`; each `@` operator with a tricky value (a space, a quote, a newline); `${+x}` set and unset, of an
array element, of `functions[f]`; `always` after success, failure, `return` in a function, and `exit`. Check the
expected output against real bash 5 and zsh 5.9 (in the dev shell) and say in the report which shell each case
follows. Also: `eval "$(zoxide init bash)"` and `eval "$(zoxide init zsh)"` run with no error (if zoxide is in the dev
shell; if not, say so and use a saved copy of the init text from a scratch folder, not in the repo).

## Your role: one worker on dev-01

One worker, in the `tdm` space `trial-c` on dev-01, branch `trial-c`. Start no other agents. Commit and push the branch
at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-trial-c.md`, then stop. Ask questions for the user in this terminal, one at a time. Git: a fix to an
earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main into
the branch. Make file edits with the Edit or Write tool, not shell heredocs. Quote paths in `rm`
(`rm -f -- "${d:?}"/x`) and put no command substitution in an `rm` line. Run long checks as
`cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line, never for a pattern that a clean run may not print.
Run tests that start psh in a pty through `~/.config/herdr-core/sigclear setsid -w`. One commit for each of the four
additions, so each can be reverted alone.

## Constraints

- No new crate, no flake input, no CI change. Do not edit AGENTS.md, docs/progress.md, docs/roadmap.md or `.github/`.
- Do not weaken, skip or delete a test; ask the user in this terminal before you change an existing one.
- Before you report: `make quick`, `cargo nextest run -p psh-syntax`, `cargo nextest run -p psh`,
  `PSH_POSIX_SUITES=own make posix`, `cargo clippy --workspace --all-targets -- -D warnings`, and `make mutants` once
  (zero missed in the critical modules).
- If you go over the budget, stop and ask the user with the numbers. If a check fails twice, stop and ask the user in
  this terminal.

## Done when

- Each new case was red before its change and is green after; the commands above pass; the branch is pushed.
- The report gives net source and test lines, red and green output, which shell each case follows, and what was left
  out.
