# 0135: split the four slow interactive tables (psh-cmh)

## Goal

At load 76-91 on dev-01 (16 cores), `integration_rows`, `plugin_git_rows`, `completion_rows` and `lua_rows`
(`crates/psh/tests/interactive.rs`) reach the nextest limit of 20 s (`.config/nextest.toml`). The user chose to split
them so that each test stays far under the limit; the limit stays as it is.

## Design

Each of these tests runs a const table through a shared runner (for example `const LUA_ROWS` and
`run_lua_row`, `run_lua_rows(COMPLETION_ROWS)`). Split each table by topic into a few smaller const tables, each
with its own one-line `#[test]` that calls the same runner. Rows move unchanged: same keys, same expected text, same
order inside a topic. Name each new test for its topic (what a user sees), as the other tests in the file are
named.

- Aim: no new test above about 5 s on a quiet dev-01 (measure with `cargo nextest run -p psh --test interactive`,
  which prints the time of each test). A table already under that stays as it is; say so.
- No new runner, helper or macro. No row deleted, no expected text changed.
- If a row depends on a row before it in the same table (state that carries over), it stays in the same table.

Budget: about 60 changed lines (most are moved lines; count net).

## Your role: one worker on dev-01

One worker, in the `tdm` space `split-tables` on dev-01, branch `split-tables`. Start no other agents. Commit and
push the branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your
report to `~/reports/build-split-tables.md`, then stop. Ask questions for the user in this terminal, one at a time.
Git: a fix to an earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main
into the branch. Make file edits with the Edit or Write tool, not shell heredocs. Run long checks as
`cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line. Run tests that start psh in a pty through
`~/.config/herdr-core/sigclear setsid -w`.

## Constraints

- No new crate, no flake input, no CI change. Do not edit AGENTS.md, docs/progress.md, docs/roadmap.md or `.github/`.
- Do not change `.config/nextest.toml`.
- Before you report: `make quick`, `cargo nextest run -p psh --test interactive` (quiet host, the time of each new
  test in the report), clippy `-D warnings`, and one run of the same command under load (16 busy loops) with no
  test over 20 s.

## Done when

- The four tests are split (or one is left with the reason); each new test is under about 5 s on a quiet host; the
  loaded run passes; the branch is pushed; the report gives the test times before and after and net lines.
