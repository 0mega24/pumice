# 0029: The crate serde_json

Status: accepted, 2026-11-22.

## Context

The history file is JSON lines (0011). Later, the `--agent` errors and traces (0012) and the data
pipeline (0004) need JSON too. A JSON writer and reader by hand would be a second parser to keep
correct: escapes, Unicode, numbers.

## Decision

- `psh` depends on `serde_json`, with no `serde` derive. Code uses `serde_json::Value` and `json!`.
- The crate is a runtime dependency of the default build. The minimal build (no `data` feature) has
  no SQL or table dependency, and `serde_json` is neither.
- Licenses: MIT or Apache-2.0, so `make deny` passes.

## Consequences

- One JSON implementation for history, agent output and the pipeline.
- A line of the history file that is not valid JSON is skipped, never fatal.
