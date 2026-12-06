# 0056: M4 K2, the compat corpus, `&>` and `[ a == b ]`

bd: psh-cz5.3.2

## Goal

nvm (with its bash completion), asdf, sdkman and the conda hook load in psh unmodified and their main commands work offline, as a
suite with pinned flake inputs (0019). bash-completion 2.16 is K3 (psh-cz5.3.3): it needs extglob. The `.zshrc` part of the M4
exit is not yours: the orchestrator does it on the laptop.

Facts (psh of 52a7585, checked by the orchestrator): nvm.sh, sdkman and the conda hook load; asdf.sh 0.15 does not parse
(`${(%):-%x}`, line 36, in a branch that only zsh runs); nvm's `bash_completion` needs `&>` and `[ 4 == 4 ]`.

## Design

1. **`&>word` and `&>>word`** (decision 0035, on this branch): standard output and standard error to the file, as bash and zsh. Default mode
   only: with the parser's `posix` flag (PR 45) `&>` stays `&` and then `>`. It is one `RedirectOp` (or two) in the tree, lossless and with
   incomplete input; the executor performs it as `>word 2>&1` (`>>word 2>&1`), so `noclobber`, the error status and the saved
   descriptors have one source. No IO number before it: `2&>f` reads `2`, then `&>f` (bash: word `2`). `&>&1`, `&>-`: as bash, or an error; put it
   in the report. Find every `match` on `RedirectOp` and `Op` with `rg`: highlighting, `abbr`, completion (the target of a redirection),
   `--agent` policy and restricted mode (0013: a file write must be checked as `>` is), traces, `type` of functions.
2. **`==`** in `test` and `[` is `=` in the default mode; in posix mode it stays the error (user, 2026-11-24). The case `tests/posix/test/string`
   keeps its dash rows: the rows with `==` run after `(set -o posix) 2>&- && set -o posix`, as in `ext/paren-posix`; its recorded `.out`
   must not change. A new `ext/` case has the default mode (`==`, `!=`, 3 and 4 arguments, `-a`, `!`, and parentheses).
3. **An unknown flag** in `${(...)..}` is an error when the expansion runs, not when the file is parsed (zsh code in a branch that psh does not take).
   Today it is a parse error for the whole file. The same for a known flag with a bad argument, if it is simple.
   Highlighting may go on to mark it as an error.
4. **Suite `compat`**: `tests/compat/<project>/<case>.sh` with `.out` and `.status`, run by `tests/posix/run.sh` (a suite as `l3`), by `make compat`,
   and in `crates/psh/tests/posix.rs` (must-pass list, as `l3`) so that the gate and `nix build` run it. Expected output recorded from bash
   by one line in `record.sh` (bash of the dev shell, `bashInteractive` for `complete`, if it is in the shell now; otherwise say so).
   Cases work in a scratch `HOME`, with no network: no `curl`, `wget` or `git` that reaches out (a fake one that prints `network` and exits 1
   is first in `PATH`). A case that needs more than 2 s is a finding: report it, do not raise the limit.
   - nvm: load with `--no-use`; `nvm --version`, `ls`, `alias`, `unalias`, `use`, `current`, `which`, `deactivate` with two fake versions (a folder
     with `bin/node` that is a script), `nvm exec`; the `.nvmrc` lookup. The pty test of K1 sources the unmodified file.
   - sdkman: `sdkman-init.sh` with a scratch `SDKMAN_DIR` (candidates folder by hand); `sdk version`, `current`, `use`, `default`, `home`, `env`, offline mode.
   - conda: `conda.sh` with a fake `conda` program that prints what `conda shell.posix activate` prints (a fixture of the real text);
     `conda activate`, `deactivate`, a nested activate, an error.
   - asdf 0.15: `asdf.sh` from a script (with `ASDF_DIR` set and not set), `asdf shell`, `asdf --version`, `current`, `list` with a fake plugin.
     `bin/asdf` is run by bash: then bash must be in the `PATH`; only `asdf.sh` is psh.
