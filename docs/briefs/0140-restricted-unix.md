# 0140: restricted programs must not reach UNIX sockets (restricted-unix, psh-uyl.1)

## Goal

On Landlock ABI 3-8 (Linux 6.2 to 7.0; the dev VMs run 6.18 = ABI 7) a program that a restricted profile permits
can `connect()` to any pathname UNIX socket of the same user: the IPC socket of an unrestricted psh
(`$XDG_RUNTIME_DIR/pumice/<pid>.sock`, which takes `set env PATH ...`), ssh-agent, the D-Bus session bus. The ruleset
is best-effort, so `ResolveUnix` (ABI 9) drops with no word, `enough()` (policy.rs 344-348) asks for ABI 3, and the
seccomp deny list has no `socket`. `restrict()` (701-708) also sets no Landlock scope, so signals to outside
processes and abstract sockets (with `net = true`) are open too. Security review: Fable, 2026-12-08.

## Design (chosen; do not redesign)

A. Scopes, always: `.scope(Scope::AbstractUnixSocket | Scope::Signal)` in `restrict()` (landlock 0.4.8 has them,
   ABI 6+, best-effort like the fs rights).
B. Seccomp fallback: when Landlock is not `off` and the effective ABI is below 9, the `default` filter also denies
   `socket` with arg0 == `AF_UNIX` (EPERM, Dword compare, in the existing `denied` map). `restrict()` already
   returns its status before `filter_calls()`; pass one bool to `filters()`. `socketpair` and inherited sockets
   keep working.
   - `log()` (about line 356) makes a socket for each command and would break: make one unbound datagram socket in
     `enter()`, keep it in the profile (`profile.log`), `send_to` the log path each time.
   - Add that descriptor to the held list in `crates/psh/src/redir.rs` (about 378-381), so a script cannot hand it
     to a program with `>&N`.
C. Decision record `spec/decisions/0056-restricted-unix-sockets.md` (copy the form of 0042/0043): scopes on where the
   kernel has them; `default` denies `socket(AF_UNIX)` while Landlock is on and below ABI 9; the shell keeps one log
   socket; what still leaks (signals below ABI 6; everything under `best-effort` with no Landlock); what breaks for
   permitted programs on kernels before 7.1 (syslog(3), journald, X11/Wayland, ssh-agent, gpg-agent, D-Bus, docker
   CLI; nscd falls back to files) and the way out (kernel 7.1+ with the socket in `paths.write`, or
   `seccomp = "off"`). No policy key is added.
D. Update `docs/book/src/restricted.md`; remove the signal entry from `docs/known-issues.md` (keep a line for
   kernels below ABI 6).

## Red first

- `crates/psh/tests/restricted.rs`, test `namespaces_and_seccomp`, fixture `LAYERS` (it permits `$PSH`): add
  `XDG_RUNTIME_DIR='$PWD'` to `env.set` and `'$PWD/pumice'` to `paths.read`. Bind a `UnixListener` at
  `pumice/1.sock` that answers one JSON line (as the `syslog` test binds its datagram socket). Rows:
  `rpsh-open -c "$PSH --ctl --pid 1 query"` gives 0 and `"ok":true`; `rpsh-all -c ...` gives 1. Red today on dev-02.
- Signal row: `rpsh-all -c "bash -c 'kill -0 <test pid>'"` gives 1 ("Operation not permitted") where the kernel has
  ABI 6 (dev-02 has 7).
- Unit row in `crates/psh/src/policy/tests.rs`, `the_filter_reads_the_numbers_and_the_arguments`: `socket` with
  arg0 = 1 gives EPERM, arg0 = 2 is allowed.
- Manual check for the report: the recipe below, before and after.

  ```
  d=$(mktemp -d -p "$HOME"); cd "$d"; chmod 755 .; P=<worktree>/target/debug/psh; R=$XDG_RUNTIME_DIR
  echo "profile.p={match={},commands=[{path='$P',args=['*']}],paths={read=['/nix/store','$R/pumice']},env={set={XDG_RUNTIME_DIR='$R'}}}" >restricted.toml
  # A: plain interactive $P (echo $$ = N).  B:
  PSH_TEST_POLICY_ROOT=$d $P --profile p -c "$P --ctl --pid N set env PATH /nonexistent"
  ```

  Before: `{"id":1,"ok":true,...}`. After: refused.

Order: this branch starts after test-hooks (0141) is merged; rebase onto main first. Debug builds then need `--features test-hooks` for `PSH_TEST_POLICY_ROOT`.

Budget: source about +20 net, tests about +30, docs about 60. This is a security change: the orchestrator sends it to
a review after your report.

## Your role: one worker on dev-02

One worker, in the `tdm` space `restricted-unix` on dev-02, branch `restricted-unix`. Start no other agents. Commit and
push the branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your
report to `~/reports/build-restricted-unix.md`, then stop. Ask questions for the user in this terminal, one at a time.
Git: a fix to an earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main
into the branch. Make file edits with the Edit or Write tool, not shell heredocs. Run long checks as
`cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line. Run tests that start psh in a pty through
`~/.config/herdr-core/sigclear setsid -w`.


## Constraints

- No new crate, no flake input, no `.github/` change. Do not edit AGENTS.md, docs/progress.md or docs/roadmap.md.
- Lean rules of AGENTS.md: search before you write, table tests through the existing helpers, delete what your
  change makes dead, stay in the budget (over it: stop and say why).
- Comments say why, never history (0007; `make comments`).
- Before you report, on dev-02: `make check MUTANTS_JOBS=8 && nix build .#psh` (take turns: `flock -o
  /tmp/pumice-check.lock make check ...`). On dev-01: affected tests, clippy and `make mutants`; the orchestrator runs
  the full gate.

## Done when

- The red test failed for the expected reason and is green now; the branch is pushed; the report gives the red and
  green output, the gate result and net source and test lines.
