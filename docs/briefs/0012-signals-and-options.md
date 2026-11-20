# 0012: Signals and options (slice S5b)

bd: psh-2h0.19

## Goal

`psh` has `trap`, `wait`, `kill`, the effects of `set -e`, `-x`, `-v`, `-n` and `-o pipefail`, aliases,
and the exit status rules of XCU 2.8.2, with the output and exit status of dash. This is the last M1
slice: after it, the own suite passes in full. Scripts like this work:

```sh
set -eu -o pipefail; trap 'rm -f "$tmp"' EXIT; trap 'echo int; exit 130' INT
tmp=$(mktemp); sleep 5 & pid=$!; kill -s TERM "$pid"; wait "$pid"; echo "status $?"
alias ll='ls -l'; set -x; false || echo recovered; grep x missing | wc -l
```

## Your role: lead (remote, on dev-02)

You are an Opus lead on dev-02, in the `tdm` space `2h0.19`. You may start up to 3 workers; this brief
permits it. Same process as brief 0008 (read its "Your role" section), with these changes for a remote
lead:

- Each worker gets its own `tdm` space on dev-02 (`tdm new 2h0.19.N pumice`, from branch `2h0.19`), so
  workers never share a worktree. Up to 6 Rust workers may run on dev-02 at once; check `uptime` first.
- You and each worker commit on the topic branch and push it (`git push -u origin <topic>`) at each green
  step. Never push `main`.
- You can not `hc send` to the orchestrator (hc connects one way only). Write your final report to
  `~/reports/lead-2h0.19.md`, then stop. A question for the user goes in this terminal, as before.
- bd: if `bd ready` works on dev-02, use it as in S2-S5a. If it does not (the Dolt remote is not yet
  reachable from the VMs), put bd notes in your report; the orchestrator updates bd on the laptop.
- Workers run `make mutants` with `BASE=origin/main`. Use `hc wait --timeout 3600`.

The core (yours): the decision record for aliases (below) and the signal layer in `sys.rs` with
`trap`. A sensible split for the rest: (1) `wait`, `kill`, background jobs and psh-98g; (2) `set -e`,
`-x`, `-v`, `-n`, `-o pipefail` and the exit status rules; (3) aliases, after the user approves the
decision record.

## Files to read

- AGENTS.md, docs/known-issues.md, spec/decisions/0006, 0007, 0009, 0021, 0022, 0024
- POSIX.1-2024 XCU 2.3.1 (alias substitution), 2.8.1 and 2.8.2 (errors and exit status), 2.11 (signals
  and error handling), 2.12 (execution environment: traps in subshells), and the `trap`, `wait`, `kill`,
  `set`, `alias`, `unalias` pages
- `crates/psh/src/` (all; about 4,900 lines), in particular `sys.rs`, `exec.rs`, `script.rs`,
  `builtin.rs`; `crates/psh-syntax/src/lib.rs` (`parse_next`)
- bd psh-98g, psh-2h0.12, psh-2h0.6, psh-z36

## Plan (implement this; do not redesign it)

Patterns to copy: `Builtin` variants and one module per group under `builtin/`; system calls and every
`unsafe` only in `sys.rs`; `Flow` for control flow; `shell::report` for errors; the run loop in
`script.rs` for `-v` and `-n`.

Signals and `trap`:

- The handler only sets a flag: one `AtomicBool` per signal number (async-signal-safe). The shell runs
  the pending traps between commands and when `waitpid` returns `EINTR`. Install with `sigaction`
  without `SA_RESTART`, in `sys.rs`.
- `Shell.traps: HashMap<i32, Vec<u8>>` (signal number to action; `0` is `EXIT`). An empty action
  ignores the signal. `trap` with no operand prints the list as dash does; `-` resets.
- A subshell, command substitution and background command reset caught signals to default, and keep
  ignored ones (XCU 2.12). A signal ignored when the shell started stays ignored and can not be trapped
  (psh-2h0.12: keep the SIGPIPE disposition from `exec`).
- The `EXIT` trap runs once when the shell exits, also by `exit` in a trap, with `$?` as dash gives it.

