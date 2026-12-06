# 0070: footgun guard (M5 G1)

bd: psh-0tq.3

## Goal

Before a command runs, psh refuses a small set of patterns that are wrong almost every time, with a clear message and an override.
This is slice G1 of the roadmap "M5 slices"; the agent slices A1-A3b are merged. Write decision record
`spec/decisions/0040-footgun-guard.md` first (it changes the behavior of valid input): the user's choices below, the rules, the
override, and the JSON error.

## The user's choices

1. Modes: the guard is on in an interactive shell and under `--agent`. Scripts and `psh -c` without `--agent` run as before (the
   POSIX contract), unless `set -o guard` turns it on. `--posix` (and `sh` as argv 0) turns it off. Restricted mode is out of scope.
2. Override: per session `set +o guard`; per command the prefix word `unguarded` (a builtin precommand word, as `command` and
   `builtin`): `unguarded rm -rf /mnt/x/*` runs the command with no guard check. Under `--agent` a refusal is one JSON error line of
   kind `guard` with the rule name; the text form is `psh: guard: <rule>: <command>; use 'unguarded' to run it`. A refused command
   has status 1 and does not run; `errexit` applies as for any status.

## Rules (each from the tree or from the expanded argv, after expansion and globbing; no heuristics)

1. `fork-bomb`: the definition of a function whose body calls the function itself in a pipeline of two or more commands or in a
   background list (`:(){ :|:& };:`, `f(){ f|f & }`, renamed forms). Refuse the definition.
2. `rm-root`: `rm` with `-r`, `-R` or `--recursive` (alone or in a group such as `-rf`, `-fr`) and an operand that names the root or a
   top-level system folder after normalisation (repeated `/`, `/.`, trailing `/`): `/`, `/bin /boot /dev /etc /home /lib /lib64 /opt
   /proc /root /sbin /srv /sys /usr /var`, and `$HOME` itself. `--no-preserve-root` with any operand. Because the check runs on the
   expanded argv, `rm -rf "$v"/` and `rm -rf "$v"/*` with `v` empty or unset are caught by this rule (`/`, or the top-level
   folders from the glob): no extra rule, but a row each.
3. `chmod-root`: `chmod`, `chown` or `chgrp` with `-R` or `--recursive` and an operand as in rule 2.
4. `block-device`: a write to a block device: a redirection `>`, `>>`, `<>` or `>|` to a path that is a block device (`stat`), and
   `dd` with `of=<block device>`. A `mkfs*` program with an operand that is a mounted block device (`/proc/self/mounts`).
5. The program is matched by its name or by its path (`rm`, `/bin/rm`, `command rm`). A program started through another program (`env rm`, `sudo rm`, `xargs rm`) is out of scope: say so in 0040.

## Design

- One new module `crates/psh/src/guard.rs` (a new topic): one function for the argv rules, one for the redirection rule, one for
  the function definition. Called from `run_simple` (after expansion, before the program or builtin runs), from the place that
  applies redirections, and from the function definition. A `bool` check of the option first: no cost when the guard is off.
- The option `guard` in the `set -o` table, set at start by mode as above. `unguarded` as a precommand word, next to `command`.
- The list of top-level folders is one `const` array.

## Red first

One commit with rows only, each failure quoted in the report. One table test in `crates/psh/tests/cli.rs` (through
`tests/common/`), a row for each rule and each form: `--agent -c` with each pattern (status 1, the JSON line, the command did not run:
use a temp folder and a marker file, never a real `/`), `rm -rf "$v"/` and `"$v"/*` with `v` empty, the same with `unguarded` (use a
harmless form: `unguarded rm -rf "$d"/x` in a temp folder must still run, and for a refused form check with a fake `rm` on `PATH` that
prints its argv, so nothing is deleted), with `set +o guard`, plain `psh -c` (not refused), `set -o guard` in a script (refused),
`--posix` (not refused), an interactive shell through `Pty` (refused). A test never runs a real `rm`, `chmod`, `dd` or `mkfs` on a
refused pattern: put a fake program first on `PATH`.

Then one `feat(guard)` commit.

Budget: 200 source lines net, 70 Rust test lines net. Over it: stop and ask with the numbers from
`git diff --numstat origin/main -- crates`.

## Files to read

- AGENTS.md; docs/review.md; docs/roadmap.md "M5 slices"; spec/decisions/0006, 0007, 0012, 0028
- `crates/psh/src/exec.rs` (`run_simple`, function definition, precommand words `command` and `builtin`), `redir.rs`, the `set -o`
  table, `shell.rs` (`json_error`, `report`), `main.rs` (mode detection, `--agent`, `--posix`), `crates/psh/tests/cli.rs`,
  `crates/psh/tests/common/mod.rs`

## Your role: one worker on dev-02

One worker, in the `tdm` space `footgun-guard` on dev-02, branch `footgun-guard`. Start no other agents. Commit and push the branch at
each green step; never push `main`. Do not run `bd sync` or write bd. Write your report to `~/reports/build-footgun-guard.md`, then
stop. A question for the user goes in this terminal. No other worker runs. Do not merge `main` unless the orchestrator asks.

## Constraints

- Copy the repo patterns and search (`rg`) before you add a helper. No helper for one caller. Keep the code small.
- No new crate, no flake input, no lock change; a new `nix` or `libc` feature is a dependency change: ask first. No `pub` beyond
  `pub(crate)`. `#[expect]` with a reason, never `#[allow]`. `unsafe` only in `sys.rs`.
- Plain `psh -c` and scripts do not change. `make posix` stays yash-m1 4009/4009, smoosh target 153/153 and 5/5, own all. L2, L3,
  compat do not go down.
- Zero missed mutants in the critical modules (0028). If `guard.rs` is a new critical module, add it in `.cargo/mutants.toml` and say so.
- Never print the environment or a secret. Comparison scripts run with `env -i PATH="$PATH" HOME=/nonexistent`. Never use `pkill -f`.
  Never run a destructive command for real, also not by hand: fake programs and temp folders only.
- Scratch folders through `mktemp -d` only, removed with `rm -rf "${d:?}"`.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- Over the line budget, or a check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `footgun-guard`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; the branch is pushed.
- `make posix`, `make l2`, `make l3`, `make compat` once at the end, counts before and after in the report.
- A new checklist line in docs/v1-checklist.md after the M5 limits line: `| M5 | Footgun guard: a refusal for each rule, the
  override, the modes | <test> |`.
- A recording (docs/review.md): `docs/evidence/footgun-guard.tape` with the settings of `agent-output.tape`: an interactive refusal
  of a harmless fake (`rm` on `PATH` is a fake), `unguarded`, and the `--agent` JSON line. Read the transcript end and the last frame.
- The report gives red and green, the differences from this brief (if any), net source and test lines.
