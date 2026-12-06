# 0118: row sources for `|>`: ls, ps, history, env (psh-68c.11)

## Goal

In the trial the user wants nushell-style tables from everyday commands: `ls |> where size > 1000000 |> sort-by
modified`. Today only `open FILE` can start a data pipeline (`data_command` in `crates/psh/src/data.rs`: `open`
before the first `|>`). The user chose the design (2026-12-02): built-in row sources, and a command named `ls` that
feeds `|>` uses the source, while `ls` alone at the prompt stays the user's own `ls` (their function prints with eza).

## Design

1. **Sources.** Before the first `|>`, these names start a data pipeline, as `open` does (same code path, one table of
   source names next to `is_builtin`):
   - `ls [-a] [PATH...]`: one row per entry: `name`, `type` (`file`, `dir`, `link`, `other`), `size` (bytes, a
     number), `modified` (a date the data layer already prints, or Unix seconds if there is no date type: say which in
     the report), `mode` (`rwxr-xr-x` text). `-a` adds names that start with `.`. No PATH: the current folder; a file
     PATH gives its own row. Sorted by name, as `ls`.
   - `ps`: one row per process from `/proc`: `pid`, `ppid`, `name`, `state`, `rss` (bytes), `cpu` (seconds of CPU
     time). Linux only (the targets of psh); on another OS an error.
   - `history`: the rows of psh's history file (the JSON lines that `history.rs` writes): `cmd`, `cwd`, `exit`,
     `when` (from `t`), `ms` (from `dur_ms`). Newest last.
   - `env`: `name`, `value` of the exported variables, sorted by name.
2. **The user's `ls`.** A source name before `|>` wins over an alias or function of the same name (only there): `ls
   |> where ...` uses the source even with the user's `ls` function. Without `|>`, nothing changes. `command ls |>`
   keeps the old meaning (the program's bytes), so a user can still reach it.
3. **Decision record** `spec/decisions/0055-row-sources.md`: the four sources, their columns, rule 2 and `command ls`
   as the way out, and why (0004: `|` stays a byte pipe; this changes only what a source name means before `|>`).
4. **Restricted mode**: `ls` and `history` read only what the policy allows (copy how `open` checks
   `policy::listed`); `ps` and `env`: say in the report what restricted mode should do and do the safe choice (refuse
   in restricted mode) unless a decision says otherwise.
5. **Docs**: a "Sources" part in `docs/book/src/data.md` with a real `ls |> sort-by size -r |> first 3` and a real
   `ps |> sort-by rss -r |> first 5`; the man page if it lists data commands; completion and highlighting know the new
   names (`is_data_command` in `assist.rs` uses the same table).

Not in this slice: `sys`, `du`, human sizes in the table (a table formatter can do it later), `ls -l` options, sources
in the middle of a pipeline, Windows/macOS.

Budget: source about 250 lines; tests as table rows. Behind the `data` feature only.

## Tests (red first)

Rows in the data test table (`crates/psh/tests/data.rs`, `data_rows`): `ls` of a scratch folder with a file, a folder
and a dot file (with and without `-a`) to JSON; `ls FILE`; `ls |> where type == dir`; a user function `ls` plus `ls |>
get name` (the source wins) and `command ls |> from ssv` (the program); `ps |> where pid == $$` gives one row with
the shell's name; `env |> where name == PSHTEST` with an exported test variable; `history` with a scratch history file.

## Your role: one worker on dev-01

One worker, in the `tdm` space `row-sources` on dev-01, branch `row-sources`. Start no other agents. Commit and push
the branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-row-sources.md`, then stop. Ask questions for the user in this terminal, one at a time. Git: a fix to
an earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main
into the branch. Make file edits with the Edit or Write tool, not shell heredocs. Quote paths in `rm`
(`rm -f -- "${d:?}"/x`) and put no command substitution in an `rm` line. Run long checks as
`cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line, never for a pattern that a clean run may not print.
Before you write a function, search for one that does the job (`rg`): the history reader, the policy check, the date
and number types of the data layer, `/proc` readers in `sys.rs`.

## Constraints

- No new crate, no flake input, no CI change. The minimal build (no `data`) has no new code and `ls |>` there gives
  the existing "needs a psh built with data" error.
- Do not edit AGENTS.md, docs/progress.md, docs/roadmap.md or `.github/`. Do not weaken, skip or delete a test; ask
  the user in this terminal before you change an existing one.
- Before you report: `make quick`, `cargo nextest run -p psh --features data`, `cargo nextest run -p psh` (minimal),
  `cargo clippy --workspace --all-targets --features psh/data -- -D warnings` and without the feature, and
  `make mutants` once (zero missed in the critical modules).
- If you go over the budget, stop and ask the user with the numbers. If a check fails twice, stop and ask the user in
  this terminal.

## Done when

- Each new row was red before the change and is green after; the commands above pass; the branch is pushed.
- The report gives net source and test lines, the red and green output, real runs of `ls |> sort-by size -r |> first
  3` and `ps |> sort-by rss -r |> first 5` (as a table on a terminal and as JSON), and the restricted-mode choice.
