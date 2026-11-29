# 0075: restricted allowlist, ssh command, env and syslog (M5 R2b)

bd: psh-0tq.1

## Goal

The last rule slice of restricted mode (spec/decisions/0013, 0041; R1 and R2a are merged): programs only from `commands`, `pipes`,
`env.keep`/`env.set`, `SSH_ORIGINAL_COMMAND` as plain words, and one syslog line for each command. After this slice the shell
enforces each rule of a profile; only the kernel layers are open (R3a Landlock, R3b seccomp and namespaces).

Write the choices below into 0041 first (a "Decision: rules" part, short), in one `docs(spec)` commit.

## Design

1. Programs. A simple command that starts a program (not a builtin) runs only when a line of `commands` permits it:
   - The path: the file that the command search finds (or the name, when it has a `/`), with links resolved, is the file of a
     listed `path`, with links resolved. Use the `real` helper of `policy.rs`. Search: `exec.rs` `search`.
   - The arguments, the user's choice: pattern N (a shell pattern, `pattern.rs`) matches argument N. A last pattern that is
     exactly `*` matches zero or more of the remaining arguments; else the counts must be equal. No `args`: no argument.
     `args = ["--server", "*"]` permits `rsync --server -logD . /srv` and refuses `rsync -e sh`.
   - Two lines with the same `path` are two choices: one that holds permits the command.
   - Else: the R2a refusal (`psh: restricted: <name> is not allowed`, status 1, the shell continues). Do not name the patterns in
     the message.
2. Builtins, the user's choice: each builtin that R2a does not refuse runs without a line in `commands`. A builtin that starts a
   program (`command NAME`, `exec` is refused already, and others that you find; list them) checks that program as in 1.
3. `pipes = false` (the default): a pipeline of two or more commands (`|` and `|&`) is refused before any part of it starts.
   `pipes = true`: each part is checked as usual.
4. Environment. After the profile is selected (the `match` rules read the environment as the shell got it, 0041), the shell keeps
   only the variables named in `env.keep` and then sets each pair of `env.set`, before it reads or runs anything. No `env` key:
   an empty environment. This applies to the exported environment and the shell variables of the same names. The R2a protected
   names (`PATH` and others) can be set by `env.set` only.
5. `SSH_ORIGINAL_COMMAND`. When it is set and there is no `-c` and no script file, the shell parses it with `psh-syntax` and runs it
   only when it is one simple command of plain words: quoted or unquoted literal text. Refused: any expansion (`$`, backquote,
   `~`, an unquoted glob character), an assignment, a redirection, an operator (`;`, `&`, `|`, `&&`, newline), a reserved word.
   The words go through 1 or 2. The R1 refusal of "`SSH_ORIGINAL_COMMAND` alone" goes. A refusal here exits with status 1.
6. Syslog. One line for each command that runs or is refused (builtins and programs, also the one of `SSH_ORIGINAL_COMMAND`),
   before it runs: `profile=<name> user=<real user> allowed=<yes|no> argv=<words>`. Write it as a datagram to `/dev/log` with
   `std::os::unix::net::UnixDatagram` (no crate), facility `authpriv`, level `info`, tag `psh`. Escape control bytes and cut
   `argv` at 1024 bytes. When `/dev/log` is missing or the send fails, the command still runs (the log is a record, not a layer:
   write this in 0041). Test root: in a debug build with `PSH_TEST_POLICY_ROOT`, the socket is `<root>/log`, so a test can bind it.
7. docs/known-issues.md: replace the restricted line with one that says the kernel layers come in R3, and until then a permitted
   program has all the rights of the user.
8. Not in R2b: Landlock, seccomp, namespaces (R3); a policy `match` that turns on restricted mode for a plain `psh` (later work, it
   needs a record); `pipes` for process substitution (R2a refuses it).

## Red first

One commit with rows only, each failure quoted in the report. Extend the table in `crates/psh/tests/restricted.rs` through its
helpers and the test root: a listed program with matching and not matching arguments (counts, `*` rest, a glob in one position,
no `args`), a program that is not listed, a link to a listed program and a listed name found by `PATH`, `command NAME`, a pipeline
with `pipes` false and true, `env.keep`/`env.set` and an empty environment (through `env` or `printenv` from the test root
profile), each `SSH_ORIGINAL_COMMAND` form (plain words run; each refused form; no `-c`), and the syslog line read from a datagram
socket bound at `<root>/log` (one allowed, one refused, a control byte, the cut). Unit rows in `policy/tests.rs` only where the
black-box test can not reach.

Then one `feat(restricted)` commit.

Budget: 250 source lines net, 120 Rust test lines net. Over it: stop and ask with the numbers from
`git diff --numstat origin/main -- crates`.

## Files to read

- AGENTS.md; docs/review.md; docs/roadmap.md "M5 slices"; spec/decisions/0002, 0006, 0007, 0013, 0028, 0041
- `crates/psh/src/policy.rs` (R1, R2a), its call sites in `exec.rs` (`forbid`, `deny`, `settle`, `search`), `pattern.rs`,
  `guard.rs` `program_words`, `builtin/search.rs` (`command`), `main.rs` (start, `SSH_ORIGINAL_COMMAND` refusal), `shell.rs`
  (environment import), `crates/psh/tests/restricted.rs`, `crates/psh/tests/common/mod.rs`

## Your role: one worker on dev-02

One worker, in the `tdm` space `restricted-allowlist` on dev-02, branch `restricted-allowlist`. Start no other agents. Commit and
push the branch at each green step; never push `main`. Do not run `bd sync` or write bd. Write your report to
`~/reports/build-restricted-allowlist.md`, then stop. A question for the user goes in this terminal. No other worker runs.

## Constraints

- No new crate, no flake input, no new `nix` feature (a dependency change: ask first). No `pub` beyond `pub(crate)`.
  `#[expect]` with a reason, never `#[allow]`. `unsafe` only in `sys.rs`.
- Zero missed mutants in the critical modules. `make mutants` runs only in its PID-namespace jail (the Makefile does this);
  never run cargo-mutants by hand outside it.
- Plain `psh`, `psh -c`, scripts and `--agent` do not change. `make posix` stays yash-m1 4009/4009 and own all; smoosh, L2, L3,
  compat do not go down.
- Each test row that uses the test root is `#[cfg(debug_assertions)]`, with the constants it uses (the release test build of
  `nix build .#psh` must compile: run it before you report).
- Never print the environment or a secret: a test that shows the environment uses only the variables the test itself sets.
  Never use `sudo`, never write under `/etc`, never send to the real `/dev/log` from a test. Never use `pkill -f`.
- Scratch folders through `mktemp -d` only, removed with `rm -rf "${d:?}"`.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- Over the line budget, or a check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `restricted-allowlist`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; the branch is pushed.
- `make posix`, `make l2`, `make l3`, `make compat` once at the end, counts before and after in the report.
- The Proof cells of the checklist lines "Restricted: each forbidden action is refused" (now whole), "Restricted:
  `SSH_ORIGINAL_COMMAND` checked as plain words" and "Restricted: syslog of each command".
- A recording (docs/review.md): `docs/evidence/restricted-allowlist.tape` with the settings of `restricted-forbidden.tape`, on a
  debug build with the test root: a listed program runs, the same program with other arguments is refused, a program that is not
  listed is refused, a pipeline is refused. Read the transcript end and the last frame yourself.
- The report gives red and green, the list asked for in Design 2, the differences from this brief (if any), net source and test
  lines.