5. Flake inputs, `flake = false`, pinned tags: `asdf-src` `github:asdf-vm/asdf/v0.15.0`, `sdkman-src` `github:sdkman/sdkman-cli/5.19.0`,
   `conda-src` `github:conda/conda/24.11.3`, as `PUMICE_ASDF`, `PUMICE_SDKMAN`, `PUMICE_CONDA` in `corpus` and the two
   `inherit (corpus)` lists. Run `nix flake lock` (never edit `flake.lock` by hand) and quote its output. No other change of
   `flake.nix`, and no new package in the dev shell without a question.

Red first, in one commit with rows and cases only, with the failures quoted in the report: `&>` (parser table in `psh-syntax`, `ext/` case in both
modes), `==`, the unknown flag, the compat cases, the unmodified nvm completion.

A case that fails for a reason other than 1 to 3: find the cause first. A psh bug of at most about 10 lines in this area: fix it, with a row. Larger, or
a new feature (`mapfile`, `printf -v`, `FUNCNAME`, extglob, ...): stop and ask with the list, do not add it.

Budget: 100 source lines net, 60 Rust test lines net (`git diff --numstat origin/main -- crates`); cases and fixtures are data. Over it: stop and ask with
the numbers.

## Files to read

- AGENTS.md; docs/review.md; spec/decisions/0008, 0013, 0019, 0020, 0034, 0035; docs/briefs/0054 and 0055
- `crates/psh-syntax/src/parse/{lexer,simple,param}.rs`, `tree.rs`; `crates/psh/src/redir.rs`, `builtin/test.rs`, `param.rs`, `assist.rs`
- `tests/posix/run.sh`, `record.sh`, `tests/l3/`, `crates/psh/tests/posix.rs`, `crates/psh/tests/interactive.rs` (`nvm_completes_...`), flake.nix, Makefile

## Your role: one worker on dev-02

One worker, in the `tdm` space `m4-compat` on dev-02, branch `m4-compat`. Start no other agents. Commit and
push the branch at each green step; never push `main`. Do not run `bd sync` or write bd: the orchestrator
writes bd. Write your report to `~/reports/build-m4-compat.md`, then stop. A question for the user goes in
this terminal. No other worker runs. Do not merge `main` again unless the orchestrator asks. If `git commit` or `git push` is denied, say so in the report
and leave the work staged.

## Constraints

- Copy the repo patterns and search (`rg`) before you add a helper. B1 (`crates/psh/src/array.rs`,
  `Subscript` in `tree.rs`, `Shell::set_element`) shows the L2 style: every variable write goes through
  `set_element`.
- No new crate. No `pub` beyond `pub(crate)`, except tree types of `psh-syntax` that `psh` needs. `#[expect]`
  with a reason, never `#[allow]`. `unsafe` and `nix` only in `sys.rs` (0006).
- Valid POSIX scripts must not change (0008, 0034): `make posix` stays yash-m1 4009/4009, smoosh target
  153/153 and 5/5, own all. In posix mode each new feature is off: an error at run time (as B1 does for
  arrays) or the POSIX meaning, with one own suite case for the off state.
- `psh-syntax` stays lossless and accepts incomplete input (0009).
- Zero missed mutants in the critical modules (`make mutants`; list in `.cargo/mutants.toml`).
- Never print the environment or a secret to this terminal: no `env`, `printenv`, `export -p`,
  `declare -x` or `set` without a filter. Comparison scripts run with `env -i PATH="$PATH" HOME=/nonexistent`.
- Scratch folders: remove them by a literal path (`rm -rf /home/omega24/tmp/x`), never by a variable.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, spec/decisions (0035 is written),
  `.config/` or `.github/`. No `make bench`: the orchestrator measures.
- A check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `m4-compat`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; the branch is pushed. Wait for the lock only; no load gate, never plain `flock`. A mutant is caught only by a
  test that is not a known flake (psh-cmt, psh-nwl): if a log names only such a test, say so.
- A recording (docs/review.md): `docs/evidence/m4-compat.tape` with the settings of `m4-complete.tape`, then
  `docs/evidence/record.sh m4-compat`: nvm's unmodified completion, `sdk current`, `conda activate` with the fake conda, `&>`, and
  `[ a == b ]` in both modes. Look at the frames yourself.
- `make compat`, `make l2`, `make l3` and `make posix` results are in the report (each suite before and after).
- The checklist lines (docs/v1-checklist.md): the proof of the corpus line (bash-completion: K3).
- The report gives the red and green result per step, differences from the reference shell, and the net
  source and test lines.
