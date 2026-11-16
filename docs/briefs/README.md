# Briefs

A brief is `NNNN-slug.md`. The worker writes its report to `NNNN.report.md`.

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

- <Exact commands that must pass, and the expected result.>
```

## Report template

```markdown
# NNNN report

## Result

<Done / partly done / blocked. One paragraph.>

## Commands and output

<Each "Done when:" command, exactly as run, with its output (shortened if long).>

## Changes

<Files changed, and why.>

## Open points

<Problems found, questions, follow-up tasks.>
```
