# 0169: where psh is slow (audit-perf)

## Goal

Measure psh against dash, bash, zsh and fish on script and interactive work, profile the slow cases, and list the
fixes. A report, no fixes.

## What to measure

- Start-up: `-c :`, a login shell with the example configs (`--init-config`), the first prompt with plugins
  (`make bench` and `bench/`; memory: be about as fast as a plugin-heavy zsh or fish).
- Scripts (`hyperfine --warmup 3`, release build): a 1e6 loop of arithmetic, string building, `case`, function
  calls; `$(..)` and pipelines in a loop (fork cost); `read` of a 100 MB file line by line; glob of 100 000 files;
  `|>` data on 100 MB JSON and CSV.
- Interactive: keypress to redraw with highlighting on a 2 000-char line, completion in a folder of 50 000 files,
  history search over 1e6 lines.

For every case slower than bash by 1.5x or more: `perf record -g` (or `cargo flamegraph`) and name the hot
function and the fix.

## Constraints

- Read only: no commits. Scratch under `~/scratch/audit-perf/`. Bench deps come from the flake (`nix develop`); a
  missing one goes in the report, not into the flake.
- Measure only when `uptime` load is below 2, inside
  `systemd-run --user --scope -q -p AllowedCPUs=28-31 -p CPUQuota=400%`; say the load in the report.

## Report

`~/reports/audit-perf.md`: a table per area (case, psh, dash, bash, zsh, fish, ratio), the profiles of the slow
cases with the hot functions, and each fix phrased as a bd issue title with its expected gain and size.

## Your role

One worker on dev-02, topic `audit-perf`. The rules for every worker: [`_worker.md`](_worker.md), except: no
commits, no gate.
