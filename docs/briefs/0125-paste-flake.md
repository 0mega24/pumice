# 0125: the flaky test `a_paste_waits_for_enter` (psh-68c.21)

## Goal

`a_paste_waits_for_enter` (`crates/psh/tests/interactive.rs`, added by PR 127) fails 8 of 20 runs on `main` on dev-02
and failed in CI (run 47150165577, first row: no `"\x1b[?2004lone\r\ntwo\r\n"`). Make it pass every time, by a
fix of the cause. The user agreed that this test may change if the cause is the timing of the test.

## What the orchestrator found (check it)

A failing run of the Ctrl-R row saw `...echo a\r\u{1b}[8C\r\n^R\r\n^[[200~b\r\nc^[[201~a\r\n$ ...$ b\r\nc`. The
test sent the keys of a later step while `echo a` still ran: the terminal was in canonical mode, the line discipline
took Ctrl-R as VREPRINT (`^R`) and echoed the paste bytes, and the paste then went into the plain line, not the search.
So `type_` sends keys before psh is back at its prompt: `expect` matched text that came before the prompt. The first
row may fail for a related reason (something between `\x1b[?2004l` and the output, or a step that does not wait).

## Design

1. Find the cause of each failing row (run the test in a loop, 50 runs, and look at the `seen` text of each failure).
2. If the cause is the test (a step sends keys before the editor reads them): change only this test. Each step that
   types after a command waits for the prompt the editor draws again (for example the next `$ ` after the output, or
   `\x1b[?2004h`, which the editor writes when it starts to read a line); do not assume that nothing comes between
   `\x1b[?2004l` and the output of the command. Keep each row's meaning: a paste waits for Enter; a pasted stack trace
   gives no syntax error before Enter; Ctrl-R with a paste searches `b c`; the editor turns paste off before a command.
3. If the cause is the editor (a paste lost or out of order while the editor reads keys): fix the editor, and say so.
4. Do not change other tests or the `Pty` helper unless the cause is there; then say why.

Budget: about 30 lines.

## Proof

- 50 runs in a row pass on dev-02 under a loop:
  `for i in $(seq 50); do cargo nextest run -p psh --test interactive a_paste_waits_for_enter || break; done`.
- The report gives the cause in two or three sentences, with one `seen` text of a failure before the fix.

## Your role: one worker on dev-02

One worker, in the `tdm` space `paste-flake` on dev-02, branch `paste-flake`. Start no other agents. Commit and push
the branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-paste-flake.md`, then stop. Ask questions for the user in this terminal, one at a time. Git: a fix to
an earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main
into the branch. Make file edits with the Edit or Write tool, not shell heredocs. Run long checks as
`cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line. Run tests that start psh in a pty through
`~/.config/herdr-core/sigclear setsid -w`.

## Constraints

- No new crate, no flake input, no CI change. Do not edit AGENTS.md, docs/progress.md, docs/roadmap.md or `.github/`.
- Before you report: `make quick`, `cargo nextest run -p psh --test interactive`, `cargo clippy --workspace
  --all-targets -- -D warnings`, and the 50-run loop above.
- If a check fails twice, stop and ask the user in this terminal.

## Done when

- The 50-run loop passes; the commands above pass; the branch is pushed; the report names the cause.
