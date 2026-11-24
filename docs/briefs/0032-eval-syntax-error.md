# 0032: A syntax error in eval or dot text ends a script, also under command

bd: psh-xhl.6

## Goal

`psh -c 'command eval fi; echo survived'` exits with a status from 1 to 125 and does not print
`survived`. Now it goes on, as dash and bash do. yash exits, and POSIX.1-2024 says it must:

- XCU 2.8.1, table: "Shell language syntax error | shall exit" (non-interactive). Note 1, which lets
  `command` keep the shell, is only on the row "Special built-in utility error".
- `eval`, EXIT STATUS: "a non-zero exit status if the concatenation could not be parsed as a command
  and the shell is interactive (and therefore did not abort)".
- `.`, EXIT STATUS: "if the commands in the file could not be parsed, and the shell is interactive
  (and therefore does not abort)".

So a parse error in the text of `eval` or of a file of `.` ends a non-interactive shell, with or
without `command`. An interactive shell does not exit: the command ends with a non-zero status.

This is a deviation from dash on purpose: write the decision record (the next number in
`spec/decisions/`, short: the rule, the quotes above, dash and bash differ, yash agrees).

## Your role: one worker on dev-02

One worker, in the `tdm` space `eval-syntax` on dev-02, branch `eval-syntax`. Start no other agents.
Commit and push the branch at each green step; never push `main`. `bd sync` (under zsh) at start and
end; append notes to psh-xhl.6 with `--append-notes` (never `--notes`); never close a task. Write your
report to `~/reports/build-eval-syntax.md`, then stop. A question for the user goes in this terminal.

## Files to read

- AGENTS.md, spec/decisions/0028 and the record of PR 5 for `Flow::Fatal` (grep `Fatal`)
- `crates/psh/src/script.rs` (`run_text`, `run_sourced`, `run_loop`), `crates/psh/src/builtin.rs`
  (`eval`, `.`, `command`)
- `tests/posix/record.sh` and `record-with-yash.txt`

## Plan

1. Red: own suite cases for `command eval fi`, `command . ./bad` (a file with a syntax error) and
   the same without `command`, each followed by `echo survived`. Record them from yash (add them to
   `record-with-yash.txt`). See them fail.
2. Green: a syntax error of `run_loop` in `eval` or `.` text gives `Flow::Fatal`, which `command` does
   not suppress. An interactive shell keeps its rule (it goes on). Use the flow types that exist.
3. Check that the yash and smoosh counts stay the same.

## Constraints

- Budget: 15 net source lines. Suite cases only; no Rust test.
- Scratch folders: remove them by a literal path (`rm -rf /home/omega24/tmp/x`), never by a variable.
- Record on dev-02 only. Never write an expected file by hand.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `flake.nix`,
  `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when:

- On branch `eval-syntax`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed.
- `PSH_POSIX_SUITES="yash m2 smoosh own" make posix`: yash-m1 4009/4009, yash-m2 7041/7041, smoosh
  target 153/153 and target-m2 5/5, own 100%.
- The report gives the red and green results and the net source lines.
