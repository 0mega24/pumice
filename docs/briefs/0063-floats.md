# 0063: float arithmetic, `EPOCHREALTIME`, `printf %f` (the user's `timer`)

bd: psh-9bl

## Goal

The `timer` function of the user's `.zshrc` runs unmodified, as spec/decisions/0039-float-arithmetic.md says:

    timer() { local start=$EPOCHREALTIME; "$@"; printf "Runtime: %.6f seconds\n" $(( EPOCHREALTIME - start )); }

## Design

1. `arith.rs`: a value is an integer or a float (an enum, not two passes). The lexer of numbers reads `1.5`, `1.`, `.5`, `2e3`, `1.5e-3`
   outside posix mode. Each operator: integer with integers as now; with a float operand, as zsh 5.9 gives (compare `zsh -fc` for each:
   `+ - * / % **`, comparisons, `!`, `&& ||`, `?:`, unary minus, `++`/`--` on a float variable, assignment ops, bit operators and shifts
   with a float). Division by zero, overflow and errors as zsh. The integer path keeps its speed: measure `bench/bench.sh`'s 10,000-line
   script before and after (hyperfine, interleaved, the gate lock), and stay within 2%.
2. Output of a float: as zsh (`2.5`, `3.`, `0.33333333333333331`, `1e+20` or what zsh gives for large and small values: compare). Where
   the value goes into a variable (`(( x = 1.5 ))`), the text is the same.
3. `EPOCHREALTIME` and `EPOCHSECONDS`: computed on read where `FUNCNAME` is (`Shell::call_items` or the same place), not stored, not in posix
   mode. An assignment has no effect (as 0037).
4. `printf` (`builtin/printf.rs`): `%f %F %e %E %g %G` with flags, width and precision as C's printf (Rust's formatting differs for `%g`
   and `%e`: test against bash and zsh, which agree). An argument that is not a number: the error and status of bash. `%a` not in scope.

Red first, in one commit with rows only, with each failure quoted in the report. Suite cases in `tests/l3/` recorded from zsh (`make posix-record`
records l3 with `zsh -f`) for the arithmetic; `tests/posix/ext/` from bash for `printf`; one case that defines `timer` as above and runs
`timer sleep 0.1` with the output checked by a pattern (`Runtime: 0.1[0-9]* seconds`), not a fixed number. Posix mode: a case that
`$((1.5))` is still an error. Rust table rows in `arith/tests.rs` only for what a suite case cannot show.

Not in scope: `typeset -F`/`-E`, `float` and `integer` builtins, math functions (`sqrt`, `zmodload zsh/mathfunc`), `%a`.

Budget: 230 source lines net, 50 Rust test lines net (suite cases do not count). Over it: stop and ask with the numbers from
`git diff --numstat origin/main -- crates`.

## Files to read

- AGENTS.md; docs/review.md; spec/decisions/0008, 0028, 0034, 0037, 0039; docs/briefs/0059-m4-bashvars.md
- `crates/psh/src/arith.rs` and `arith/tests.rs`, `builtin/printf.rs`, `shell.rs` (`call_items`), `param.rs`; `tests/l3/`, `tests/posix/record.sh`

## Your role: one worker on dev-02

One worker, in the `tdm` space `floats` on dev-02, branch `floats`. Start no other agents. Commit and push the branch at each green
step; never push `main`. Do not run `bd sync` or write bd. Write your report to `~/reports/build-floats.md`, then stop. A question for
the user goes in this terminal. No other worker runs. Do not merge `main` unless the orchestrator asks.

## Constraints

- Copy the repo patterns and search (`rg`) before you add a helper. No helper for one caller. Keep the code small.
- No new crate, no flake input, no lock change. No `pub` beyond `pub(crate)`. `#[expect]` with a reason, never `#[allow]`.
- Valid POSIX scripts must not change: `make posix` stays yash-m1 4009/4009, smoosh target 153/153 and 5/5, own all. L2, L3, compat do not go down.
- Zero missed mutants in the critical modules (0028; `arith.rs` is one).
- Never print the environment or a secret. Comparison scripts run with `env -i PATH="$PATH" HOME=/nonexistent`. Never use `pkill -f`.
- Scratch folders: `d=$(mktemp -d)`, removed with `rm -rf "${d:?}"` (a plain `rm -rf $d` stops at a permission prompt).
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `floats`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; the branch is pushed.
- `make posix`, `make l2`, `make l3`, `make compat` once at the end, counts before and after in the report.
- A recording (docs/review.md): `docs/evidence/floats.tape` with the settings of `lastpipe.tape`: `echo $((10/4)) $((10/4.)) $((1./3))`,
  `printf '%.3f %e %g\n' 2.5 2.5 2.5`, the `timer` function with `timer sleep 0.2`, and one error (`$((1.5))` in `--posix`). Read the
  transcript end and the last frame yourself.
- The checklist line (docs/v1-checklist.md) names the proof.
- The report gives red and green, differences from zsh and bash, the timing before and after, net source and test lines.
