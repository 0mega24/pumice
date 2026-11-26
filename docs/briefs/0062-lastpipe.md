# 0062: `lastpipe` and `shopt -o`

bd: psh-jtr

## Goal

`shopt -s lastpipe` runs the last command of a pipeline in the shell, as bash does, and `shopt -o`/`-po` work. Then the block of
bash-completion 2.16 that completes a wrapped command with `complete -C` (`bash_completion` lines 2925-2945: `shopt -po monitor`,
`shopt -s lastpipe`, `$completer ... | mapfile -t suggestions`) works. The user chose real behavior, not a fixed name (2026-11-25).

## Design

1. `lastpipe` moves from the fixed names of `shopt` (0037) to `Options`, off at the start, not in posix mode. Update 0037.
2. In `run_children` (exec.rs): with `lastpipe` on and job control off (bash: `set +m`), the last command runs in the shell with the read end of
   the last pipe as fd 0; fd 0 of the shell is saved before and restored after, also on an error or a `Flow`. Copy how `redir::with_saved`
   saves and restores fds. The status is that of the last command; the other children are waited for as now. The existing `exec_last`
   path stays as it is.
3. `shopt -o [name...]`: the options of `set -o`, in the form of bash (`name<TAB>on`); with `-p` the lines `set -o name` / `set +o name`;
   `-s`/`-u` with `-o` set them. Use the table that `set -o` lists. `-q` works with `-o`.

Red first, in one commit with rows only, with each failure quoted in the report: suite cases in `tests/posix/ext/` recorded with bash 5.3
(`/run/current-system/sw/bin/bash` on dev-02): `echo a b | read x y; echo $x $y` with and without `lastpipe`; `printf '1\n2\n' | mapfile -t a`;
a status (`true | false`), `PIPESTATUS` only if psh has it; `set -m` keeps the old behavior; `exit` in the last command; a `while read` loop
that sets a variable; `shopt -o`, `-po`, `-so`, `-qo`; posix mode off. One compat case in `tests/compat/bash-completion/` for the
`complete -C` path of a wrapped command (for example `sudo` + a command whose spec is `complete -C`), if it can run offline; else say why.

Not in scope: `PIPESTATUS` if psh lacks it (say so), job control with `lastpipe`, other `shopt` names.

Budget: 120 source lines net, 30 Rust test lines net (suite cases do not count). Over it: stop and ask with the numbers from
`git diff --numstat origin/main -- crates`.

## Files to read

- AGENTS.md; docs/review.md; spec/decisions/0008, 0028, 0034, 0037; docs/briefs/0060-m4-bashcomp.md
- `crates/psh/src/exec.rs` (`run_pipeline`, `run_children`), `redir.rs` (`with_saved`), `shell.rs` (`Options`, `OPTS`), `builtin/shopt.rs`,
  `builtin/set.rs` or where `set -o` lists; `tests/compat/bash-completion/`

## Your role: one worker on dev-02

One worker, in the `tdm` space `lastpipe` on dev-02, branch `lastpipe`. Start no other agents. Commit and push the branch at each green
step; never push `main`. Do not run `bd sync` or write bd. Write your report to `~/reports/build-lastpipe.md`, then stop. A question for
the user goes in this terminal. No other worker runs. Do not merge `main` unless the orchestrator asks.

## Constraints

- Copy the repo patterns and search (`rg`) before you add a helper. No helper for one caller. Keep the code small.
- No new crate, no flake input, no lock change. No `pub` beyond `pub(crate)`. `#[expect]` with a reason, never `#[allow]`.
- Valid POSIX scripts must not change: `make posix` stays yash-m1 4009/4009, smoosh target 153/153 and 5/5, own all. L2, L3, compat do not go down.
- Zero missed mutants in the critical modules (0028).
- Never print the environment or a secret. Comparison scripts run with `env -i PATH="$PATH" HOME=/nonexistent`. Never use `pkill -f`.
- Scratch folders through `mktemp -d` only, removed by that path.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `lastpipe`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; the branch is pushed.
- `make posix`, `make l2`, `make l3`, `make compat` once at the end, counts before and after in the report.
- A recording (docs/review.md): `docs/evidence/lastpipe.tape` with the settings of `m4-bashcomp.tape` (a `mktemp -d` folder): `echo a b | read x y`
  without and with `lastpipe`, `mapfile`, `shopt -po lastpipe`, and one error. Read the transcript end and the last frame yourself.
- The report gives red and green, differences from bash, net source and test lines.
