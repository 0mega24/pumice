# Restricted profiles

This chapter is for administrators. Restricted mode turns `psh` into a shell that can run a short list of programs and
nothing else. Use it for an ssh forced command, an agent sandbox, a kiosk user or a guest.

```console
$ psh --profile backup -c 'cat /srv/data/a.txt'
hello
$ psh --profile backup -c 'rm x'
psh: restricted: rm is not allowed
```

![Agent mode and a restricted profile that runs cat but refuses a pipeline, a command substitution and a read of
/etc/passwd](img/locked-down.gif)

The idea: **the policy belongs to root, and the user cannot change it.** The shell reads only root-owned files, never
`~/.pshrc`, `config.lua` or a plugin, and `set +r` is an error. Nothing the user writes can widen the profile.

## Turn it on

Restricted mode starts in one of three ways, decided once from the command line before any file is read:

| How | Example |
|---|---|
| `--profile NAME` | `command="psh --profile backup"` in `authorized_keys` |
| The shell is started as `rpsh` or `rpsh-NAME` | `chsh` to a link called `rpsh-guest` |
| `--restricted` | The profile is chosen by its `match` rules. |

A plain `psh` never becomes restricted by itself. If no profile fits, the shell refuses to start.

## The policy files

![A drop-in profile works; a group-writable file and a duplicate profile stop the start](img/features/restricted-dropins.gif)

The shell reads `/etc/pumice/restricted.toml`, then every `*.toml` in `/etc/pumice/restricted.d/`, in byte order. Each
file and each folder must be a real file or folder (no link) owned by root, and nobody else may write to it. One bad
file, one unknown key or a profile name that two files define stops the start, so a typo never gives a looser shell.

`share/pumice/examples/restricted.toml` of the package lets a `backup` user run `rsync` and nothing else:

```toml
[profile.backup]
match = { user = ["backup"] }
commands = [{ path = "/usr/bin/rsync", args = ["*"] }]
paths = { read = ["/srv/backup"], write = ["/srv/backup"] }
layers = { landlock = "required" } # the shell does not start without Landlock
```

A key that a profile leaves out has the **strictest** value: not interactive, no command, no pipe, no path, no
variable, `landlock = "required"`, `seccomp = "default"`, no network, a private `/tmp`.

| Key | Meaning |
|---|---|
| `match` | Which users get this profile: `user`, `group` (lists of names), `ssh`, `tty`, `ssh_command` (booleans). All given keys must hold. |
| `interactive` | Allow a prompt. A profile that is not interactive needs `-c` or a script file. |
| `commands` | The allowlist. `path` is the program; `args` is a list of patterns, one for each argument. A last `"*"` takes any number more. |
| `pipes` | `true` allows `a \| b`. |
| `paths.read`, `paths.write` | The folders and files the profile may read and write. Redirections to them are allowed. |
| `env.keep`, `env.set` | The only variables that the shell and its programs have. |
| `layers` | The kernel limits below. |

A profile is chosen by the first hit of: `--profile`, the name after `rpsh-`, the first profile whose `match` holds.

## What the shell refuses

![Other programs, redirections, pipes, cd, command substitution, PATH and functions are refused](img/features/restricted-refusals.gif)

Whatever the profile, these never run: functions, aliases, Lua, `exec`, `eval`, `source`, subshells, command
substitution, and a change to `PATH`, `ENV`, `SHELL`, `BASH_ENV`, `LD_*` or `IFS`. `cd` works only inside `paths.read`.
A refusal is one line, the command gets status 1, and the shell goes on with the next command.

The options `--ctl`, `--init-config`, `--update-completions` and `--trace` act for the user outside the profile, so a
restricted shell that gets one does not start.

A profile that lists `cat` and `ls`, and reads one data folder, answers like this (the paths are shortened):

```console
$ psh --profile backup -c 'cat /srv/data/a.txt'
hello
$ psh --profile backup -c 'cat /etc/passwd'
cat: /etc/passwd: Permission denied
$ psh --profile backup -c 'cat /srv/data/a.txt | cat'
psh: restricted: a pipeline is not allowed
$ psh --profile backup -c 'x=$(cat /dev/null)'
psh: restricted: command substitution is not allowed
$ psh --profile backup -c 'cat /srv/data/a.txt > out'
psh: restricted: a redirection of out is not allowed
$ psh --profile backup -c 'rm x'
psh: restricted: rm is not allowed
$ psh --profile backup -c 'PATH=/tmp'
psh: restricted: a change of PATH is not allowed
$ psh --profile nope -c 'cat'
psh: restricted: no profile `nope`
```

A program matches a `commands` line when the file that the command search finds and `path` are the same file, **and**
the command word and `path` have the same base name. This stops a link called `cat` that points at another program, and
it makes the lines work on systems where one multi-call file (coreutils, busybox) holds many programs.

For ssh, the shell takes `SSH_ORIGINAL_COMMAND`, parses it as plain words (no expansion) and checks it against
`commands` before anything runs. A command with `$`, a backquote, a glob, a redirection or an operator is refused.

