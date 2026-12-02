# 0117: `from columns`: tables from aligned command output (psh-68c.13)

## Goal

In the trial the user wants to "take command output and do table-like stuff with it". `from ssv` splits on two or
more spaces, so the output of `df -h`, `ps -eo pid,comm,rss`, `docker ps`, `lsblk` and `git log --format` gives wrong
columns (single spaces between aligned columns, spaces inside a header such as `Mounted on`). nushell's
`detect columns` reads the header's column positions. Add `from columns`.

## Design

1. **Format** `columns` for `from` (`crates/psh/src/data.rs`, next to `ssv`; one table of formats). The first
   non-empty line is the header. Column starts are the places where a header word begins after a space. A cell is the
   text of a row line from its column start to the next column start, trimmed. Rules that make real output work:
   - A header word made of two words with one space (`Mounted on`) stays one column when the rows have no column break
     there: a column start counts only if, in every row, the character before that place is a space (or the row is
     shorter). Otherwise the two header words merge into one column.
   - Right-aligned numbers (`Size`, `RSS`, `PID`): a cell may start before the header word; take the cut points as the
     position of a space that is a space in the header and in every row, nearest to the header word's start.
   - A last column takes the rest of the line (commands with spaces, `Mounted on` paths).
   - Values get the same type detection as `ssv` (numbers become numbers).
2. **Docs**: the table of `from` formats in `docs/book/src/data.md`, with a real `df -h |> from columns |> where`
   example (output from a scratch run).
3. **Checklist** row in `docs/v1-checklist.md` if the data commands have one; update its proof.

Not in this slice: `--skip N` or header options, the `ls`/`ps` row sources (psh-68c.11), auto-detect without `from`.

Budget: source about 100 lines; tests as one table.

## Tests (red first)

A table test in the module's test file (the pattern of the `ssv` tests), one row per case, with saved real output:
`df -h` (with `Mounted on`), `ps -eo pid,comm,rss` (right-aligned numbers), `git log --format='%h %an %s'`-like text
with spaces in the last column, `lsblk` (tree characters in the first column), a header only, empty input. Each row
gives the expected rows as JSON lines.

## Your role: one worker on dev-01

One worker, in the `tdm` space `from-columns` on dev-01, branch `from-columns`. Start no other agents. Commit and push
the branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-from-columns.md`, then stop. Ask questions for the user in this terminal, one at a time. Git: a fix to
an earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main
into the branch. Make file edits with the Edit or Write tool, not shell heredocs. Quote paths in `rm`
(`rm -f -- "${d:?}"/x`) and put no command substitution in an `rm` line. Run long checks as
`cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line, never for a pattern that a clean run may not print.

## Constraints

- No new crate, no flake input, no CI change. Code behind the `data` feature only; the minimal build has no new code.
- Do not edit AGENTS.md, docs/progress.md, docs/roadmap.md or `.github/`. Do not weaken, skip or delete a test.
- Before you report: `make quick`, `cargo nextest run -p psh --features data` (the data tests),
  `cargo clippy --workspace --all-targets --features psh/data -- -D warnings`, the same clippy without the feature, and
  `make mutants` once (zero missed in the critical modules).
- If you go over the budget, stop and ask the user with the numbers. If a check fails twice, stop and ask the user in
  this terminal.

## Done when

- Each new row was red before the change and is green after; the commands above pass; the branch is pushed.
- The report gives net source and test lines, the red and green output, and real runs of `df -h`, `ps` and `lsblk`
  through `from columns` (output pasted).
