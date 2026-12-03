# 0123: "did you mean" after a command that is not found (psh-68c.19)

## Goal

The user's zsh history has about 40 typos of commands: `cluade`, `claide` and `clade` (claude), `clea`, `cler` and
`claer` (clear), `nmtiu` and `nmtuji` (nmtui), `bto` (btop), `lsblj` (lsblk), `clocl` (cloc). psh prints
`cluade: not found` and nothing more. An interactive psh must also name the closest command, once:

```
$ cluade --resume
psh: line 1: cluade: not found
psh: did you mean 'claude'?
```

## Design

1. In `not_found` (`crates/psh/src/exec.rs`), after the message and before the `not_found` Lua hook: when the shell is
   interactive, not restricted and not `--agent`, find the closest name among `assist::commands(sh, "")` (built-ins,
   functions, aliases and the programs of `PATH`; do not write a second list) and write `psh: did you mean 'NAME'?`
   to standard error. Nothing when no name is close enough. No prompt, no auto-correct, no change of the status (127).
2. Close enough: the optimal string alignment distance (Levenshtein with a swap of two neighbor characters as one
   step) is 1 for a name of up to 4 characters, and up to 2 for a longer one. Of the names at the smallest distance,
   take the one with the same first character, then the shortest, then the first in byte order, so the result is
   stable. Compare bytes; a name with `/` gets no suggestion.
3. One small pure function for the distance (search the repo first: none was found in `crates/`), with a limit so it
   stops early on names that are too far.
4. Docs: one sentence in the book where `not_found` or the interactive mode is described.

Not in this slice: suggestions for arguments, subcommands (`git stauts`) or paths, a Lua option, the AUTO_CD path.

Budget: about 60 lines of source; tests as rows.

## Tests (red first)

- A table of rows for the pure function: (`cluade`, `claude`) 1, (`nmtiu`, `nmtui`) 1, (`clea`, `clear`) 1, (`bto`,
  `btop`) 1, (`lsblj`, `lsblk`) 1, (`abc`, `xyz`) over the limit; and for the choice: `cluade` with `claude` and
  `clause` on the list gives `claude`.
- Pty or interactive rows (existing helpers): a function `claude() { :; }` in the shell, then `cluade` writes `did you
  mean 'claude'?`; `zzzzqqq` writes no suggestion; `psh -c cluade` (not interactive) writes no suggestion; the
  status stays 127.

## Your role: one worker on dev-01

One worker, in the `tdm` space `did-you-mean` on dev-01, branch `did-you-mean`. Start no other agents. Commit and push
the branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-did-you-mean.md`, then stop. Ask questions for the user in this terminal, one at a time. Git: a fix
to an earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main
into the branch. Make file edits with the Edit or Write tool, not shell heredocs. Quote paths in `rm`
(`rm -f -- "${d:?}"/x`) and put no command substitution in an `rm` line. Run long checks as
`cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line, never for a pattern that a clean run may not print.
Run tests that start psh in a pty through `~/.config/herdr-core/sigclear setsid -w`. Before you write a function,
search for one that does the job (`rg`).

## Constraints

- No new crate, no flake input, no CI change.
- Do not edit AGENTS.md, docs/progress.md, docs/roadmap.md or `.github/`. Do not weaken, skip or delete a test; ask
  the user in this terminal before you change an existing one, with the test name.
- Scripts, `-c`, `--agent` and restricted mode do not change: no new output there.
- Before you report: `make quick`, `cargo nextest run -p psh`, `cargo clippy --workspace --all-targets -- -D
  warnings`, and `make mutants` once (zero missed in the critical modules).
- If you go over the budget, stop and ask the user with the numbers. If a check fails twice, stop and ask the user in
  this terminal.

## Done when

- Each new row was red before the change and is green after; the commands above pass; the branch is pushed.
- The report gives net source and test lines and the red and green output.
