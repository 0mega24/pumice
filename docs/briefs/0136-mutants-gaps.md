# 0136: two missed mutants in critical modules (psh-gwp)

## Goal

Zero missed mutants in the critical modules (spec/decisions/0028). A full run on main (03725f4) found two that no
test catches:

1. `crates/psh/src/glob.rs:127:45`, `replace && with || in split_qualifiers`. The line is
   `.any(|(&b, &o)| o != Origin::Quoted && matches!(b, b'*' | b'?' | b']'))`: a quoted `*`, `?` or `]` before
   the `(` must not make the word a pattern with qualifiers (for example `'*'(.)` or `"a*"(N)` stays a plain word).
2. `crates/psh/src/pattern.rs:144:35`, `replace - with / in Pattern::compile` (`let start = i - 1;`). Find what
   `start` changes (an error position, a group span, a later slice) and add a case that shows it.

## Design

- For each mutant: write one row that fails with the mutant and passes without it (red: apply the mutant by hand,
  see the row fail; green: undo it). Put the row in the existing table of that module (`glob/tests.rs`,
  `pattern/tests.rs`) or, if the behavior is shell output, as an own POSIX suite case or an `ext/` case. No new
  test function when a table exists.
- If a mutant is equivalent (no input can tell the two programs apart), prove it in the report in two or three
  sentences and stop: an exclusion needs a decision record and the user's word.
- Do not change source code unless the row shows a real bug; then fix it and say so.

Budget: about 20 lines.

## Your role: one worker

One worker, in the `tdm` space `mutants-gaps`, branch `mutants-gaps`. Start no other agents. Commit and push the
branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-mutants-gaps.md`, then stop. Ask questions for the user in this terminal, one at a time. Git: a fix
to an earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main
into the branch. Make file edits with the Edit or Write tool, not shell heredocs. Run long checks as
`cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line.

## Constraints

- No new crate, no flake input, no CI change, no mutants exclusion. Do not edit AGENTS.md, docs/progress.md,
  docs/roadmap.md or `.github/`.
- The host is shared and loaded: run only `cargo mutants -j 2 -f <file> --re '<the mutant>'` style runs for the two
  mutants, not a full run.
- Before you report: `make quick`, `cargo nextest run -p psh`, clippy `-D warnings`, and the two mutants run again
  and caught.

## Done when

- Both mutants are caught (or one is shown equivalent); the branch is pushed; the report gives the red and green
  for each row.
