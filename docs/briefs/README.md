# Briefs

A brief is `NNNN-slug.md`. Workers put commands and results in their final message and bd notes. A report
file (`NNNN.report.md`) is only for audits and research.

Briefs of finished work move to `docs/archive/briefs/`, audits to `docs/archive/audits/`. Agents do not
need to read them; `git log` and `docs/progress.md` have the history.

## Brief template

```markdown
# NNNN: <title>

bd: <bd id>

## Goal

<One paragraph. What must be true at the end.>

## Files to read

- AGENTS.md
- <spec/decisions/... and source files>

## Constraints

- <Contracts from AGENTS.md that apply. Dependencies that are allowed. Files not to touch.>

## Done when:

- <The fast tests of the area (AGENTS.md), `make lint`, `make mutants`: run once, at the end.>
```
