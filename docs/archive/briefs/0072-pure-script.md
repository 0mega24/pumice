# 0072: a script without `#!` keeps `--pure` and `--agent` (psh-j9t)

bd: psh-j9t

## Goal

Fix a broken contract (AGENTS.md, spec/decisions/0003, 0012): under `--agent` or `--pure`, a script without `#!` reads `~/.pshrc`.
Repro: `~/.pshrc` with `echo rc`, an executable file `s` with `echo hi`; `psh --agent -c ./s` and `psh --pure -c ./s` print `rc`
and `hi`. Expected: only `hi`. Plain `psh -c ./s` keeps its behavior (it reads `.pshrc`, which stops at its guard).

## Design

`exec.rs` `run_as_script` makes a new `Shell` with default options. `Program` already carries `restricted` for R1 (exec.rs, near
line 1300). Carry the `pure` option of the calling shell the same way (`--agent` sets `pure`), and set the new shell's `pure` from
it (`restricted` also sets it, as now). No other option changes: a script without `#!` still starts with default options.

## Red first

One row in an existing table (`crates/psh/tests/cli.rs` `startup_variables`, or the table that has the `.pshrc` rows; `rg pshrc
crates/psh/tests`): `--agent`, `--pure`, and plain, each with `HOME` a temp folder that has a `.pshrc`. Commit the row, quote the
failure, then one `fix(exec)` commit.

Budget: 10 source lines net, 15 Rust test lines net.

## Your role: one worker on dev-02

One worker, in the `tdm` space `pure-script` on dev-02, branch `pure-script`. Start no other agents. Commit and push the branch at
each green step; never push `main`. Do not run `bd sync` or write bd. Write your report to `~/reports/build-pure-script.md`, then
stop. A question for the user goes in this terminal.

## Constraints

- AGENTS.md rules. No new crate, helper or option. `make posix`, l2, l3, compat do not go down.
- Never print the environment or a secret. Never use `pkill -f`. Scratch folders through `mktemp -d`, removed with `rm -rf "${d:?}"`.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.

## Done when

- `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass once on the branch; the branch is pushed. `PSH_POSIX_SUITES=own make posix` and `make compat` once.
- The report gives red and green and net lines.
