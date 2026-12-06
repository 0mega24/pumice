# 0074: restricted mode refuses the forbidden constructs (M5 R2a)

bd: psh-0tq.1, psh-z9v, psh-a98

## Goal

In restricted mode (R1, `crates/psh/src/policy.rs`), the shell refuses the constructs of spec/decisions/0013 "Rules in every
profile", except the command allowlist and `SSH_ORIGINAL_COMMAND` (R2b). The known-issues line about restricted mode stays until
R2b merges.

## Design

1. One rule: the shell refuses a construct at the point where it would run, not in a scan before the run. So the rule holds
   for code from every source (`-c`, a script, the prompt, a `trap` string that was set before, `PS1`). A refused construct does
   not run. Its command gets status 1, the message `psh: restricted: <what> is not allowed` on standard error (with
   `--json-errors` one JSON line of kind `restricted`, with the position, as `guard.rs` `refuse` does), and the shell continues
   with the next command, as for a command that is not found. Write this choice in 0013 in one sentence.
2. Copy the G1 pattern: `guard.rs` has the hooks `command`, `redirect` and `definition` at the call sites in the executor. Put
   the restricted checks at the same sites (or in the same functions, if that is smaller), not at new ones, where they fit.
   The checks go in `policy.rs` (a critical module).
3. Refused:
   - A function definition (all forms), `alias` with an argument that defines an alias.
   - The builtins `exec`, `eval`, `source`, `.`, `trap` with an action other than `-` or `''`, `fc`, and every other builtin
     that runs a string as code (search `builtin.rs`; list them in the report).
   - `hash -p` (psh-z9v).
   - A subshell `( )`, command substitution `$( )` and backquotes, process substitution `<( )` and `>( )`, `coproc` if psh
     has it.
   - A redirection that opens a file, unless the path is inside the profile's `paths.write` (output, append, read-write) or
     `paths.read` (input). Compare the normalized absolute path after expansion, with symbolic links resolved for the part
     that exists, so `..` and a link do not escape. Duplication and close (`2>&1`, `<&-`) and here-documents stay allowed.
   - `cd` (and `pushd`, `popd` if psh has them) to a folder outside `paths.read`, checked the same way.
   - Any change of `PATH`, `ENV`, `SHELL`, `BASH_ENV`, `IFS` or a name that starts with `LD_`: an assignment (also a prefix
     assignment `PATH=/x cmd`), `export`, `unset`, `local`, `declare`/`typeset`, `read`, `getopts`, `printf -v`, `for`, an
     arithmetic assignment. Put the check where the readonly check is, so every write path passes it once. Also add each other
     variable that names a file or code that psh loads or runs (search for `get_var`/`env` reads; for example `FPATH`,
     `PROMPT_COMMAND`, `CDPATH` is fine), and list them in the report.
   - Start options that write a file or read user code: `--trace FILE` (psh-a98: refuse it at start in restricted mode, with the
     R1 start refusal, before the file is opened) and each other option of this kind in `main.rs` (list them).
4. The `restricted` default for a missing key: a profile without `paths` lists no path, so every file redirection and every `cd`
   are refused.
5. Not in R2a: the command allowlist, `pipes`, `env.keep`/`env.set`, `SSH_ORIGINAL_COMMAND`, syslog (R2b); Landlock (R3a). No
   scan of the program before the run.

## Red first

One commit with rows only, each failure quoted in the report. Extend the table in `crates/psh/tests/restricted.rs` through its
helpers and the test root of R1: one row per refused construct (status, message, that its body did not run: for example a
`touch` of a marker file that must not exist), one row for the JSON line, rows that show the allowed forms still run (`2>&1`, a
here-document, a redirection and a `cd` inside `paths`, an assignment to another variable), a `..` and a symbolic link escape
for a redirection and for `cd`, and `--trace`. Unit rows in `policy/tests.rs` only where the black-box test can not reach.

Then one `feat(restricted)` commit.

Budget: 250 source lines net, 100 Rust test lines net. Over it: stop and ask with the numbers from
`git diff --numstat origin/main -- crates`.

## Files to read

- AGENTS.md; docs/review.md; docs/roadmap.md "M5 slices"; spec/decisions/0002, 0006, 0007, 0013, 0028, 0040, 0041
- `crates/psh/src/policy.rs`, `guard.rs` and its call sites in `exec.rs`, `redir.rs`, `builtin.rs` (the builtin table, `cd`,
  `hash`, `trap`), the readonly check in `shell.rs`, `subst.rs` (command substitution), `main.rs` (`--trace`),
  `crates/psh/tests/restricted.rs`, `crates/psh/tests/common/mod.rs`

## Your role: one worker on dev-02

One worker, in the `tdm` space `restricted-forbidden` on dev-02, branch `restricted-forbidden`. Start no other agents. Commit and
push the branch at each green step; never push `main`. Do not run `bd sync` or write bd. Write your report to
`~/reports/build-restricted-forbidden.md`, then stop. A question for the user goes in this terminal. No other worker runs.

## Constraints

- No new crate, no flake input, no new `nix` feature (a dependency change: ask first). No `pub` beyond `pub(crate)`.
  `#[expect]` with a reason, never `#[allow]`. `unsafe` only in `sys.rs`.
- Zero missed mutants in the critical modules. `make mutants` runs only in its PID-namespace jail (the Makefile does this);
  never run cargo-mutants by hand outside it.
- Plain `psh`, `psh -c`, scripts and `--agent` do not change. `make posix` stays yash-m1 4009/4009 and own all; smoosh, L2, L3,
  compat do not go down.
- Never print the environment or a secret. Never use `sudo`, never write under `/etc`. Never use `pkill -f`.
- Scratch folders through `mktemp -d` only, removed with `rm -rf "${d:?}"`.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- Over the line budget, or a check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `restricted-forbidden`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; the branch is pushed.
- `make posix`, `make l2`, `make l3`, `make compat` once at the end, counts before and after in the report.
- The Proof cell of the checklist line "Restricted: each forbidden action is refused" (the R2a part; R2b adds the allowlist).
- A recording (docs/review.md): `docs/evidence/restricted-forbidden.tape` with the settings of `restricted-policy.tape`, on a
  debug build with the test root: a refused function, a refused `$( )`, a refused `PATH=` change, a `cd` outside `paths.read`.
  Read the transcript end and the last frame yourself.
- The report gives red and green, the lists asked for in Design 3, the differences from this brief (if any), net source and test
  lines.