Each command goes to syslog (`authpriv.info`) with the profile, the user and the words, before it runs and whether it
was allowed. The log is a record, not a layer: if `/dev/log` is missing, the command still runs.

## What the shell takes from its launcher

A restricted shell starts clean, whatever starts it and whatever the layers are:

- **Descriptors:** only standard input, output and error. Each other descriptor is closed before the policy is read, also one
  that the launcher passes on purpose (`3<file`, a make jobserver): the profile decides what the shell reaches. If they
  cannot be closed (Linux before 5.11), the shell refuses to start. A script names only the standard streams and the
  descriptors that its own redirections open: each other number is `bad fd number`, and a program does not inherit it. Use
  numbers below 100: the shell keeps its own descriptors, such as the one for syslog, at 100 and above. With `/proc` in
  `paths.read`, the programs of the profile see the descriptors of the shell in `/proc/PID/fd` and can open some of them.
- **Environment:** only the variables that `env.keep` names, then those of `env.set`. Nothing else is left in
  the memory of the shell, which `/proc/PID/environ` shows a part of.

So a script is a file in `paths.read` or the text of `-c`. `psh --profile backup /dev/fd/3` and
`psh --profile backup <(...)` do not run, and `--trace-fd` takes only a standard stream (0, 1 or 2).

> [!WARNING]
> `LD_PRELOAD` and `LD_LIBRARY_PATH` of the launcher load code into `psh` before its first line, so no profile can stop
> them. Who can set them: the program that starts the shell, and for ssh a user whose server allows it
> (`PermitUserEnvironment`, or an `AcceptEnv` that matches them; both are off by default). Where the launcher is not trusted,
> use the static binary: it has no dynamic linker. The programs of a profile never get these variables from the launcher.

## The kernel layers

![No network, a private /tmp, and Landlock refusing /etc/passwd](img/features/restricted-layers.gif)

The rules above are checks in the shell. The layers add limits that the kernel enforces, also on the programs that run:

| Layer | Values | What it does |
|---|---|---|
| `landlock` | `off`, `best-effort`, `required` | The shell and its children can only touch the files in `paths`. |
| `seccomp` | `off`, `default` | A deny list of dangerous system calls and of unusual socket families. |
| `net` | `false` | A network namespace with no network. |
| `tmp` | `"private"` | A private `/tmp` that no other process sees. |

Landlock lists the paths **exactly**: the shell adds nothing for libraries, the dynamic loader or devices, so a profile
names `/nix/store` or `/usr/lib` itself, and `/dev/null` when programs need it. A path part that is a symbolic link is
refused at start unless root owns it and its folder, so `/bin` and `/lib` as links to `/usr` still work. Because `tmp`
is private, the current folder cannot be under `/tmp`.

> [!WARNING]
> `required` means what it says: if the kernel has no Landlock, the shell refuses to start. `best-effort` starts
> with whatever the kernel gives, and that choice is yours.

### Socket families

The `default` filter of `seccomp` leaves a program IPv4, IPv6, UNIX sockets (see below) and the netlink protocol that lists
interfaces and routes. `getent`, `curl`, `ssh`, `ip addr` and `ip route` work as before. Each other family is refused, such as
`AF_VSOCK`, `AF_ALG`, `AF_PACKET` and `AF_SMC`, and so is each other netlink protocol. `net = false` still decides whether there
is a network at all.

This breaks programs that need another netlink protocol: `lsusb` and others that use libusb, and `ip xfrm`. `ss` prints one
error and then reads its list from `/proc/net`: the filter does not hide the sockets of the host. Only `paths` (no `/proc`) and
`net = false` do.

### UNIX sockets and signals

With Landlock on, a permitted program cannot signal a process outside the profile, or connect to an abstract socket outside
it (Linux 6.12 or later). On a kernel before 7.1 the `default` filter of `seccomp` also refuses `socket(AF_UNIX)`: otherwise a
program could connect to any socket file of the user, such as the control socket of another `psh`, ssh-agent or the D-Bus
session bus. A stream or seqpacket `socketpair` still works; a datagram pair does not.

This breaks a program that makes a UNIX socket of its own: `syslog(3)`, journald, X11 and Wayland, ssh-agent, gpg-agent,
D-Bus and the docker CLI. The way out is Linux 7.1 or later, which checks the socket by path (list it in `paths.write`), or
`seccomp = "off"`, which gives up the protection.

## NixOS

The NixOS module writes each profile as a root-owned file in `/etc/pumice/restricted.d`. An option in
`programs.pumice.restricted.profiles` is the body of `[profile.NAME]`:

```nix
programs.pumice = {
  enable = true;
  restricted.profiles.backup = {
    match.user = [ "backup" ];
    commands = [
      { path = "/run/current-system/sw/bin/rsync"; args = [ "*" ]; }
    ];
    paths.read = [ "/srv/backup" "/nix/store" ];
    paths.write = [ "/srv/backup" ];
  };
};
```

The module also puts `psh` in `/etc/shells`. It writes copies with mode 0644 and owner root, not links, because the
shell refuses a link.
