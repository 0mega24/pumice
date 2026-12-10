# 0161: Cookbook chapter (docs-cookbook)

## Goal

A "Cookbook" chapter of short, complete recipes for real tasks. Fill the stub that `docs-style` made. Each recipe:
the task in one line, the code, the output, and two or three lines on why it works with links to the chapter or
reference page. About 12 recipes:

- A zsh-like interactive setup in `config.lua` (prompt, history, abbreviations, keys).
- A git-aware prompt; starship or oh-my-posh instead.
- fzf and zoxide: history search, file pick, folder jump.
- Move from zsh: what to copy from a `.zshrc`, what to change (generic example, not a real person's file).
- JSON from a web API or a file through `|>`: filter, select, sort, to CSV.
- CSV report with `sql` (group by, count, sum).
- Find large files and old processes with `ls`/`ps` and `|>`.
- A POSIX script that runs the same in `dash` and `psh`; bash arrays and `[[ ]]` when you need them.
- An agent script: `--agent` with `--timeout`, `--max-output`, JSON errors and `--trace`.
- A restricted profile that lets a tool read one folder and nothing else.
- Write a small plugin and load it.
- Control a running shell with `psh --ctl` (reload config from an editor hook).

## Constraints

- Each recipe must work with `psh` at this commit (the `-full` build for `|>`); run each one and paste the real
  output. Use neutral sample data, never real user data. Network recipes use a local file as the data.
- Public tone, lively. Code-block lines at 80 columns or less. No emoji.
- Do not edit `docs/book/src/reference/*`, `crates/` or other chapters (only links to them).

Budget: about 600 lines of docs.

## Your role

One worker on dev-02, topic `docs-cookbook`. The rules for every worker: [`_worker.md`](_worker.md). Gate:
docs-only, `make quick` and `make book` with no warning. No `make check` and no `nix build`.

## Done when

- About 12 recipes, each run by hand with its real output; the gate passes; the branch is pushed.
