# 0079: the IPC socket of interactive shells (M6 I1)

bd: psh-fz2.1

## Goal

The first M6 slice (docs/roadmap.md "M6 slices", spec/decisions/0014): each interactive shell listens on its own socket, refuses
other users, and answers `query`. I2 adds `psh ctl` and the operations that change the shell.

Write decision record `spec/decisions/0044-ipc-wait.md` first, in one `docs(spec)` commit: where the shell answers (below), the
`nix` feature `socket` (the user approved it; for `SO_PEERCRED`), the reply to an unknown operation, the size limit of a request,
and what a slow or silent client can and can not do. Change 0014 in a sentence if it needs it.

## Design

1. When: only an interactive shell (0014), after `config.lua` (so `psh.opt.ipc = false` can turn it off), never in script,
   `--agent`, `--pure` or restricted mode.
2. Files: `$XDG_RUNTIME_DIR/pumice/` (made with mode 0700 when missing; refuse to use it when it is not a folder of the same
   uid with mode 0700: then no socket and one warning line), the socket `<pid>.sock` with mode 0600. No `XDG_RUNTIME_DIR`: no
   socket, no message. The shell removes its socket when it exits (also on `exit` in a trap and on `SIGHUP`).
3. Stale sockets at start: in that folder, each socket of the same uid that refuses a connection is removed. Nothing else.
4. No thread (a thread breaks `fork`: docs/review.md "Safety"). The listening socket and each open connection are sources of
   the prompt wait (`psh-editor` `Host::sources` and `woke`, as the async prompt segments use them). While a command runs, the
   shell does not answer; a client waits until the next prompt. 0044 says this and why. Accept and read without blocking.
5. Each connection: `SO_PEERCRED`; another uid is closed at once with no reply. Then JSON lines (0014): request
   `{"id": n, "op": "...", "args": {...}}`, reply `{"id": n, "ok": ..., "error": "..."}` with `serde_json` (a dependency
   already). I1 knows `query` only: `{"pid", "tty", "cwd", "job", "status"}` (`job`: the text of the running job or null). Any
   other operation gets an error reply (0044 chooses the text). A line longer than the limit, or not JSON: an error reply,
   then the connection closes.
6. Not in I1: `psh ctl`, `reload`, `set`, `event` (I2).

## Red first

One commit with rows only, each failure quoted in the report. Tests through `crates/psh/tests/common/` (a pty test for an
interactive shell, as the prompt tests do): a client in the test connects to `$XDG_RUNTIME_DIR/pumice/<pid>.sock` of a shell in a
pty and gets the `query` reply; the folder and socket modes; an unknown operation and a bad line; `psh.opt.ipc = false` and
script, `--agent` and restricted mode make no socket; a stale socket goes at start and a live one of another shell stays; the
socket goes at exit. The refusal of another uid can not be made without root: a unit row on the function that decides from the
peer's uid. Use a `mktemp -d` folder as `XDG_RUNTIME_DIR` in each test.

Then one `feat(ipc)` commit.

Budget: 250 source lines net, 100 Rust test lines net. Over it: stop and ask with the numbers from
`git diff --numstat origin/main -- crates`.

## Files to read

- AGENTS.md; docs/review.md; docs/roadmap.md "M6 slices"; spec/decisions/0003, 0006, 0007, 0014, 0028
- `crates/psh-editor/src/lib.rs` (`Host`, `sources`, `woke`, `pause`, the wait in `next_key`), the host of the async prompt
  segments in `crates/psh/src/`, `main.rs` (modes, start), `shell.rs` (options, `psh.opt` from Lua in `lua.rs`), `sys.rs`,
  `crates/psh/tests/interactive.rs`, `crates/psh/tests/common/mod.rs`

## Your role: one worker on dev-02

One worker, in the `tdm` space `ipc-socket` on dev-02, branch `ipc-socket`. Start no other agents. Commit and push the branch at
each green step; never push `main`. Do not run `bd sync` or write bd. Write your report to `~/reports/build-ipc-socket.md`, then
stop. A question for the user goes in this terminal. No other worker runs.

## Constraints

- The `nix` feature `socket` goes in through `cargo add` (Cargo.lock only through cargo); `make deny` must pass. No other crate
  or feature, no flake input. No `pub` beyond `pub(crate)`. `#[expect]` with a reason, never `#[allow]`. `unsafe` only in
  `sys.rs`.
- The IPC code is a trust boundary: add its module to the critical modules in `.cargo/mutants.toml` (0028) and get zero missed
  mutants. `make mutants` runs only in its PID-namespace jail (the Makefile does this).
- Plain `psh`, `psh -c`, scripts, `--agent` and restricted mode do not change. `make posix` stays yash-m1 4009/4009 and own all;
  smoosh, L2, L3, compat do not go down. The first prompt stays in the 0017 budget: give `make bench` first prompt numbers before
  and after in the report.
- Never print the environment or a secret. Never use `sudo`. Never use `pkill -f`. Scratch folders through `mktemp -d` only,
  removed with `rm -rf "${d:?}"`.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- Over the line budget, or a check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `ipc-socket`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; the branch is pushed; the PR's CI is green.
- `make posix`, `make l2`, `make l3`, `make compat` once at the end, counts before and after in the report.
- The Proof cell of the checklist line "IPC socket: permissions and `SO_PEERCRED` refusal of other uids".
- A recording (docs/review.md): `docs/evidence/ipc-socket.tape`: an interactive psh, and in a second shell a `query` through
  `socat` or `nc -U` (from `nix shell`), with its reply. Read the transcript end and the last frame yourself.
- The report gives red and green, the differences from this brief (if any), net source and test lines, the bench numbers.
