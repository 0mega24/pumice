# 0055: M4 K1, bash completion (`complete`, `compgen`) in the menu

bd: psh-cz5.3.1

## Goal

The completion of bash: `complete` and `compgen` (`-F -W -C -A`, the `-o` subset that bash-completion uses),
`COMP_WORDS`, `COMP_CWORD`, `COMP_LINE`, `COMP_POINT`, `COMPREPLY`; the menu calls a bash completion for a command that has no
Lua spec (docs/roadmap.md "M4 slices", 0008 L2, 0019). Proof: a pty test with nvm's real completion, and the L2 file
`builtin-completion`.

## Design

1. One module `crates/psh/src/builtin/compgen.rs`. A `Spec` (function, word list, command, action set, prefix `-P`, suffix `-S`,
   filter `-X`, the `-o` flags) is built by one option parser that `complete` and `compgen` share. `Shell` holds the specs by
   command name (`BTreeMap`) and one default spec (`-D`). A subshell has a copy.
2. Generation is one function `generate(sh, spec, words) -> Vec<Vec<u8>>`, used by `compgen` and by the menu. Its cost is linear in the
   number of candidates; no filter per candidate does more than a prefix test (and one pattern match with `-X`).
   Candidates: `-A` alias, arrayvar, binding?, builtin, command, directory, export, file, function, hostname, job, keyword, running,
   service?, setopt, shopt, stopped, user, variable (and the letter forms `-a -b -c -d -e -f -j -k -s -u -v`); an action of bash that
   has nothing to list in psh (`?`) is accepted and gives none. `helptopic`, `signal` and others of the bash list: accepted, with
   candidates only when a list already exists in psh. Use the lists that exist (`Builtin::ALL`, `OPTS`, `shopt`, functions,
   aliases, `Assist::commands`, `files`): extend one, do not write a second. `-W` is split with `IFS` and expanded as bash does.
   `-F` sets `COMP_WORDS`, `COMP_CWORD`, `COMP_LINE`, `COMP_POINT`, calls the function with command, current word and previous word,
   and takes `COMPREPLY` (array or scalar). `-C` runs the command and takes lines. Inside `compgen -F` the function gets the empty
   line of bash (see the L2 case).
3. `-o`: `default`, `bashdefault`, `filenames`, `nospace`, `noquote`, `nosort`, `dirnames`, `plusdirs`. `compopt -o/+o` changes the
   options of the completion that runs, and is an error outside a completion function.
   `complete -p`, `-r`, `-D`, a list of names, and `complete` alone. `-E` and `-I` are accepted and kept, but the menu does not use them.
   A `-D` function that returns 124 makes the menu look up the spec again once (dynamic loading of bash-completion).
4. The menu: `Assist::arguments`. The order is: Lua spec (also a plugin's and the shipped ones), then bash spec of the command name
   (its base name too), then the `*` spec and `-D`, then files. When a bash spec exists, the files come only as its `-o default`,
   `bashdefault`, `dirnames`, `plusdirs` say (bash: no files without them when there are no matches). The function runs as a Lua
   function of a spec runs now: status, `pending` and `$?` kept, `Flow` through `self.flow`, its stdout is not shown.
   `COMP_WORDS` has the words that `typed` gives, split again at `=` and `:` (they are in `COMP_WORDBREAKS`, which is the default of
   bash); the text of the split word before the last piece is put back before each match, as `skip` does in `complete.lua`.
   A match that does not start with the word is left out (differs from bash; put it in the report).
   `nospace`: does not add a space. `filenames`: a match that is a folder gets `/`. Quote every match as the file matches.
5. Off in posix mode, as `setopt` and `print` (not found). The completion runs only in interactive mode; `complete` and
   `compgen` in scripts are data only, and change nothing else. In restricted mode a completion function has the limits of any function:
   no other rule.
6. Add `nvm-src` to the flake as `github:nvm-sh/nvm/v0.40.1`, `flake = false`, with the env variable `PUMICE_NVM` (as `PUMICE_OILS_TESTS`; 0008, 0019, 0020).
   The pty test sources its `bash_completion` with a fake `nvm` function and a scratch `NVM_DIR`; it is skipped when the variable is
   not set, as the git test is. Never run `nvm.sh` with a network. No other change of `flake.nix`.

Red first, in one commit with rows only, with the failure quoted in the report: the L2 file (`builtin-completion`), rows in
`completion_rows`, and the nvm pty test. Own suite cases only for what those do not cover: posix mode off, `COMPREPLY`
with special characters (spaces, quotes, a newline, a leading `-`), a function that fails, exits, reads stdin, changes `IFS`, or
unsets `COMP_WORDS`; nested completion; a `-W` with `$( )` is run once, as in bash.

Not in K1: programmable completion of `bind`, `extglob` in `-X` (a K2 question: bash-completion sets `shopt -s extglob`; psh gives a
clear error or ignores it as `shopt` does now), `COMP_TYPE` and `COMP_KEY` (set to 9 if a case needs it), `compopt -D -E`, the complete set of
bash-completion (K2). zsh's `compdef`: no.

Budget: 450 source lines net, 100 Rust test lines net. Over it: stop and ask with the numbers from
`git diff --numstat origin/main` (say what could be left out). Count with `git diff --numstat`, not by estimate.

## Files to read

- AGENTS.md; docs/review.md; spec/decisions/0008, 0010, 0019, 0020, 0034; docs/roadmap.md "M4 slices"
- `crates/psh/src/assist.rs` (`arguments`, `complete`, `typed`, `files`, `commands`), `lua.rs` (`complete`, the `"run"` and `"spec"` host
  calls), `complete.lua`, `builtin.rs`, `builtin/dirstack.rs`, `builtin/zsh.rs`, `builtin/shopt.rs`, `builtin/declare.rs`, `array.rs`
- `crates/psh/tests/interactive.rs` (`completion_rows`), `tests/l2/targets.txt`, `tests/l2/skip.txt`, flake.nix (corpus)
- The L2 file: `$PUMICE_OILS_TESTS/builtin-completion.test.sh`; give the file a slice `K1` in `tests/l2/targets.txt`.

## Your role: one worker on dev-02

One worker, in the `tdm` space `m4-complete` on dev-02, branch `m4-complete`. Start no other agents. Commit and
push the branch at each green step; never push `main`. Do not run `bd sync` or write bd: the orchestrator
writes bd. Write your report to `~/reports/build-m4-complete.md`, then stop. A question for the user goes in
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
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile,
  `.config/` or `.github/`. No `make bench`: the orchestrator measures.
- A check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `m4-complete`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; the branch is pushed. Wait for the lock only; no load gate, never plain `flock`. A mutant is caught only by a
  test that is not a known flake (psh-cmt, psh-nwl): if a log names only such a test, say so.
- A recording (docs/review.md): `docs/evidence/m4-complete.tape` with the settings of `m4-options.tape` (`env -u PS1 psh`, `PS1='psh> '`),
  then `docs/evidence/record.sh m4-complete`. It shows nvm's real completion (`nvm u<Tab>`, `nvm alias <Tab>` with a folder of fake
  versions), `complete -W`, `complete -p`, and one error. Look at the frames yourself.
- The raw rate of the new L2 file before and after; `make l2`, `make l3` and `make posix` results are in the report. Delete the K1 line of
  `tests/l2/skip.txt` (`# K1: `compgen`.`) and its case.
- The checklist line (docs/v1-checklist.md) names the proof of this slice.
- The report gives the red and green result per step, differences from the reference shell, and the net
  source and test lines.
