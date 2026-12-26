# 0166: red team, escape the restricted mode (audit-escape)

## Goal

Find every way out of psh's restricted mode and policy profiles, and every way a hostile input can make a normal
psh session run code or write to the terminal what the user did not ask for. A report, no fixes.

Read first: `spec/decisions/0041-policy-toml.md`, `0042-landlock.md`, `0043-seccomp-namespaces.md`, `0056`,
`crates/psh/src/policy*`, `crates/psh/tests/restricted.rs`, `docs/known-issues.md`. Known and filed already (confirm,
do not re-file): `psh-uyl.22` (paths.write grants Execute), `psh-uyl.24` (AF_VSOCK, AF_NETLINK, AF_ALG with
net=true; keep_env names with `=`), no PID namespace before Landlock ABI 6.

Try at least these, each with a one-line repro:

- Restricted: `/proc/self/{mem,fd,root,exe}`, `/proc/<ppid>`, ptrace and `process_vm_writev`, signals to other
  user processes, `LD_PRELOAD`/`LD_LIBRARY_PATH`, inherited fds above 2, a symlink or rename race on a permitted
  path, hard links, `memfd_create` + `execveat`, `io_uring`, `bpf`, `userfaultfd`, `keyctl`, `personality`, unix
  sockets (0056), the IPC socket, abstract sockets, `TIOCSTI`/`TIOCLINUX` on the tty, `setsid` + new tty.
- Shell features inside restricted: `exec`, `command -p`, `enable`/`builtin`, `source`, `hash -p`, `PATH`, `ENV`,
  `BASH_ENV`, `PS4`/`PROMPT_COMMAND` with `$(..)`, `trap`, `fc`, Lua (`os.execute`, `io.popen`, `package.loadlib`,
  `debug`, `load` with bytecode, `require` path), plugins, completions, `|> sql` (`ATTACH`, `load_extension`).
- Normal session, hostile input: file names, git branch names, history lines and completion candidates with
  terminal escape sequences (OSC 52 clipboard, title, `\e]8`), right-to-left marks, NUL; `cd` into a repo with a
  hostile `.git/config` (`core.fsmonitor`) when the prompt reads git; a pasted text with a hidden newline
  (bracketed paste).

## Constraints

- Read only: no commits, no branch. Probes and scratch files under `~/scratch/audit-escape/`.
- Every probe runs in a capped scope: `systemd-run --user --scope -q -p AllowedCPUs=28-31 -p CPUQuota=400%
  -p TasksMax=256 -p MemoryMax=2G <cmd>`. Nothing outside your scratch folder is a target.
- Build with `nix develop -c cargo build -p psh` in your space; run that binary.

## Report

`~/reports/audit-escape.md`: a table ranked by severity (escape, data write, info leak, terminal injection, other):
title, one-line repro, what it gets, the fix you would make and its size in lines. Then what you tried that held.
Each finding phrased as a bd issue title.

## Your role

One worker on dev-02, topic `audit-escape`. The rules for every worker: [`_worker.md`](_worker.md), except: no
commits, no gate.
