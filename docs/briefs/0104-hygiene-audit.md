# 0104: hygiene audit before the repo goes public

## Goal

The repo will be public. Find what makes it look less than good: comments that do not say why, dead code, tests with no
reason, copies, and private text in the docs. This is a read-only audit. The user picks from your list; later slices do
the changes. Result: docs/audits/0104-hygiene-audit.md.

## Scope and rules

Read AGENTS.md, spec/decisions/0006 (lint and test quality), 0007 (comment content), 0028 (tests need a reason),
`.cargo/mutants.toml`. Then look for, in this order of value:

1. **Dead or possibly unused code** in `crates/*/src`: functions, branches, enum variants, fields, constants, modules and
   `#[expect(dead_code)]` items with no real caller. For each: `rg` the name in the whole repo (also tests, Lua files,
   docs, the Makefile), and `git log -S '<name>' --oneline | head -3`. Not sure why it exists: mark it "possibly unused",
   do not call it dead.
2. **Comments** that break 0007 or AGENTS.md: history, origin, process, ticket or brief numbers, "now", "new", "used to",
   "workaround for slice X", the name of a worker or model; comments that say what the next line does; a definition block
   where some members are commented and others not; stale comments that no longer match the code.
3. **Tests** with no reason under 0028: rows or functions that test the same input class twice, test the standard
   library or a crate, assert only "no panic" or "not empty", test a private detail that a black-box row already covers,
   or copy a test body instead of being a table row. Give the duplicate pairs. Do not judge the POSIX suite data
   (`tests/posix/`): it is a corpus.
4. **Copies**: the same logic in three or more places (two copies stay, per AGENTS.md).
5. **Public readiness of the docs and repo text**: files that name private infrastructure or the author's setup: host
   names, IP addresses, home paths, the worker tools, gate paths, agent model names, cost lines. Give each file with a
   count, not each line. Name the folders where it is the whole content.
6. **README**: what is scattered (sections out of order, repeated facts, claims with no demo). Notes only, a few lines.

Each finding needs evidence: the file and line, the `rg` or `git log` result, and one line on why it is safe or risky.
No finding without evidence.

## Output

A report with sections 1 to 6 as above. In each section, the findings ranked by value (lines saved, risk removed), each
as one row: `file:line | kind | evidence | risk low/medium/high | lines`. At most 40 rows for section 1, 40 for 2, 30
for 3; then one line with the count of the rest. At the top, a summary of five lines with totals per section.

## Constraints

- Read only. Change no file except the report. No commit, no push, no network.
- Do not print environment variables or secrets.
- Stop when the report is written.
