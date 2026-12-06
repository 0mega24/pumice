# 0065: zsh follow-ups of Z2

bd: psh-cz5.2.4

## Goal

Close the six differences from zsh 5.9 that the review of PR 37 (Z2, brief 0052) found and deferred. The task title names them; the
PR gives no inputs, so item 0 is to find them.

## Items

0. For each item below, first write the shell input that shows the difference, and run it with `zsh -f` and with psh
   (`env -i PATH="$PATH" HOME=/nonexistent LANG=C.UTF-8`). An item that gives the same output in both is done: write the input and
   the output in the report, and add no code for it.
1. Non-ASCII `U` and `L`: `x=éa; print -r -- ${(U)x} ${(L)${(U)x}}` gives `ÉA éa` in zsh with a UTF-8 locale. psh changes ASCII only
   (param.rs, `ParamFlag::Upper`/`Lower`, and the `(C)` path near line 486). For a value that is valid UTF-8, map the case of each
   character; leave a value that is not UTF-8 as it is now. psh reads no locale: say in the report what zsh does in the C locale.
2. The zsh names of the other options: `setopt`/`unsetopt` know only the rows of `ZSH` in builtin/zsh.rs. Add the zsh names of the
   other `set -o` options that psh has (for example `monitor`, `hashcmds` for `hashall`, `log`/`nolog` if psh has it; check
   `Options` and the `set -o` table). Do not accept a name that psh has no behavior for.
3. `print` escapes `\u`, `\U`, `\M-` and `\C-` (zsh `print` without `-r`). `builtin/zsh.rs` uses `printf::unescape` with a `Style`:
   add the escapes to the zsh style only, not to `printf` or `echo`.
4. `%d` and `%/` in `print -P` and the prompt: they must give `$PWD` as it is when the escape runs (promptfmt.rs `expand`). Reproduce
   first (item 0): for example `cd /tmp; PWD=/x; print -P %d`, and a `cd` inside `$(...)` in a prompt.
5. The odd forms of `%F{...}` and `%K{...}`: a number (`%F{123}`), `%F{default}`, a numeric argument before the letter (`%1F`), and a
   name zsh does not know. Match the bytes that zsh writes (`print -P ... | od -c`).
6. Terminal capabilities: zsh asks terminfo for some escapes. Only an item that needs no new dependency and no terminfo file is in
   scope; for the rest write the input and the zsh output in the report and stop that item.

## Red first

One commit with rows only, each failure quoted in the report: L3 cases in `tests/l3/` recorded with `zsh -f` (as the Z2 cases are; see
how `tests/l3/` records), and Rust table rows only where a suite case cannot show the bytes. Then one commit per item, so one revert
removes one item.

Not in scope: terminfo, a locale model, other `print` options, other parameter flags, psh-z06.

Budget: 150 source lines net, 40 Rust test lines net (suite cases do not count). Over it: stop and ask with the numbers from
`git diff --numstat origin/main -- crates`.

## Files to read

- AGENTS.md; docs/review.md; spec/decisions/0006, 0008, 0028; docs/briefs/0052 (Z2)
- `crates/psh/src/builtin/zsh.rs`, `builtin/printf.rs` (`unescape`, `Style`), `promptfmt.rs`, `param.rs` (flags), `shell.rs` (`Options`,
  the `set -o` table), `tests/l3/`

## Your role: one worker on dev-02

One worker, in the `tdm` space `zsh-follow-ups` on dev-02, branch `zsh-follow-ups`. Start no other agents. Commit and push the branch at
each green step; never push `main`. Do not run `bd sync` or write bd. Write your report to `~/reports/build-zsh-follow-ups.md`, then
stop. A question for the user goes in this terminal. No other worker runs. Do not merge `main` unless the orchestrator asks.

## Constraints

- Copy the repo patterns and search (`rg`) before you add a helper. No helper for one caller. Keep the code small.
- No new crate, no flake input, no lock change. No `pub` beyond `pub(crate)`. `#[expect]` with a reason, never `#[allow]`.
- Posix mode does not change: every item is off in posix mode, as Z2 is. `make posix` stays yash-m1 4009/4009, smoosh target 153/153
  and 5/5, own all. L2, L3, compat do not go down.
- Zero missed mutants in the critical modules (0028).
- Never print the environment or a secret. Comparison scripts run with `env -i PATH="$PATH" HOME=/nonexistent`. Never use `pkill -f`.
- Scratch folders through `mktemp -d` only, removed with `rm -rf "${d:?}"`.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `zsh-follow-ups`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; the branch is pushed.
- `make posix`, `make l2`, `make l3`, `make compat` once at the end, counts before and after in the report.
- No recording. The report gives, per item: the input, zsh and psh output before and after (or "same, no code"), net source and test
  lines, and the differences from zsh that stay.
