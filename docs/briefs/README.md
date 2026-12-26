# Briefs

A brief is `NNNN-slug.md`. The rules that hold for every worker are in [`_worker.md`](_worker.md); a brief links
there and does not copy them. Workers put commands and results in their final message and bd notes. A report
file (`NNNN.report.md`) is only for audits and research.

Briefs are working notes and stay out of git: `.gitignore` skips `[0-9]*.md` in this folder. What a reader needs
goes in the PR body, the bd issue or a decision record; `git log` and `docs/progress.md` have the history.

## Brief template

```markdown
# NNNN: <title>

bd: <bd id>

## Goal

<One paragraph. What must be true at the end.>

## Files to read

- AGENTS.md
- <spec/decisions/... and source files>

## Your role

One worker on <dev-02>, topic `<topic>`. The rules for every worker: [`_worker.md`](_worker.md).

## Constraints

- <Only what this brief adds to `_worker.md`: contracts that apply, files not to touch, the line budget.>

## Done when:

- <The fast tests of the area (AGENTS.md), `make lint`, `make mutants`: run once, at the end.>
```
