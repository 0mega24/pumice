# 0167: bombs and runaway input (audit-bombs)

## Goal

Find every input that makes psh, or a job it starts, eat the machine: processes, memory, disk, CPU or stack, without a
clear error. A report with a proposed design for limits, no fixes.

## Part 1: inside psh

Try each, note what happens (clean error, slow, OOM, crash, stack overflow, hang) and the time to fail:

- Parser and lexer: 100 000 nested `(`, `$(`, `{`, `if`, `"${`, `$((`; a here-document of 1 GB; a line of 100 MB.
- Expansion: `{1..999999999}`, `{a,b}` repeated 40 times, `x=$x$x` in a loop, `printf %999999999s`,
  `${x//?/$x}`, arithmetic `2**63`, deep recursion in arithmetic.
- Globs: `**/**/**/*` in a deep tree, `*(*(*(*(a))))` extglob, a pattern with many `*` on a long name.
- Recursion: a function that calls itself 1e6 times without a fork (bash has FUNCNEST, zsh has a depth limit), `eval`
  and `source` of themselves, an alias loop.
- Data: `from json` of 1e6 nested arrays, a CSV with a 1 GB field, `|> sql` with a cross join, `from` of
  `/dev/zero`.
- History and config: a 1 GB history file, a Lua config with an infinite loop (does start-up ever finish?).

## Part 2: jobs psh starts

- Fork bombs the guard (`crates/psh/src/guard.rs`, decision 0040) does not catch: `$0 & $0`, mutual recursion,
  the name in a variable, `eval`, `alias`, `while :; do sh -c .. & done`, a bomb in a script psh runs, `xargs -P0`.
  List which static patterns are cheap to add and which only runtime limits can stop.
- Zip and fill bombs: `yes > f`, `head -c 1T /dev/zero > f`, a zip bomb unpacked by a job.

## Part 3: limits design

The user's decision (2026-12-26): agent and restricted modes get process, memory and file-size caps by default;
interactive and script modes stay as they are, with a `limits` table in the Lua config and the policy TOML to turn
them on. Propose: which limits (cgroup v2 `pids.max`, `memory.max`, `memory.swap.max` when the user's cgroup is
delegated and writable; `RLIMIT_NPROC`, `RLIMIT_FSIZE`, `RLIMIT_AS` as fallback, for example on a runit machine with
no systemd), per job or per session, the default numbers for agent mode, the message the user sees, and how it fits
`--rlimit` (`crates/psh/src/builtin/limits.rs`, `main.rs`). Name the slices (about 250 lines each).

## Constraints

- Read only: no commits. Scratch under `~/scratch/audit-bombs/`.
- Every probe runs capped, never bare: `systemd-run --user --scope -q -p AllowedCPUs=28-31 -p CPUQuota=400%
  -p TasksMax=512 -p MemoryMax=4G -p MemorySwapMax=0 timeout 60 <cmd>`, files under a 2 GB tmpfs you mount for it or
  with `ulimit -f`. Check `uptime` before each batch.
- Build with `nix develop -c cargo build -p psh` (and `--release` for the timing numbers).

## Report

`~/reports/audit-bombs.md`: a table per part (input, result, time, proposed bound and error text, size of fix), the
limits design, and each finding phrased as a bd issue title.

## Your role

One worker on dev-02, topic `audit-bombs`. The rules for every worker: [`_worker.md`](_worker.md), except: no
commits, no gate.
