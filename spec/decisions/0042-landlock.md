# 0042: The crate landlock, and the file access of restricted mode

Status: accepted, 2026-11-29. Adds details to 0013 and 0041.

## Context

0013 limits the file access of a restricted shell to `paths`, also for the programs that it starts. Only the kernel can do that.
Landlock is the Linux interface for it: a process gives up rights, its children inherit that, and no process can get them back.
A kernel has one ABI version, and a later ABI knows more rights.

## Decision: the crate

`psh` depends on `landlock` 0.4.8, from the authors of Landlock. License: MIT or Apache-2.0, for it and each new dependency.

New dependencies (lines of `src`): `landlock` 7,254 (with its tests), `enumflags2` 1,579, `enumflags2_derive` 355, `thiserror` 466,
`thiserror-impl` 2,468, and `syn` 2.0.119 50,120, which only the macros of `enumflags2` use while they compile. `libc`,
`proc-macro2` and `quote` were there. `landlock` and `enumflags2` have `unsafe` code.

Why not raw system calls in `sys.rs`: they need `unsafe` code of our own in a critical module, the layout of each kernel
structure, and a table of the rights of each ABI that must follow the kernel. The crate has these and says what the kernel can do.

## Decision: when

Once, at start: after the profile is selected and its environment is made, before the shell reads a script or runs a command. The
shell has one thread then, and each child inherits the layer. The kernel also sets `no_new_privs`: a setuid or setgid program
gets no more rights.

## Decision: rights

The shell handles each file system right of ABI 10, the highest that the crate knows. A right that the kernel does not know is
left out. What is not given here is refused.

| Path | Rights |
|---|---|
| Each of `paths.read` | Execute files, read files, list folders. |
| Each of `paths.write` | All rights: those of `read`, and write, truncate, make, remove, rename and link, `ioctl` on a device (ABI 5), connect to a socket file (ABI 9). |
| The file of each `commands` line, links resolved | Execute and read that file. A `path` that is not a regular file gives nothing. |
| The socket of syslog | Connect to it (ABI 9), so that the log of each command goes on. |

- A path that can not be opened, such as one that does not exist, gives nothing.
- The shell adds no other path. The profile lists the shared libraries and the dynamic loader (`/usr/lib`, `/nix/store`), the
  scripts that it runs and the interpreters of their `#!` lines, and each file that a program or the shell opens: `/dev/null` for
  a background job, `/etc/passwd` for `~user`.
- A here-document needs the temporary folder in `paths.write`: `/tmp`, or the `TMPDIR` that `env.keep` keeps. `env.set` does not
  move the folder of the shell.
- A descriptor that is open before the call keeps working: Landlock checks only an open. So the shell closes those of its launcher
  first (0041), and only the standard streams are left.
- No network right and no scope (ABI 4 and 6): `net` is a later layer (0013).

## Decision: levels

| `landlock` | Behavior |
|---|---|
| `off` | No layer. |
| `best-effort` | What the kernel knows is applied. A kernel without Landlock starts the shell with no layer and no message. |
| `required` | The kernel must have ABI 3 (Linux 6.2) or later. Else the start is refused: `landlock is not available`. |

- A system call that fails on a kernel with Landlock (for example, a 17th layer) refuses the start, also with `best-effort`.
- A partial enforcement is a refusal for `required` only below ABI 3. Before ABI 3 a program can truncate a file outside
  `paths.write`, so the write limit has a hole. The rights of later ABIs (`ioctl` on a device, socket files) are narrower, and a
  `required` that asks for all of them refuses each kernel before Linux 7.1. They apply where the kernel has them.

## Consequences

- A profile that was good without the layer can need more `paths`: the default level is `required`.
- Landlock does not limit `stat`, `chdir`, `chmod`, `chown` or the times of a file.
- The footgun guard reads `/proc/self/mounts`; a profile that does not list it loses the check of mount points.
- With ABI 9, after the syslog daemon makes a new socket, a shell that runs can not reach it: its later lines are lost.
