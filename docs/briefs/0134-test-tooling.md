# 0134: POSIX test tooling and test hygiene (Pumice Lean Plan T5-T7)

## Goal

Recorded expected output, run cases and Rust tests use the same conditions, and no test reads the user's real
startup files. An Opus read-only check (2026-12-06) found the items below; the orchestrator confirmed the
`record.sh` and `run.sh` lines. The user asked for this work; the merge needs their word.

## Work, in this order, one commit each

1. `tests/posix/record.sh`:
   - It loops over `"$here"/*/*.sh`, which includes `ext/` (about 97 bash and psh cases), and records them from
     dash. `ext/cmdsubst-fifo.out` holds bash output that dash cannot give, so `make posix-record` would
     overwrite good files. Skip `ext/` (its expected files are written by hand or from bash; check how
     `run.sh` treats `ext/` and keep the two the same).
   - Export `SH=$shell`, and make the `sh` link to dash (line 44) before the first loop: 7 case files use
     `"$SH"` (for example `trap/action-names.sh`) or call `sh`.
   - Use the `limit` helper (`limit.c`) with `env --default-signal=INT,QUIT`, as `own-one.sh` does, not
     coreutils `timeout 10`: the header of `limit.c` says why (timeout resets ignored signals and changes the
     process group).
   - Proof: run `make posix-record` and show `git diff --stat tests/`. Expected: no change, or only changes you
     explain (a file that was recorded wrong before). Do not commit a changed `.out` file without the reason.
2. `crates/psh/tests/posix.rs:27` runs cases with `timeout -s KILL`, no default signals and no `HOME`. Run them
   with the same limit rule as `own-one.sh` (one rule), and set `HOME` to the scratch folder.
3. Tests that start psh without `HOME` read the real `~/.pshrc` (and `config.lua` with `-i`): `exec.rs` (about
   lines 130, 146, 149, 160, 171), `redirect.rs` (86, 100), `cli.rs` (117). Give each a `HOME` that has no startup
   file, through the existing helpers in `crates/psh/tests/common/` (extend one if it needs it; no new helper for
   one caller).
4. `tests/posix/run.sh` (about line 150) runs each failing smoosh case once more and hides a flaky pass. When the
   second run passes, print `flaky: smoosh <name>` to stderr (keep the pass).
5. Small test cleanups: `exec.rs:183-199` copies `common::run_stdin`: use it. `crates/psh/src/field/tests.rs:19-39`:
   three tests with one body become one table. Move `redirect.rs:83-92` (`a_new_file_has_mode_0666_minus_the_umask`)
   to an own POSIX suite case (case, expected output, recorded from dash with the fixed `record.sh`).

Budget: about 120 changed lines. Over it: stop and say why.

## Your role: one worker on dev-02

One worker, in the `tdm` space `test-tooling` on dev-02, branch `test-tooling`. Start no other agents. Commit and
push the branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your
report to `~/reports/build-test-tooling.md`, then stop. Ask questions for the user in this terminal, one at a
time. Git: a fix to an earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them
with `GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge
main into the branch. Make file edits with the Edit or Write tool, not shell heredocs. Run long checks as
`cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line. Run tests that start psh in a pty through
`~/.config/herdr-core/sigclear setsid -w`. Gates on dev-02 take turns: `flock -o /tmp/pumice-gate.lock <cmd>`.

## Constraints

- No new crate, no flake input, no CI change. Do not edit AGENTS.md, docs/progress.md, docs/roadmap.md or `.github/`.
- Never read, print or copy a real `~/.pshrc`, `~/.zshrc` or any file it sources.
- Do not delete a test or weaken an assertion. A moved test keeps what it proves.
- Before you report: `make quick`, `cargo nextest run -p psh`, `make posix` (all suites), `make check
  MUTANTS_JOBS=8` (under flock), and `make mutants` with zero missed.
- If a check fails twice, stop and ask the user in this terminal.

## Done when

- The five commits are pushed; `make posix-record` gives no unexplained diff; the commands above pass; the report
  gives net source and test lines and the `git diff --stat tests/` of the re-record.
