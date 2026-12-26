# 0013: Restricted profiles

Status: accepted, 2026-11-15. Changed 2026-11-27: the file order, the checks, the `match` keys and the defaults are in 0041.

## Context

Restricted mode serves ssh forced commands, LLM agent sandboxes, kiosk users, guest ssh and non-interactive
ssh commands. Each needs different limits.

## Decision

Policy files: `/etc/pumice/restricted.toml` and `/etc/pumice/restricted.d/*.toml`, root-owned (0002).

Profile selection, first match wins:

1. `--profile NAME` (for `command="psh --profile NAME"` in `authorized_keys`).
2. argv[0] `rpsh-NAME`.
3. A `match` rule: user, group, ssh or not (`SSH_CONNECTION`), a terminal or not, `SSH_ORIGINAL_COMMAND` set or
   not.
4. No match: the shell refuses to start.

Schema:

```toml
[profile.backup]
match = { user = ["backup"], ssh = true }
interactive = false
commands = [{ path = "/usr/bin/rsync", args = ["--server", "*"] }]
pipes = false
paths = { read = ["/srv/data", "/usr/lib", "/lib64"], write = ["/dev/null"] }
env = { keep = ["LANG"], set = { PATH = "/usr/bin" } }
layers = { landlock = "required", seccomp = "default", net = false, tmp = "private" }
```

Rules in every profile:

- Commands only from `commands`, matched by absolute path and argument patterns.
- No functions, aliases, Lua, `exec`, `eval`, `source`, subshells or command substitution.
- No redirections, unless the profile lists paths for them.
- `cd` only inside `paths.read`.
- No change to `PATH`, `ENV`, `SHELL`, `BASH_ENV`, `LD_*` or `IFS`.
- `SSH_ORIGINAL_COMMAND` is parsed by `psh-syntax` as plain words only (no expansion), then checked against
  `commands`.

The shell refuses a construct at the point where it would run, so in code from every source: the construct does not run, its command has
status 1 and one line says what is not allowed, and the shell goes on with the next command, as for a command that is not found.

Layers, set for each profile:

- `landlock`: `off`, `best-effort` or `required`. The file system access is limited to `paths`, and only `commands` and `paths.exec`
  give the right to execute. Child processes inherit it. The shell adds no path for the libraries or devices: the profile lists them (0042).
- `seccomp`: `off` or `default` (a deny list of dangerous syscalls). Named lists are later work (0043).
- `net = false` and `tmp = "private"` use user and network/mount namespaces.
- If a `required` layer is not available on the kernel, the shell refuses to start.

Each command is logged to syslog with the profile name, user and argv.

## Links in listed paths

At start, the shell walks each path of `paths.read`, `paths.write` and `paths.exec` one part at a time, and refuses to start when a
part is a symbolic link: a user who can change the link would choose what the rule opens. A link is followed only
when root owns it and root owns its folder and no one else can write that folder, so `/bin` and `/lib` (links to
`/usr` on Artix and Arch) work. A part that does not exist ends the walk.

The walk is before the namespaces of `net` and `tmp`. In them each file of root has the owner 65534, as the files of each other user have, so a
link of root could not be told from another. The rule is built from the file that this walk opened. A path in `/tmp` is walked again in the
private `/tmp`, and there each link is refused.

## Consequences

- seccomp and namespaces need crates. They are added with their own records.
- The NixOS module writes profiles to `/etc/pumice/restricted.d` (0018).