`wait`, `kill`, background jobs:

- A background simple command forks once, so `$!` is the command (psh-98g).
- `Shell.jobs: Vec<Job>`, `Job { pid, status: Option<u8> }`, for background processes only. `wait`
  with no operand waits for all; `wait pid` gives its status, 127 for an unknown pid. A trapped signal
  stops `wait` with status 128 plus the signal number, and its trap runs.
- `kill`: `-s name`, `-name`, `-number`, `-l` (with an exit status operand), process ids. No `%job`
  (M2).

Options and exit status:

- `set -e` (XCU 2.8.1 and `set`): the shell exits after a failed command, except in the condition of
  `if`, `while`, `until`, a command of `&&` or `||` that is not the last, and a `!` pipeline. Carry the
  "errexit ignored" state as a field that the compound commands set and restore.
- `set -x`: write each expanded command to standard error after `PS4`, quoted as dash does.
  `set -v`: write each input line as the run loop reads it. `set -n`: parse and do not run (ignored in
  an interactive shell).
- `-o pipefail`: the status of a pipeline is that of the last command that failed, else 0. Add it to
  `set -o` and `$-` as dash shows it.
- XCU 2.8.2: 126, 127 and 128 plus the signal number where dash gives them. `return` and `exit` with a
  value above 255: POSIX leaves it unspecified; keep `u8` and add the dash case to `skip.txt` with the
  reason.

Aliases (decision record first):

- Aliases change what the parser sees, and `psh-syntax` must stay lossless (0009). Before you code,
  write `spec/decisions/0026-aliases.md`: where substitution happens (a lookup that `parse_next` takes,
  so `psh-syntax` keeps no shell state), how the tree records an alias use while it stays lossless, the
  trailing-blank rule, recursion, and when a new alias takes effect (the next complete command, as
  dash). Ask the user in this terminal to approve it. Only then start job 3.

Small fixes in this slice: psh-z36 (`command -p` gives the name, not the full path, in `argv[0]`) and
psh-2h0.6 (the test helper `limit.c` clears the signal mask before `exec`).

Not in this slice (keep `unsupported`): job control, `%job`, `jobs`, `fg`, `bg` (M2); the footgun guard
(M5); `local` (L-series).

## Tests (0024 style)

- Suite cases under `tests/posix/2.3.1`, `2.8`, `2.11`, `2.12` and a folder per builtin page, recorded
  from dash with `make posix-record`, added to `tests/posix/must-pass.txt`. Cover: each trap kind
  (`EXIT`, a signal, ignore, reset, list), traps in subshells, `kill` to self and to a child, `wait` with
  and without operands and with a trap, `$!` of a simple command, each `set -e` exception, `-x` quoting,
  `-v`, `-n`, pipefail, the exit statuses of XCU 2.8.2, and aliases with trailing blanks and recursion.
- Signal cases must not depend on timing: no `sleep` races. Use `kill -s SIG $$` in the shell, or a
  child that waits on a pipe.
- Suite cases must not use `/bin/*` paths, `getent`, or the host's users and folders.
- Fill the Proof cells in docs/v1-checklist.md for the builtins, `set` options, `trap` and exit status
  rows.

## Constraints

- No new crate (a `nix` feature is fine). In `psh-syntax`, only the alias change that decision 0026
  approves.
- Keep it lean: plain functions, no trait for one type, no layer that only forwards. A rough budget is
  1,000 new source lines; say why if you need more.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `flake.nix`, `.config/`
  or `.github/`.
- A check that fails twice: stop and ask the user in this terminal, as in S2.

## Done when:

- On branch `2h0.19`, on dev-02, once: `make check` and `nix build .#psh` pass, with zero missed
  mutants. The branch is pushed.
- The full `make posix`: give the own, smoosh and yash pass rates before (own 406/412, smoosh 62.9%,
  yash 14.1%) and after.
- `~/reports/lead-2h0.19.md` gives the source and test line counts before and after, each check you
  could not add, the bd changes (done or for the orchestrator), and the model-routing rows.
