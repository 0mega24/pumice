# Model routing

## Project overrides

None. Use the global routing table in the `herdr` skill.

## Log

The orchestrator adds a row after each worker job.

| Date | Job | Model | Result | Rework |
|---|---|---|---|---|
| 2026-11-16 | 0001 POSIX harness (psh-2h0.1) | Claude Sonnet medium | accepted: 3 suites, 103 own tests, `make posix` | 1 (restore `;&` test, revert typos.toml) |
| 2026-11-16 | 0002 psh-syntax lead (psh-2h0.2) | Claude Opus high (lead) | accepted: core, split into 5 jobs, 303 tests, 0 missed mutants | 1 (orchestrator: mutants out of shared target dir) |
| 2026-11-16 | 0002.1 parameter expansion | Claude Sonnet medium | accepted | 0 |
| 2026-11-16 | 0002.2 here-documents | Claude Sonnet medium | accepted; 2 lead fixes after merge | 0 |
| 2026-11-16 | 0002.3 quoting and substitutions | Claude Sonnet medium | accepted | 0 |
| 2026-11-16 | 0002.4 command grammar, errors, recovery | Claude Sonnet medium | accepted | 1 (list item span) |
| 2026-11-16 | 0002.5 corpus tests and yash comparison | Claude Sonnet medium | accepted | 0 |
