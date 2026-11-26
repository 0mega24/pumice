# 0060: M4 K3c, bash-completion 2.16 loads unmodified and completes

bd: psh-cz5.3.6

## Goal

`. bash_completion` of bash-completion 2.16 (tag 2.16.0) runs in an interactive psh with no change to the file and no error, and a Tab
completes through it. This is the last slice of M4 (0019).

## Facts (the orchestrator, on `main` 06419e5)

- `psh -n bash_completion` passes. `. bash_completion` stops at once: `eval -- compat_files=()` gives a syntax error. `eval` does not
  take `--` (bash does; dash does not).
- With `eval --` removed in a copy, the file loads: 121 `complete` specs, status 0. Then the errors are `declare -F` and `type -P`.
- Not in psh: `declare -F`, `type -p`, `type -P`, `type -t`, `mapfile`/`readarray`, `bind`. The file uses `bind -v` (line 168),
  `mapfile -t` (2937 and in `completions/`), `declare -F -- name` (654, 3391), `type -P -- cmd` (2296, 3267), `type -p` (2297).

## Design

1. `eval --`: outside posix mode, a first `--` operand is skipped (bash). Posix mode: as now.
2. `declare -F`: with no name, `declare -f name` lines only (`declare -f f`), sorted as bash sorts them; with names, the name of each
   function that exists, status 1 when one does not. `declare -f` (with bodies) is not in scope if psh does not have it: say so.
3. `type -t` (`alias`, `keyword`, `function`, `builtin`, `file`, nothing for a name that is not found), `type -p` (the path only when
   `type` would say file), `type -P` (search `PATH` also for a builtin or function name). Use the `lookup` of search.rs; `-a` works with
   them as in bash. Not in posix mode.
4. `mapfile`/`readarray [-t] [-n count] [-s count] [-d delim] [-u fd] [array]` (default `MAPFILE`), from standard input. The array is
   new each time. `-C`/`-c`/`-O`: not in scope; an error that says so. It runs in the shell, so `mapfile -t a < file` sets `a`.
5. `bind`: only `bind -v` and `bind -V`, which list the readline variables that bash-completion reads (`completion-ignore-case`,
   `show-all-if-ambiguous`, `mark-symlinked-directories`, `match-hidden-files`, ...) as `set name off` with the value of psh where psh has
   one. Other forms: an error that names the form. Choose the list from the file (rg `_comp_readline_variable_on`) and the completion code
   of psh-editor; name it in the report.
6. Corpus: a flake input `bash-completion-src` (`github:scop/bash-completion/2.16.0`, `flake = false`) and `PUMICE_BASH_COMPLETION` in
   `corpus`, as `nvm-src` is. Use `nix flake lock --update-input`; quote the command. Suite cases in `tests/compat/bash-completion/`
   (expected output from bash 5.3, as the other compat cases): the file loads with no output and status 0; `complete -p` gives the same
   number of specs as bash; a call of a loaded completion through `compgen -F` or the completion path that psh uses gives the same
   words as bash for: `cd` with two folders, `ls --col`, a long option of `grep`.
7. One pty row in `crates/psh/tests/interactive.rs` (the `completion_rows` table): a psh that sources the file, `ls --col<Tab>` gives
   `--color`. If the file needs a part that this brief does not name, stop and say which, with the line of the file.

Red first, in one commit with rows only, with each failure quoted in the report. Compare with `bash` 5.3 (`/run/current-system/sw/bin/bash`
on dev-02).

Not in K3c: `lastpipe` and `shopt -o` (psh-jtr), `compopt` outside a completion function, `complete -D` behavior, `BASH_VERSINFO`.
If a case needs one of them, say so in the report; do not add it.

Budget: 230 source lines net, 50 Rust test lines net (suite cases do not count; builtin/test.rs is source). Over it: stop and ask with the
numbers from `git diff --numstat origin/main -- crates`.

## Files to read

- AGENTS.md; docs/review.md; spec/decisions/0008, 0019, 0028, 0034, 0037; docs/briefs/0056-m4-compat.md, 0059-m4-bashvars.md
- `crates/psh/src/builtin.rs` (`eval`), `builtin/{declare.rs,search.rs,compgen.rs,read.rs}`, `exec.rs`, `array.rs`; `flake.nix`
  (`corpus`); `tests/compat/`; `crates/psh/tests/interactive.rs` (`completion_rows`)
- `$PUMICE_BASH_COMPLETION/bash_completion` after the flake input is in

## Your role: one worker on dev-02

One worker, in the `tdm` space `m4-bashcomp` on dev-02, branch `m4-bashcomp`. Start no other agents. Commit and
push the branch at each green step; never push `main`. Do not run `bd sync` or write bd. Write your report to
`~/reports/build-m4-bashcomp.md`, then stop. A question for the user goes in this terminal. No other worker runs. Do not
merge `main` unless the orchestrator asks. If `git commit` or `git push` is denied, say so in the report and leave the work staged.

## Constraints

- Copy the repo patterns and search (`rg`) before you add a helper. No helper for one caller. Keep the code small.
- No new crate. The one flake input above is the only lock change, through `nix flake lock`. No `pub` beyond `pub(crate)`. `#[expect]`
  with a reason, never `#[allow]`.
- Valid POSIX scripts must not change (0008, 0034): `make posix` stays yash-m1 4009/4009, smoosh target
  153/153 and 5/5, own all. L2, L3 and compat counts do not go down.
- Zero missed mutants in the critical modules (0028).
- Never print the environment or a secret: no `env`, `printenv`, `export -p`, `declare -x` or `set` without a filter. Comparison
  scripts run with `env -i PATH="$PATH" HOME=/nonexistent`. Never use `pkill -f`.
- Scratch folders: make them with `mktemp -d` and remove them by that path; never a fixed name in `/tmp`.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `m4-bashcomp`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; the branch is pushed. Wait for the lock only; no load gate, never plain `flock`.
- `make posix`, `make l2`, `make l3` and `make compat` once at the end, with counts before and after in the report.
- A recording (docs/review.md): `docs/evidence/m4-bashcomp.tape` with the settings of `m4-bashvars.tape`, then
  `docs/evidence/record.sh m4-bashcomp`: psh sources the file from the corpus, `complete -p | wc -l`, Tab on `ls --col`, Tab on `cd` in a
  `mktemp -d` folder with two subfolders, `type -t cd`, and one error (`bind -x ...`). Read the last part of the transcript and the last frame yourself.
- The checklist line (docs/v1-checklist.md) names the proof.
- The report gives red and green per step, differences from bash, net source and test lines.
