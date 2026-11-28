# 0071: restricted policy and profile selection (M5 R1)

bd: psh-0tq.1

## Goal

The first restricted slice (spec/decisions/0002, 0013): `--restricted`, the policy files with their ownership checks, the profile
selection, and `set +r` is an error. Later slices enforce the profile: R2a the forbidden constructs, R2b the allowlist, ssh and
syslog, R3a Landlock, R3b seccomp and namespaces. Until R2b merges, restricted mode is not safe: write one line for that in
docs/known-issues.md (it goes when R2b merges).

Write decision record `spec/decisions/0041-policy-toml.md` first: the TOML crate (the user approved a crate for this; choose the
smallest that parses TOML 1.0 into a table, give its size, deps, license and why; no serde derive if a plain table is enough), the
test root below, the `match` keys, the file order, the exit status of a refusal. If 0013 needs a sentence, change 0013 too.

## Design

1. Mode: restricted when `--restricted`, `--profile NAME`, or argv 0 is `rpsh` or `rpsh-NAME` (base name). Decided once at start,
   before any file is read (0002). Not in R1: a policy `match` that turns on restricted mode for a plain `psh` (write it in 0041 as
   later work).
2. Files: `/etc/pumice/restricted.toml`, then `/etc/pumice/restricted.d/*.toml` sorted by name. Each file and the two folders must be
   owned by root and not writable by group or others; a symlink is refused. Open each file with `O_NOFOLLOW`, check it with `fstat`
   on the same descriptor, and read from that descriptor (no check-then-open race). A missing `restricted.d` is fine; no file at all,
   a file that fails a check, a TOML error, an unknown key, a wrong value type or a profile name defined twice: the shell refuses
   to start. Fail closed everywhere.
3. Schema of 0013, all keys parsed and checked now (later slices use them): `match`, `interactive`, `commands` (`path` absolute,
   `args` list of patterns), `pipes`, `paths.read`/`paths.write` (absolute), `env.keep`/`env.set`, `layers` (`landlock` one of
   `off best-effort required`, `seccomp` `off`/`default`/a name, `net` bool, `tmp` `"private"` or `"shared"`). One plain struct for
   a profile; parse it in one function.
4. Selection, first hit wins (0013): `--profile NAME`; argv 0 `rpsh-NAME`; else the first profile (file order, then order in the
   file) whose `match` holds: all given keys must hold, `user` and `group` lists (the real uid's name and its groups), `ssh`
   (`SSH_CONNECTION` set), `tty` (standard input is a terminal), `ssh_command` (`SSH_ORIGINAL_COMMAND` set). A profile without
   `match` never matches by rule. No hit, or a named profile that does not exist: refuse to start.
5. In restricted mode: no startup file, no `config.lua`, no Lua, no plugins, no history file (0002: no user file). `interactive =
   false` and no `-c`, script or `SSH_ORIGINAL_COMMAND`: refuse to start. `set -o` lists `restricted` on; `set +r` and
   `set +o restricted` are errors (status 1, the shell stays restricted).
6. A refusal at start: `psh: restricted: <reason>` on standard error (with `--json-errors` one JSON line of kind `restricted`),
   exit status 1 (or what 0041 chooses, with the reason). The reason names the file and the check, never the file contents.
7. Test root, the user's choice: only in debug builds (`#[cfg(debug_assertions)]`), the variable `PSH_TEST_POLICY_ROOT` replaces
   `/etc/pumice`, and the expected owner is the current uid instead of root. Release builds (`nix build .#psh`, static) compile no
   such code: add a test or a check that shows it (for example a `cfg` that a release `--version` run can not reach, or a grep of the
   release binary for the variable name in the report).

## Red first

One commit with rows only, each failure quoted in the report. One table test in `crates/psh/tests/` (a new file `restricted.rs`, a
new topic, through `tests/common/`): each mode trigger; each file check (owner through the test root: a file of another owner can
not be made, so test group/other write bits, a symlink, a missing folder, no file); TOML errors, an unknown key, a bad value, a
duplicate profile; each selection step and its order; `interactive = false`; `set +r`; no `.pshrc` read (a `.pshrc` in `HOME` that
prints); the JSON line. Unit tests only where the black-box test can not reach (the root-owner check with a real root-owned file:
`/etc/passwd` passes the owner check, then fails as TOML).

Then one `feat(restricted)` commit.

Budget: 260 source lines net, 100 Rust test lines net. Over it: stop and ask with the numbers from
`git diff --numstat origin/main -- crates`.

## Files to read

- AGENTS.md; docs/review.md; docs/roadmap.md "M5 slices"; spec/decisions/0002, 0003, 0006, 0007, 0012, 0013, 0028
- `crates/psh/src/main.rs` (options, mode detection, startup files), `shell.rs` (`json_error`, options, `set_user_ids`), the `set -o`
  table, `sys.rs` (file and user calls), `crates/psh/tests/cli.rs`, `crates/psh/tests/common/mod.rs`

## Your role: one worker on dev-02

One worker, in the `tdm` space `restricted-policy` on dev-02, branch `restricted-policy`. Start no other agents. Commit and push the
branch at each green step; never push `main`. Do not run `bd sync` or write bd. Write your report to
`~/reports/build-restricted-policy.md`, then stop. A question for the user goes in this terminal. No other worker runs.

## Constraints

- The new crate goes in through `cargo add` (Cargo.lock only through cargo); `make deny` must pass. No other crate, no flake input.
  A new `nix` feature is a dependency change: ask first. No `pub` beyond `pub(crate)`. `#[expect]` with a reason, never `#[allow]`.
  `unsafe` only in `sys.rs`.
- The policy code is a critical module (0028): add it to `.cargo/mutants.toml` and get zero missed mutants.
- Plain `psh`, `psh -c`, scripts and `--agent` do not change. `make posix` stays yash-m1 4009/4009, smoosh target 153/153 and 5/5,
  own all. L2, L3, compat do not go down. The minimal build (no `data` feature) still builds.
- Never print the environment or a secret. Never use `sudo`, never write under `/etc`. Never use `pkill -f`.
- Scratch folders through `mktemp -d` only, removed with `rm -rf "${d:?}"`.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- Over the line budget, or a check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `restricted-policy`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; the branch is pushed.
- `make posix`, `make l2`, `make l3`, `make compat` once at the end, counts before and after in the report.
- The Proof cells of the checklist lines "Restricted: policy file ownership checks" and "Restricted: profile selection order".
- A recording (docs/review.md): `docs/evidence/restricted-policy.tape` with the settings of `footgun-guard.tape`, on a debug build
  with the test root: a refusal for a group-writable file, a selection by `--profile`, `set +r`. Read the transcript end and the
  last frame yourself.
- The report gives red and green, the crate and its numbers, how the release build is shown to lack the test root, the
  differences from this brief (if any), net source and test lines.
