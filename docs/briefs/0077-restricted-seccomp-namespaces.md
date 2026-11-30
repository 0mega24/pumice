# 0077: restricted mode, seccomp and namespaces (M5 R3b)

bd: psh-0tq.1

## Goal

The last layers of restricted mode (spec/decisions/0013, 0041, 0042; R1 to R3a are merged): `layers.seccomp`, `layers.net` and
`layers.tmp`. After this slice a profile is enforced as 0013 says, and M5 can close.

Write decision record `spec/decisions/0043-seccomp-namespaces.md` first, in one `docs(spec)` commit: the seccomp crate (the user
approved one; `seccompiler` of rust-vmm is pure Rust and builds for static musl, no C library: give its version, size,
dependencies, license, and why not `libseccomp`), the `nix` features `sched` and `mount` (the user approved them), the default
deny list with a reason for each group, the order of the layers, and what happens on a kernel or host that can not make a layer.
Change 0013 and 0041 in a sentence if they need it.

## Design

1. Order, once at start, after the profile and the environment (R2b), before the shell reads or runs any command:
   namespaces, then Landlock (R3a; Landlock forbids mount changes after it), then seccomp (it can forbid `unshare` and `mount`).
2. `net = false` (the default): a new user namespace (the uid and gid map to themselves, not to 0) and a new network namespace,
   with no interface up. Sockets to the network fail; socket files (`/dev/log`) still work. `net = true`: no network namespace.
3. `tmp = "private"` (the default): in the same user namespace a new mount namespace, `/` made private recursively, an empty
   `tmpfs` on `/tmp` (mode 1777, a size limit that 0043 chooses). `TMPDIR` is not changed. A here-document then works with
   `/tmp` in `paths.write` and writes nothing to the real `/tmp`. `tmp = "shared"`: no mount namespace.
   The Landlock rules are made after the mount, so a `/tmp` rule names the new `tmpfs`.
4. `seccomp`:
   - `"default"` (the default): a deny list that returns `EPERM`, for x86_64 and aarch64 (the static targets). Groups, at least:
     kernel modules and `kexec`, `reboot`, swap, clock changes, `mount` and the new mount API, `pivot_root`, `chroot`, `unshare`,
     `setns`, `clone` and `clone3` with namespace flags (`clone3`: `ENOSYS`, so libc falls back to `clone`), `ptrace`,
     `process_vm_readv`/`writev`, `bpf`, `perf_event_open`, `userfaultfd`, `keyctl`, `add_key`, `request_key`, `io_uring_*`,
     `open_by_handle_at`, `ioctl` `TIOCSTI` and `TIOCLINUX` (terminal input injection), `personality` other than the default,
     `acct`, `quotactl`, `syslog`, `iopl`, `ioperm`. 0043 gives the final list; keep it a plain table in the code.
   - `"off"`: no filter.
   - Any other name: the start refusal of R1 (`unknown seccomp list`). Named lists are later work (write it in 0043).
   - A filter needs `no_new_privs`; R3a sets it already when Landlock is on, set it here too.
5. Levels: there is no `best-effort` for these keys. When the kernel or the host can not make a layer the profile asks for (no
   unprivileged user namespaces, no seccomp), the shell refuses to start with the R1 refusal, naming the layer. Fail closed.
6. Not in R3b: named seccomp lists, the network rights of Landlock, a policy `match` that turns on restricted mode for a plain
   `psh`.

## Red first

One commit with rows only, each failure quoted in the report. Extend the table in `crates/psh/tests/restricted.rs` through its
helpers and the test root (the R3a fixtures set `landlock = 'off'` where the layer is not the subject; do the same for the new
layers where it fits): with `net = false`, a listed program can not connect to a TCP port on the loopback that the test opens
outside the shell, and with `net = true` it can; with `tmp = "private"`, a file written to `/tmp` by a listed program is not in
the real `/tmp` after the shell ends, and a file in the real `/tmp` is not seen; with `seccomp = "default"`, a listed program that
calls a denied system call gets `EPERM` (pick a program of the dev shell that makes one, for example `unshare -U true` or
`chroot`), and with `"off"` the call is made; an unknown list name refuses the start. Unit rows in `policy/tests.rs` only where the
black-box test can not reach (the arch table).

Then one `feat(restricted)` commit.

Budget: 200 source lines net (the deny table not counted, give it apart), 100 Rust test lines net. Over it: stop and ask with the
numbers from `git diff --numstat origin/main -- crates`.

## Files to read

- AGENTS.md; docs/review.md; docs/roadmap.md "M5 slices"; spec/decisions/0002, 0006, 0007, 0013, 0028, 0041, 0042
- `crates/psh/src/policy.rs` (the R3a layer and its start call), `main.rs` (start order), `sys.rs`, `Makefile` (how the mutants
  jail finds out if the host can make a user namespace), `.github/workflows/ci.yml` (read only), `crates/psh/tests/restricted.rs`,
  `crates/psh/tests/common/mod.rs`, `deny.toml`

## Your role: one worker on dev-02

One worker, in the `tdm` space `restricted-seccomp` on dev-02, branch `restricted-seccomp`. Start no other agents. Commit and push
the branch at each green step; never push `main`. Do not run `bd sync` or write bd. Write your report to
`~/reports/build-restricted-seccomp.md`, then stop. A question for the user goes in this terminal. No other worker runs.

## Constraints

- The seccomp crate and the two `nix` features go in through `cargo add` (Cargo.lock only through cargo); `make deny` must pass.
  No other crate or feature, no flake input. No `pub` beyond `pub(crate)`. `#[expect]` with a reason, never `#[allow]`.
  `unsafe` only in `sys.rs`.
- The static musl builds must still build: run `nix build .#psh-static-x86_64` once; say in the report how aarch64 is covered.
- CI: the new rows run on the self-hosted CI runners. The Makefile does not make the mutants jail in CI, so the runners may lack
  user namespaces. If a row fails there for that reason, do not skip or weaken it: stop and ask the user in this terminal (a CI
  change needs the user's word). Push early so the PR's CI tells you soon.
- Zero missed mutants in the critical modules. `make mutants` runs only in its PID-namespace jail (the Makefile does this).
- Plain `psh`, `psh -c`, scripts and `--agent` do not change. `make posix` stays yash-m1 4009/4009 and own all; smoosh, L2, L3,
  compat do not go down.
- Each test row that uses the test root is `#[cfg(debug_assertions)]`, with the constants it uses; run `nix build .#psh` before
  you report.
- Never print the environment or a secret. Never use `sudo`, never write under `/etc`. Never use `pkill -f`. A test port is port
  0 (the kernel picks it), on the loopback only.
- Scratch folders through `mktemp -d` only, removed with `rm -rf "${d:?}"`.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- Over the line budget, or a check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `restricted-seccomp`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"`, `nix build .#psh`
  and `nix build .#psh-static-x86_64` pass; the branch is pushed; the PR's CI is green.
- `make posix`, `make l2`, `make l3`, `make compat` once at the end, counts before and after in the report.
- The Proof cell of the checklist line "Restricted: Landlock, seccomp, network and private tmp layers" (now whole).
- docs/known-issues.md: the restricted line of R2b (the kernel layers come in R3) goes, or says what is still open.
- A recording (docs/review.md): `docs/evidence/restricted-seccomp.tape` with the settings of `restricted-landlock.tape`, on a
  debug build with the test root: a network connect that fails, a private `/tmp`, a denied system call. Read the transcript end
  and the last frame yourself.
- The report gives red and green, the crate and its numbers, the final deny list, the differences from this brief (if any), net
  source and test lines (the deny table apart).
