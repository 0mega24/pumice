# 0056: UNIX sockets and signals in restricted mode

Status: accepted, 2026-12-09. Adds details to 0042 and 0043.

## Context

On Landlock ABI 3 to 8 (Linux 6.2 to 7.0) a program that a profile permits can `connect()` to each pathname UNIX socket of
the user: the IPC socket of an unrestricted shell (0014), which takes `set env PATH ...`, ssh-agent, the D-Bus session bus.
`ResolveUnix` (ABI 9, Linux 7.1) stops this, but the ruleset is best-effort, so it is dropped with no word on an older
kernel. The Landlock ruleset also had no scope, so a program could signal each process of the user, and connect to an
abstract socket of the host with `net = true`.

## Decision

- Scopes, always: `AbstractUnixSocket` and `Signal` (ABI 6, Linux 6.12). They are best-effort like the file rights.
- The `default` filter of 0043 also fails `socket` with domain `AF_UNIX` (`EPERM`) when Landlock is on (`best-effort` or
  `required`) and the kernel has an ABI below 9. `socketpair` with `SOCK_DGRAM` fails too: a datagram pair can connect again, to `/dev/log`.
  Stream and seqpacket pairs and descriptors that a program inherits keep working.
- The shell makes one unbound datagram socket at start, before the filter, and sends each syslog line (0042) through it. Its
  descriptor is held, so a script can not hand it to a program with `>&N`.
- No policy key is added.

## What still leaks

- Signals, below ABI 6 (before Linux 6.12).
- Everything, under `best-effort` on a kernel with no Landlock: the filter is not added there, because it would break
  programs and protect no file.
- With `seccomp = "off"`, below ABI 9.

## What breaks for the shell, before Linux 7.1

The filter is on the shell too. After `confine()` the shell can not make a UNIX socket: NSS lookups through nscd, sssd or
systemd-userdb (`~user`, `getpwnam`) fall back to files or fail, and `--ctl` as a child of the shell fails.

## What breaks for a permitted program, before Linux 7.1

Each program that makes a UNIX socket of its own: `syslog(3)`, journald, X11 and Wayland, ssh-agent, gpg-agent, D-Bus, the
docker CLI. `nscd` lookups fall back to files. The way out: Linux 7.1 or later, with the socket in `paths.write` (the kernel
then checks it by path), or `seccomp = "off"`, which also removes the protection.

## Consequences

- A profile that must reach one socket is a decision of the host: it needs a new kernel.
- The test row of the `unix` profile expects a refusal; on ABI 9 it must have no `write` rule for the socket.
