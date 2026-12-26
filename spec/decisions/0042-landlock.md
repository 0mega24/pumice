# 0042: The crate landlock, and the file access of restricted mode

Status: accepted, 2026-11-29. Adds details to 0013 and 0041.
Changed 2026-12-26: only `commands` and `paths.exec` give the right to execute.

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
| Each of `paths.read` | Read files, list folders. |
| Each of `paths.write` | All rights but execute: those of `read`, and write, truncate, make, remove, rename and link, `ioctl` on a device (ABI 5), connect to a socket file (ABI 9). |
| Each of `paths.exec` | Execute and read files. |
| The file of each `commands` line, links resolved | Execute and read that file. A `path` that is not a regular file gives nothing. |
| What the kernel starts with a file of `commands` or a file in `paths.exec` | Execute and read: the interpreter of its `#!` line, the interpreter of that one, and the ELF loader (`PT_INTERP`). |
| The socket of syslog | Connect to it (ABI 9), so that the log of each command goes on. |

- A path that can not be opened, such as one that does not exist, gives nothing.
- The shell adds no other path. The profile lists the shared libraries (`/usr/lib`, `/nix/store`), the scripts that the shell
  reads, and each file that a program or the shell opens: `/dev/null` for
  a background job, `/etc/passwd` for `~user`.
- A here-document needs the temporary folder in `paths.write`: `/tmp`, or the `TMPDIR` that `env.keep` keeps. `env.set` does not
  move the folder of the shell.
- A descriptor that is open before the call keeps working: Landlock checks only an open. So the shell closes those of its launcher
  first (0041), and only the standard streams are left.
- No network right and no scope (ABI 4 and 6): `net` is a later layer (0013).

## Decision: execute

A user who can write a file must not get a program by that, or the list `commands` means little: `env`, `sh` or `git` would start the
copy. Rights add up over the parent folders and over the lists, and both `from_read` and `from_all` of the crate have Execute, so it
is taken out of `paths.read` and of `paths.write`.

- What needs the right was found by trial, with programs of the Nix store, Debian 12 and Arch, on Linux 6.18. The kernel opens the
  program, the `#!` interpreter and the ELF loader to execute them, so each needs Execute and read. The loader opens the shared
  libraries to read only.
- The shell finds the interpreter and the loader in the file itself, so that a line of `commands` is enough to start it. It adds only an
  absolute path: a relative one would let the current folder choose the program. It reads 64-bit little-endian ELF files, the format of
  each target of `psh`.
- `paths.exec` is for the programs that a command starts: `git-core`, the ssh of `rsync`. It gives no name that the shell runs.
  A folder of it gives nothing for the loaders of the programs in it; most often a command has the same one.
- A program of `commands`, or an interpreter or loader that the shell adds for either list, that is in `paths.write` refuses the start at
  each level: the user could replace it, or choose the interpreter. So does an entry of `paths.exec` that is inside, equal to or above one of
  `paths.write`. The check is for the selected profile, as the check of links (0013): in the paths of another profile, the link of one user
  could stop the shell of each other user. So it does not see that one profile writes what another profile of the same user executes.
- The way to a program counts, not only its place: the walk keeps each folder that it was in, also one that it left by a link or by `..`. A link
  in `paths.write` to a program elsewhere would let the user choose another one, with Landlock off also in the same session. An entry of
  `paths.exec` follows no link of a user, so its place is enough. Two paths that end at a missing part are compared by the missing parts too, but
  `none/../../w/tool` with no `none` is not seen as a path through `w`: it gets no right, and only without Landlock can the user make `none` later.
- A walk that fails refuses the start, with the path and the reason of the system. Only a path that the kernel can not follow (`ENOENT`, `ENOTDIR`,
  `EACCES`, `ELOOP`) is a missing program, and the folders on the way to it still count. The rule of a program is made during its walk, so the
  number of `commands` does not meet the limit of open files.
- The walk opens each part as a folder first, because only that mounts what an automount has there. The mount namespace of a private `/tmp` does not get
  the mount, so there such a program is missing at the first start and works at the next one.
- Each path is walked once. The check compares the device and the inode of each folder on that walk, and the rule is built from the file that it
  opened. So a second name of a written folder, a rename or a new link does not give both rights at the start. A folder that is mounted from
  below a written one does: the walk to the mount does not meet the written folder. A rule stays with its folder: a user who can rename the folders of
  both lists from outside the profile can move the written one below the one of `paths.exec` later, and then rights add up there.
  Keep the parents of `paths.exec` out of the hands of the user.
- When the shell can not start a listed program and its mode permits it, the message names `paths.exec`.

Not covered, because Landlock has no right for a file that is mapped or that has no path:

- An interpreter that a profile permits runs a script that the user wrote.
- A permitted program that starts others can run `ld-linux.so ./copy`, because the loader has Execute, or set `LD_PRELOAD`. An option can
  load a library too, such as `PKCS11Provider` of ssh.
- A program in a memfd runs. An interpreter can make one, and a launcher can give one as standard input.

With `landlock = "off"` two interpreters are not checked, and Landlock would refuse both: a relative one (`#!./sh`), which the current
folder chooses, and the one of a script that the user can execute but not read.

A hard link is not covered either: a program that the user owns and that has a second name in `paths.write` can be replaced. A refusal of each file with
two links would refuse a Nix store that is optimised.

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

- A profile whose command starts another program needs `paths.exec`; before, `paths.read` was enough.
- A profile that was good without the layer can need more `paths`: the default level is `required`.
- Landlock does not limit `stat`, `chdir`, `chmod`, `chown` or the times of a file.
- The footgun guard reads `/proc/self/mounts`; a profile that does not list it loses the check of mount points.
- With ABI 9, after the syslog daemon makes a new socket, a shell that runs can not reach it: its later lines are lost.
