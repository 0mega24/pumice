# 0047: M4 B0, the L2 and L3 suites and `--posix`

bd: psh-cz5.1.1

## Goal

Give every M4 slice its suite before any L2 or L3 feature exists (decision 0008, roadmap "M4 slices"):

1. L2: the bash parts of the Oils spec tests, run against psh, with a pass rate per slice and a
   must-pass list that `make test` gates.
2. L3: own zsh cases in the own-suite format, recorded from zsh, run and gated the same way.
3. `--posix` (and `set -o posix`, and psh run as `sh`): the switch that later slices read to turn
   off L2, L3 and `|>`.
4. Decision record 0034: brace expansion and `**`.

## Design

1. Flake: one new input `oils-src`, pinned to the newest Oils release tag, `flake = false`. Its `spec/`
   folder goes in the `corpus` set as `PUMICE_OILS_TESTS`, next to `PUMICE_YASH_TESTS` (so the
   `.#psh` package check and the dev shell both have it). `pkgs.zsh` goes in the dev shell only (it
   records L3; the package build does not need it). 0008 already decides that the L2 suite is a flake
   input: no new record for the input.
2. One parser of the Oils case format, in awk: `tests/l2/split.awk` turns one Oils `*.test.sh` file
   into own-suite cases (`NAME.sh`, `NAME.out`, `NAME.status`) in a folder that the caller gives.
   Expected result: the `OK bash` block of a case when it has one, else the default block. A case with
   `N-I bash` or `BUG bash` is not written (not counted). Cases use `$SH` for the shell under test:
   set it to psh. Name each case `FILE/NNN` (its index in the file), so names stay stable.
3. `tests/l2/targets.txt`: one line per Oils file, `SLICE FILE` (slices B1, B2, B3, Z3 as in the
   roadmap). Read `spec/` and choose the files that test the 0008 L2 list; put a file that tests
   two slices under the slice that most of its cases need. `tests/l2/skip.txt` as `tests/posix/skip.txt`.
4. `tests/posix/run.sh` gets two suites: `l2` (split the target files, then run the cases as it runs
   the own cases; print one pass rate per slice) and `l3` (`tests/l3/`, own format). The default
   `PSH_POSIX_SUITES` does not change. `make l2` and `make l3` are `PSH_POSIX_SUITES=l2|l3` runs of
   `make posix` (two new Makefile targets, nothing else in the Makefile).
5. `tests/posix/record.sh` takes the L3 folder too and records it from `zsh -f` (zsh arrays start at 1
   and psh arrays at 0 (0008): an L3 case must not index an array). One seed case,
   `tests/l3/print/echo` (`echo hi`), proves the path. Z1 to Z3 add the real cases.
6. `crates/psh/tests/posix.rs`: the must-pass test becomes a table with one row per suite: own
   (`tests/posix/must-pass.txt`), l2 (`tests/l2/must-pass.txt`, cases split into a `TempDir` by
   `split.awk`) and l3 (`tests/l3/must-pass.txt`). Same `run_case`, no copied body. The l2 list holds
   the cases that psh passes now (POSIX-only cases in those files); `make l2` can write it.
7. `--posix`: one field in `sh.options` (next to `pure`), set by `--posix`, by `set -o posix` /
   `set +o posix`, and at startup when the base name of argv0 is `sh`. `set -o` lists it. Nothing reads
   it yet; B3 and Z1 do. No `|>` exists yet (M5).
8. 0034 (`spec/decisions/0034-brace-and-globstar.md`, the 0008 format): brace expansion and `**` are on
   by default, as in bash and zsh, though they change the result of some valid POSIX scripts
   (`echo {a,b}`). `--posix`, `set -o posix` and argv0 `sh` turn them off. The POSIX suites keep
   running psh in its default mode (it is the daily shell); a case that fails only because of brace
   expansion or `**` goes in `tests/posix/skip.txt` with the reason "0034", and must pass with
   `--posix`. Update the 0008 rule text with a pointer to 0034.

## Files to read

- AGENTS.md, spec/decisions/0008, 0019, 0020, 0006, 0028; docs/roadmap.md "M4 slices"
- `flake.nix` (inputs, `corpus`, `mkDevShell`), `Makefile` (`posix`), `tests/posix/run.sh`,
  `tests/posix/record.sh`, `tests/posix/skip.txt`, `crates/psh/tests/posix.rs`
- `crates/psh/src/main.rs` (`parse_options`), the `set -o` code (search for `pipefail`)
- Oils: `spec/*.test.sh` in `$PUMICE_OILS_TESTS` and its format doc `doc/spec-tests` (or the
  header of `test/sh_spec.py`)

## Plan

Red first: commit the new rows alone, run them, quote their failure in the report; then the code.
Rows: `psh --posix -c 'set -o'` shows `posix on`; `psh -c 'set -o posix; set -o'` the same; a link
named `sh` to psh shows `posix on`; the l2 table row with one known-good case; the l3 seed row.

Budget: 30 net Rust source lines; 60 test lines; 150 lines of awk and sh; 40 lines of 0034.
Report the first `make l2` pass rate per slice and the `make l3` result.

## Your role: one worker on dev-02

One worker, in the `tdm` space `m4-suites` on dev-02, branch `m4-suites`. Start no other agents. Commit
and push the branch at each green step; never push `main`. Do not run `bd sync` or write bd: the
orchestrator writes bd. Write your report to `~/reports/build-m4-suites.md`, then stop. A question for
the user goes in this terminal. No other worker runs now; before you report, `git merge origin/main`
if `main` moved, and resolve conflicts by keeping both sides. If `git commit` or `git push` is denied,
say so in the report and leave the work staged.

## Constraints

- Copy the patterns of `tests/posix/` (dash scripts, `set -u`, the `mktemp -d` work folder and its
  trap) and of `crates/psh/tests/posix.rs` (one table, `run_case`). One Oils parser only (`split.awk`).
- Script behavior is suite data, not Rust code. No new crate. The only new nix packages: the
  `oils-src` input and `pkgs.zsh` in the dev shell.
- Do not change the default suites, the result of `make posix`, or any POSIX behavior.
- Scratch folders: remove them by a literal path (`rm -rf /home/omega24/tmp/x`), never by a variable.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, `.config/` or `.github/`. `flake.nix`
  and the `Makefile` only as the Design says.
- A check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `m4-suites`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed.
- `make l2` prints a pass rate per slice; `make l3` passes the seed case; `make posix` gives the same
  result as on `main`.
- The report gives the red and green result per row, the first `make l2` rates, and the net source,
  test and script lines.
