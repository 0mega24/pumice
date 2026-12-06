# 0133: `a_paste_waits_for_enter` fails again under load

## Goal

`a_paste_waits_for_enter` (`crates/psh/tests/interactive.rs`, about line 3278) fails again: in CI on PR 138 (run
47693854103) and once in a local `make check` on dev-02 on 2026-12-06. Brief 0125 fixed one cause. Make it pass
every time, by a fix of the cause. The user agreed earlier (brief 0125) that this test may change if the cause is
the timing of the test.

## What the orchestrator found (check it)

The third row failed at `("\x12\x1b[200~b\nc\x1b[201~", "`b c'")`. Seen text:

    ...$ echo b c\r\u{1b}[10C\r\nb c\r\n^R\r\n^[[200~b\r\nc^[[201~$ \r\u{1b}[2C\r\u{1b}[K$ b\r\nc\r\u{1b}[1C

So Ctrl-R and the paste reached the tty while `echo b c` still ran, in canonical mode (`^R` is the tty's echo).
The step before waits for `"b c\r\n$ "`, but the keys were still sent too early. Find out how: does `type_` or
`Pty::expect` match text that came before (for example the line the editor draws while you type), does the match
skip ahead in the buffer, or does psh print `$ ` before it puts the tty back in raw mode?

## Design

1. Reproduce: loop the test under load on dev-01 (50 runs with a parallel `cargo build --release` or busy loops),
   through `~/.config/herdr-core/sigclear setsid -w`.
2. If the test is the cause: change only this test (or `type_`/`Pty` if the bug is there, and say why). A step
   that types after a command waits for something the editor writes only when it reads keys again in raw mode
   (for example `\x1b[?2004h`, which it writes when it starts to read a line). Keep each row's meaning.
3. If psh is the cause (it draws the prompt before raw mode is on): fix the editor so raw mode comes first, and say
   so. That is a real bug a user can hit (keys typed early get the tty's echo).
4. Do not change other tests.

Budget: about 30 lines.

## Your role: one worker on dev-01

One worker, in the `tdm` space `paste-flake-2` on dev-01, branch `paste-flake-2`. Start no other agents. Commit and
push the branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your
report to `~/reports/build-paste-flake-2.md`, then stop. Ask questions for the user in this terminal, one at a
time. Git: a fix to an earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them
with `GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge
main into the branch. Make file edits with the Edit or Write tool, not shell heredocs. Run long checks as
`cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line.

## Constraints

- No new crate, no flake input, no CI change. Do not edit AGENTS.md, docs/progress.md, docs/roadmap.md or `.github/`.
- Before you report: `make quick`, `cargo nextest run -p psh --test interactive`, clippy `-D warnings`, the 50-run
  loop under load, and `make mutants` (zero missed) if a source file changed.
- If a check fails twice, stop and ask the user in this terminal.

## Done when

- 50 runs in a row pass under load on dev-01 (load named); the report names the cause with one seen text; the
  branch is pushed.
