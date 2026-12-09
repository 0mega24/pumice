# 0143: `psh --agent --repl` (agent-repl, psh-g7i)

## Goal

Implement spec/decisions/0058 exactly. Read it first, then 0012. The user chose one session shell with kept
state (2026-12-09).

## Files to read

- `crates/psh/src/main.rs`: `parse_options` (the `--agent` arm near line 361), the refusal near line 162, the
  timeout and max-output checks after it, and how `-c` and stdin runs start.
- `crates/psh/src/script.rs`: `run_command_string`, `run_stdin` (copy how it reads and parses input that may be
  incomplete; psh-syntax accepts incomplete input, 0009).
- Where agent mode writes the JSON error line and ends the run (`rg 'json' crates/psh/src/exec.rs
  crates/psh/src/main.rs`). The REPL must catch that end for one input and go on, not add a second error path.
- `crates/psh/tests/cli.rs`: the agent rows and their helpers.

## Design notes

- Reuse the stdin reader of `run_stdin`; do not write a second parser loop. If `run_stdin` can take a "keep
  going after a fatal error, print the status" switch with a few lines, do that; else one small loop in
  script.rs next to it.
- Programs get `/dev/null` as stdin: open it once and pass it the way redirections do; do not touch the shell's
  own fd 0 that the reader needs.
- The prompt only when `sys::is_tty(0)`.
- Help text (`--help`), the man page option list and the book agent page get one entry each. Find them with
  `rg -- '--agent' man docs/book crates/psh/src/main.rs`.

## Tests (red first)

One table in `crates/psh/tests/cli.rs` through the existing helpers, stdin from a pipe, rows:
1. `FOO=1` then `echo $FOO`: `1`, two `[status 0]` lines.
2. `false` then `echo ok`: the JSON error line, `[status 1]`, then `ok`.
3. `echo $NOPE` (nounset) then `echo ok`: error line, then `ok`.
4. `if true` / `then echo a` / `fi`: `a` once.
5. `exit 3` then `echo no`: exit status 3, no `no`.
6. `cat` then `echo ok`: `cat` reads `/dev/null`, so `ok` follows at once.
7. `--repl` without `--agent`, and `--agent --repl --timeout 5`: usage errors.
8. `--agent` with no script on a pty: the new message (only if a pty helper exists in cli.rs or
   interactive.rs; else say so in the report).

Budget: about 150 lines source and tests.

## Your role: one worker on dev-02

One worker, in the `tdm` space `agent-repl` on dev-02, branch `agent-repl`. Start no other agents. Commit and
push the branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Do not ask
questions in the terminal: a blocker goes in the report under "Blocked", then stop. Write your report to
`~/reports/build-agent-repl.md`, then stop. Git: a fix to an earlier commit of the branch is
`git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge
main into the branch. Make file edits with the Edit or Write tool, not shell heredocs. Run long checks as
`cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line. Run tests that start psh in a pty through
`~/.config/herdr-core/sigclear setsid -w`.

## Constraints

- No new crate, no flake input, no `.github/` change. Do not edit AGENTS.md, docs/progress.md or docs/roadmap.md.
- Do not change existing test rows. A row that fails because of the new behavior: stop and report it.
- Lean rules of AGENTS.md: search before you write, table tests through the existing helpers, delete what your
  change makes dead, stay in the budget (over it: stop and say why).
- Comments say why, never history (0007; `make comments`).
- Never print the environment or secrets.
- Before you report: `flock -o /tmp/pumice-check.lock make check MUTANTS_JOBS=8 && nix build .#psh`.

## Done when

- All rows were red first and are green; `make check` and `nix build .#psh` pass; the branch is pushed; the
  report gives the red and green output, the gate result and net source and test lines.
