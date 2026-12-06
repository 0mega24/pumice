# 0120: trial batch d: the job line of `&`, and readable times in tables (psh-68c.3)

## Goal

The side-by-side run of bash, zsh, fish, nu and psh showed two weak points of psh in interactive use. Fix both.

1. **`&` is silent.** `sleep 30 &` at the prompt prints nothing; bash and zsh print `[1] 31134`. POSIX (XCU 2.9.3.1,
   2024 edition): when the shell is interactive and the asynchronous list became a background job, it writes the job
   number and the process ID to standard error as `"[%d] %d\n"`.
2. **Times in tables are Unix seconds.** `ls |> where type == dir` shows `modified` as `1796311340`; nu shows `now`
   or a date. The data layer has no date type (decision 0055), and that stays.

## Design

1. In `run_async` (`crates/psh/src/exec.rs`), `jobs::add` returns the job number. When the shell is interactive and
   job control is on (`sh.job_control`), write `[N] PID\n` to standard error after the job is added. Not in a script,
   not in `--agent`, not with `set +m`, not in a subshell. Use the error-writing helper the jobs builtin already uses;
   do not add a second one.
2. In the table renderer (`table_cell` in `crates/psh/src/data.rs`), a whole number in a column named `modified` or
   `when` shows as an age: `now` (under 60 s), `N min ago` (under 1 h), `N h ago` (under 24 h), `N days ago` (under
   30 days), else the date `YYYY-MM-DD` (UTC; no time zone code, no new crate). A time in the future shows as the
   date. One `const` lists the two column names. Only the table changes: `to json`, `to csv`, `to tsv`, `to md`,
   `where` and `sort-by` keep the number. Write the date conversion as one small function (days to civil date);
   search first for one in the repo.
3. Docs: decision 0055 gets one line under the columns (the table shows `modified` and `when` as an age; the value
   stays Unix seconds). The book part on sources says the same in one sentence.

Not in this slice: a date type, time zones, other column names, the continuation prompt, Ctrl-R, flag completion.

Budget: about 60 lines of source; tests as rows.

## Tests (red first)

- Suite or interactive rows: in an interactive psh with job control, `sleep 1 &` writes a line that matches
  `^\[1\] [0-9]+$` to standard error. With `psh -c 'sleep 0 &'` (not interactive), nothing.
- Rows for the age: a table of `{"modified": NOW}` shows `now`, `NOW-120` shows `2 min ago`, `NOW-7200` `2 h ago`,
  `NOW-3*86400` `3 days ago`, `0` shows `1970-01-01`; a column named `size` with the same number stays a number;
  `to json` of the same rows keeps the number. Use the table tests' existing helpers in `crates/psh/src/data/tests.rs`;
  make the clock a parameter of the pure function so the rows do not depend on the real time.

## Your role: one worker on dev-01

One worker, in the `tdm` space `trial-d` on dev-01, branch `trial-d`. Start no other agents. Commit and push the
branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-trial-d.md`, then stop. Ask questions for the user in this terminal, one at a time. Git: a fix to an
earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main
into the branch. Make file edits with the Edit or Write tool, not shell heredocs. Quote paths in `rm`
(`rm -f -- "${d:?}"/x`) and put no command substitution in an `rm` line. Run long checks as
`cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line, never for a pattern that a clean run may not print.
Run tests that start psh in a pty through `~/.config/herdr-core/sigclear setsid -w`. Before you write a function,
search for one that does the job (`rg`).

## Constraints

- No new crate, no flake input, no CI change. The minimal build (no `data` feature) must still build: the age code is
  in the data part only.
- Do not edit AGENTS.md, docs/progress.md, docs/roadmap.md or `.github/`. Do not weaken, skip or delete a test. An
  existing test that expects a silent `&` in an interactive shell: stop and ask the user in this terminal before you
  change it, with the test name and the line.
- Before you report: `make quick`, `cargo nextest run -p psh`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo clippy --workspace --all-targets --no-default-features -- -D warnings`, and `make mutants` once (zero missed
  in the critical modules).
- If you go over the budget, stop and ask the user with the numbers. If a check fails twice, stop and ask the user in
  this terminal.

## Done when

- Each new row was red before the change and is green after; the commands above pass; the branch is pushed.
- The report gives net source and test lines and the red and green output.
