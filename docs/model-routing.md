# Model routing

## Project overrides

None. Use the global routing table in the `herdr` skill.

## Log

The orchestrator adds a row after each worker job.

| Date | Job | Model | Result | Rework |
|---|---|---|---|---|
| 2026-11-16 | 0001 POSIX harness (psh-2h0.1) | Claude Sonnet medium | accepted: 3 suites, 103 own tests, `make posix` | 1 (restore `;&` test, revert typos.toml) |
