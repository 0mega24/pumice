# 0080: `psh --ctl`, the client of the IPC socket (M6 I2)

bd: psh-fz2.1

## Goal

The second M6 slice (docs/roadmap.md "M6 slices", spec/decisions/0014, 0044; I1 is merged): a client that talks to the sockets of
running interactive shells, and the operations that change a shell: `reload`, `set`, `event`. They apply at the next prompt,
never during a command.

Change 0014 and 0044 first, in one `docs(spec)` commit: the client is the option `--ctl` (the user's choice: `psh ctl` would
clash with a script file named `ctl`), its output and exit status, and the `ipc` hook below.

## Design

1. Client: `psh --ctl [--pid N | --all] OP [ARGS...]`. `--ctl` must be the first option; it reads no startup file and never
   starts a shell. No `--pid` and no `--all`: the shell whose socket is the only live one, else an error that lists the pids.
   `--all`: each live socket of the user. Operations and arguments:
   - `query`
   - `reload lua|rc|all` (`lua`: `config.lua`; `rc`: `.pshrc`; `all`: both, in the normal start order)
   - `set var|env NAME VALUE` (`var`: a shell variable; `env`: an exported one)
   - `event NAME [DATA]` (DATA is one string; JSON text is passed as text)
   Output: one line per shell, the reply JSON of 0014 with the pid added. Exit status: 0 when every reply is `ok`, 1 when one is
   not, 2 for a usage error or no shell. A client waits at most 5 s for a reply (a shell that runs a long command answers at its
   next prompt): then an error line for that pid, status 1.
2. Server (I1's `ipc.rs`): `reload`, `set`, `event` are queued and run at the next prompt, in order, before the prompt is drawn;
   the reply is sent after it ran (`ok: true`, or `ok: false` with the error text). They never interrupt a command. A `set` of a
   readonly variable is an error reply. `reload` uses the code of the normal start (search; do not add a second loader).
3. `event NAME DATA` calls the hooks of the existing event `ipc` (`psh.hook("ipc", function(name, data) ... end)`), so no new
   Lua API is needed. Add `ipc` to the list of events.
4. Not in I2: `--ctl` in restricted mode (refuse it there, as other options of that kind), a socket for non-interactive shells.

## Red first

One commit with rows only, each failure quoted in the report. Extend the I1 table `ipc_rows` (`crates/psh/tests/ipc.rs`) where
it fits, else one new table test through `crates/psh/tests/common/`: `--ctl query` against one shell; `--pid` and `--all` with two
shells; no shell and two shells without `--pid`; `reload lua` picks up a changed `config.lua` (a prompt text) at the next prompt;
`reload rc`; `set var` and `set env` (seen by a child with `printenv`) and a readonly variable; `event` reaches an `ipc` hook;
an operation sent while a command runs (`sleep 1`) applies only after it ends; the 5 s wait (use a shell that runs a longer
`sleep`); usage errors and their status.

Then one `feat(ipc)` commit.

Budget: 200 source lines net, 100 Rust test lines net (rows in the I1 table where possible). Over it: stop and ask with the
numbers from `git diff --numstat origin/main -- crates`.

## Files to read

- AGENTS.md; docs/review.md; docs/roadmap.md "M6 slices"; spec/decisions/0003, 0006, 0007, 0010, 0014, 0028, 0044
- `crates/psh/src/ipc.rs` and its tests, `main.rs` (options, modes), the start-file code (`config.lua`, `.pshrc`), `lua.rs`
  (`psh.hook`, the event list, `host.fire`), `shell.rs` (variables, readonly), `crates/psh/tests/ipc.rs`, `tests/common/mod.rs`

## Your role: one worker on dev-02

One worker, in the `tdm` space `ipc-ctl` on dev-02, branch `ipc-ctl`. Start no other agents. Commit and push the branch at each
green step; never push `main`. Do not run `bd sync` or write bd. Write your report to `~/reports/build-ipc-ctl.md`, then stop.
A question for the user goes in this terminal. No other worker runs.

## Constraints

- No new crate or feature, no flake input. No `pub` beyond `pub(crate)`. `#[expect]` with a reason, never `#[allow]`. `unsafe`
  only in `sys.rs`.
- `ipc.rs` is a critical module: zero missed mutants. The local `make mutants` can count a mutant as caught through an unrelated
  slow test (psh-5zi): check each `ipc.rs` mutant that the local run counts as caught outside the IPC tests by hand, as in I1.
- Plain `psh`, `psh -c`, scripts, `--agent` and restricted mode do not change. `make posix` stays yash-m1 4009/4009 and own all;
  smoosh, L2, L3, compat do not go down.
- Never print the environment or a secret. Never use `sudo`. Never use `pkill -f`. Scratch folders through `mktemp -d` only.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- Over the line budget, or a check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `ipc-ctl`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; the branch is pushed; the PR's CI is green.
- `make posix`, `make l2`, `make l3`, `make compat` once at the end, counts before and after in the report.
- The Proof cell of the checklist line "`psh --ctl` reload, set, event, query; changes apply at the prompt".
- A recording (docs/review.md): `docs/evidence/ipc-ctl.tape`: two panes; `psh --ctl set env`, `reload lua` that changes the
  prompt, and an `event` that a hook prints. Read the transcript end and the last frame yourself.
- The report gives red and green, the differences from this brief (if any), net source and test lines.
