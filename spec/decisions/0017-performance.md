# 0017: Performance budget

Status: accepted, 2026-11-15

## Decision

| Measure | Budget |
|---|---|
| Interactive start to first prompt, with the user's config | under 100 ms; target 50 ms |
| Key press to redraw, 1000-character buffer | under 16 ms |
| `psh -c true` | measured against dash, bash and zsh; no hard limit |
| Run of a 10,000-line POSIX script | measured against dash and bash; no hard limit |

- `make bench` runs `hyperfine` and writes results to `target/bench`.
- `make bench-check` compares with `bench/baseline.json` and fails on more than 20% regression in a budget
  measure.
- Startup work is kept small: plugins load lazily, and completion specs load on first use.
