# 0043: The crate seccompiler, and the namespaces of restricted mode

Status: accepted, 2026-11-30. Adds details to 0013 and 0041.

## Context

0013 has three more layers: a filter of system calls (`seccomp`), no network (`net = false`) and a private `/tmp`
(`tmp = "private"`). Landlock (0042) gives none of them.

## Decision: the crate

`psh` depends on `seccompiler` 0.5.0, from rust-vmm (the project of Firecracker). License: Apache-2.0 OR BSD-3-Clause. Its one
dependency is `libc`, which was there; its feature `json`, which needs `serde`, is off. It has 3,815 lines of `src`, with its
tests and the code that is not compiled, in a package of 127 KiB. It is pure Rust, so the static musl builds need nothing more.
It has two `unsafe` blocks: `prctl` and `seccomp`.

Why not `libseccomp`: it is a C library, which each target, also the static musl ones, must build and link, and its crates are
bindings to it. Why not our own filter program: the jumps of the argument checks are the error-prone part, in a critical module.

`nix` gets its features `sched` (`unshare`) and `mount`.

## Decision: order

Once, at start, after the profile and its environment, before the shell reads or runs a command. The shell has one thread then.

1. The namespaces. Landlock forbids a change of the mounts, and the filter forbids `unshare` and `mount`.
2. Landlock (0042), so that a rule of `/tmp` names the private one.
3. The filter.

## Decision: namespaces

With `net = false` or `tmp = "private"` the shell makes a user namespace, where its effective user and group keep their numbers,
and in it:

- `net = false`: a network namespace. No interface is up, so no address can be reached, also not the loopback. A socket file
  (`/dev/log`) works. An abstract socket of the system can not be reached.
- `tmp = "private"`: a mount namespace, `/` private with all below it, and an empty `tmpfs` on `/tmp`: mode 1777, `nosuid`,
  `nodev`, 256 MiB and 65,536 files, so that it can not take all memory. `TMPDIR` is not changed. The shell then enters its
  current folder again by its path: a folder that is only in the real `/tmp` refuses the start, so that no relative path leads
  there.

With `net = true` and `tmp = "shared"` there is no namespace.

## Decision: the `default` filter

`default` is a list of calls that fail with `EPERM`; each other call runs. `off` is no filter. Each other name refuses the start
(`unknown seccomp list`). Named lists are later work and need a record. The filter sets `no_new_privs`, also without Landlock.

| Group | System calls | Reason |
|---|---|---|
| Kernel code | `init_module`, `finit_module`, `delete_module`, `kexec_load`, `kexec_file_load` | They change or replace the kernel. |
| Machine state | `reboot`, `swapon`, `swapoff`, `acct`, `quotactl`, `quotactl_fd`, `syslog` | They act on the whole system, or read the kernel log. |
| Clock | `settimeofday`, `clock_settime`, `clock_adjtime`, `adjtimex` | The time of the whole system. A read through `adjtimex` fails too. |
| Mounts and roots | `mount`, `umount2`, `open_tree`, `open_tree_attr`, `move_mount`, `fsopen`, `fsconfig`, `fsmount`, `fspick`, `mount_setattr`, `pivot_root`, `chroot` | They change what a path names, which can undo the private `/tmp`. |
| Namespaces | `unshare`, `setns`; `clone` with a `CLONE_NEW*` flag | A user namespace gives rights that reach much kernel code. |
| Other processes | `ptrace`, `process_vm_readv`, `process_vm_writev`, `pidfd_getfd` | They read or change a process of the user that has no layer. |
| Large kernel interfaces | `bpf`, `perf_event_open`, `userfaultfd`, `io_uring_setup`, `io_uring_enter`, `io_uring_register`; `ioctl` with `USERFAULTFD_IOC_NEW` (`/dev/userfaultfd`) | Common ways into the kernel. `io_uring` also does work that a filter of calls does not see. |
| Keys | `keyctl`, `add_key`, `request_key` | The keys of the user, outside each layer. |
| Files without a path | `open_by_handle_at` | It opens a file with no check of its folders. |
| Terminal input | `ioctl` with `TIOCSTI` or `TIOCLINUX` | It types into the terminal of the caller, which has no layer. |
| Persona | `personality` with a value that is not 0 (`PER_LINUX`) and not `0xffffffff` (a query) | It turns off protections such as address randomization. |
| Ports (x86_64) | `iopl`, `ioperm` | Access to the hardware. |
| Socket families | `socket` and `socketpair` with a family other than `AF_UNIX`, `AF_INET`, `AF_INET6` and `AF_NETLINK`; `socket` with `AF_NETLINK` and a protocol other than `NETLINK_ROUTE`, with `AF_INET` and the old type `SOCK_PACKET` (`AF_PACKET`), or with `AF_INET` or `AF_INET6` and the protocol 256 (`AF_SMC`) | `net` and `paths` do not limit them, and they reach much kernel code. libc and `ip` read the interfaces with `NETLINK_ROUTE`. 0056 has more rules for `AF_UNIX`. |

- `clone3` fails with `ENOSYS`: its flags are in memory, which a filter can not read, and libc then uses `clone`.
- Each call number from `0x40000000` fails with `ENOSYS`: these are the x32 calls of x86_64, which have the same architecture
  and other numbers than the table.
- A call of another architecture (a 32-bit program) kills the process: the crate checks this first.

## Decision: a layer that can not be made

`net`, `tmp` and `seccomp` have no `best-effort`. When the kernel or the host can not make a namespace (no unprivileged user
namespaces, also in a restricted shell that `seccomp = "default"` limits) or a filter, the start is refused with the layer in the
message. No part of the profile runs.

## Consequences

- The defaults of 0041 need a host with unprivileged user namespaces. A host without them needs `net = true` and
  `tmp = "shared"` in the profile.
- In a user namespace, the files and groups of other users show the overflow ID (`nobody`). The access of the user stays. A
  setuid program gets no more rights.
- A restricted shell that `seccomp = "default"` limits can start a second one only with `net = true` and `tmp = "shared"`.
- A shell of user 0 keeps its rights in the namespace. With `seccomp` and `landlock` both off, its programs can remove the
  private `/tmp`.
- There is no PID namespace: `/proc` lists the processes of the system. From a user namespace, the shell and its programs can not
  trace a process outside it, or reach files through its `/proc` entry.
- A descriptor that is open before the layers keeps working: the standard streams, because the shell closes each other one (0041).
- A program that needs another netlink protocol does not work with `seccomp = "default"`: libusb (`lsusb`), `ip xfrm`. `ss` falls back
  to `/proc/net`, so the filter does not hide the sockets of the host.
- SCTP and MPTCP stay open: they are IP, which `net` limits.
