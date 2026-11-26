# 0066: agent core (M5 A1)

bd: psh-0tq.2

## Goal

`psh --agent` is script mode with the strict defaults of spec/decisions/0012, errors as JSON lines, and a clean environment on request.
This is slice A1 of the roadmap "M5 slices". Trace (A2), timeouts and rlimits (A3a) and the output cap (A3b) are not in this slice.

## Design

1. Options (main.rs `parse_options`, the long options next to `--pure` and `--posix`):
   - `--agent`: as `--pure` (no startup file, no plugins, no `config.lua`; 0003), and `errexit`, `nounset`, `pipefail` on. A script can
     turn them off (`set +e`). Agent mode is never interactive: with `-i`, or with no script on a terminal, it is a usage error.
     `--agent` also turns on `--json-errors`.
   - `--json-errors`: the errors of the shell go to stderr as JSON lines (below). Also valid without `--agent`.
   - `--clean-env`: the shell starts with only `PATH`, `HOME`, `LANG`, `TERM` of the environment, and the variables of each
     `--env NAME`. `--env NAME` without `--clean-env` is a usage error. A name that is not set is left out.
   An unknown long option stays a usage error, as now.
2. JSON errors. The format is a contract (0012): one line for each error, through `serde_json` (no new crate):
   `{"type":"error","kind":"parse|exec|status","line":n,"col":n,"command":"...","status":n,"message":"..."}`.
   - All diagnostics go through `shell::report` and `report_line`: they choose the format there, so no caller changes. `report`
     knows the byte offset: `col` is the column of it (1-based, in bytes); `report_line` has no offset: `col` is 0.
   - `kind`: `parse` for a syntax error (script.rs), `exec` for every other diagnostic, `status` for the line below.
   - `command`: the text of the simple command that the error is in, when the caller knows it; else `""`. Do not change callers to
     get it in this slice; write in the report which errors have it.
   - `status`: the exit status that the error gives, when it is known at the report; else 0.
   - When `errexit` ends the shell (also on a failed pipeline with `pipefail`), one more line with `kind` `status`: the status and
     the line of the command that failed, `message` `"exit status N"`.
   - Text output of psh without `--json-errors` does not change.
3. Write decision record changes only if 0012 is not clear on a point; write the point in the report first.

## Red first

One commit with rows only, each failure quoted in the report:
- A Rust table test in `crates/psh/tests/` (through `tests/common/`) for the JSON lines: a parse error, a command not found, a bad
  redirection, a `set -u` error, `false` with errexit (the `status` line), `false | true` with pipefail, `set +e; false; echo ok`.
  Parse each line with `serde_json` and compare fields, not text: the schema is the test.
- Rows for `--agent` without startup files (a `HOME` with a `.pshrc` that prints), `-i` refused, `--clean-env`, `--env NAME`,
  `--env` without `--clean-env`.
Then the code in one `feat(agent)` commit; fixes in later commits.

Not in scope: `--trace`, `--trace-fd`, `--timeout`, `--cmd-timeout`, `--max-output`, `--rlimit` (later slices), kinds `timeout` and
`limit`, a change of the text format.

Budget: 200 source lines net, 60 Rust test lines net. Over it: stop and ask with the numbers from
`git diff --numstat origin/main -- crates`.

## Files to read

- AGENTS.md; docs/review.md; docs/roadmap.md "M5 slices"; spec/decisions/0002, 0003, 0006, 0012, 0028
- `crates/psh/src/main.rs` (`parse_options`, `start`), `shell.rs` (`report`, `report_line`, `Options`), `script.rs` (parse errors,
  `--pure`), `exec.rs` (errexit), `crates/psh/tests/common/`, `crates/psh/tests/cli.rs` or the nearest file for invocation tests

## Your role: one worker on dev-02

One worker, in the `tdm` space `agent-core` on dev-02, branch `agent-core`. Start no other agents. Commit and push the branch at each
green step; never push `main`. Do not run `bd sync` or write bd. Write your report to `~/reports/build-agent-core.md`, then stop. A
question for the user goes in this terminal. No other worker runs. Do not merge `main` unless the orchestrator asks.

## Constraints

- Copy the repo patterns and search (`rg`) before you add a helper. No helper for one caller. Keep the code small.
- No new crate, no flake input, no lock change. No `pub` beyond `pub(crate)`. `#[expect]` with a reason, never `#[allow]`.
- Plain `psh`, `psh -c` and scripts do not change (0012: agent mode is opt-in). `make posix` stays yash-m1 4009/4009, smoosh target
  153/153 and 5/5, own all. L2, L3, compat do not go down.
- Zero missed mutants in the critical modules (0028).
- Never print the environment or a secret. Comparison scripts run with `env -i PATH="$PATH" HOME=/nonexistent`. Never use `pkill -f`.
- Scratch folders through `mktemp -d` only, removed with `rm -rf "${d:?}"`.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `agent-core`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; the branch is pushed.
- `make posix`, `make l2`, `make l3`, `make compat` once at the end, counts before and after in the report.
- The Proof cells of the checklist lines "`--agent` defaults, JSON errors, trace" (write "A1: defaults and JSON errors; trace in A2")
  and "`--clean-env` and `--env`" in docs/v1-checklist.md name the tests.
- A recording (docs/review.md): `docs/evidence/agent-core.tape` with the settings of the last tapes: `psh --agent -c` with an error
  and the JSON line through `jq -c` if it is in the dev shell (else plain), and `--clean-env` that prints only named variables
  (`echo "$A ${B-unset}"`) under `env -i A=1 B=2 PATH="$PATH"`, never `env` or `set`. Read the transcript end and the last frame yourself.
- The report gives red and green, the differences from 0012 (if any), net source and test lines.
