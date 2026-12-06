# 0016: Lean cleanup

## Goal

Apply the 13 items of docs/audits/0015-lean-audit.md (T1-T7, S1-S7): fold copied test bodies into
tables, remove duplicate test rows, one copied escape reader, two one-caller helpers, a repeated
`jobs.clear()` and two needless allocations. No behavior change. Estimated saving: 22 source and 122
test lines.

## Your role: one worker on dev-02

One worker, in the `tdm` space `lean-0016` on dev-02. Start no other agents. Commit on branch
`lean-0016` and push it at each green step. Never push `main`. Write your report to
`~/reports/build-lean-0016.md`, then stop. A question for the user goes in this terminal.

## Files to read

- AGENTS.md ("Lean rules"), spec/decisions/0006, 0024
- docs/audits/0015-lean-audit.md (each item has the file, line, evidence and action)

## Plan

- One commit per group of the audit, in its order. Each commit: the affected tests green before and
  after. A test fold keeps every input, expected value and error assertion of the old tests.
- S1, S4 and S6 are medium risk: read the callers first. If the audit is wrong about one item (the code
  is not a copy, or the caller needs it), skip it and say why in the report.
- S7: no line saving; only remove the copy.

## Constraints

- No behavior change, no suite case change, no new code beyond what a fold needs.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `flake.nix`,
  `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when:

- On branch `lean-0016`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass. The
  branch is pushed.
- The report gives the net source and test lines per item, and each item skipped with the reason.
