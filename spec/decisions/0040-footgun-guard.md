# 0040: Footgun guard

Status: accepted, 2026-11-27. Adds the JSON error kind `guard` to 0012.

## Context

A few commands are wrong almost every time: a fork bomb, a recursive remove of `/`, a write to a mounted disk. A shell that a person or
an agent types into can refuse them before they run. The refusal changes the behavior of valid input, so it needs a mode, an override
and fixed rules. The guard stops mistakes. It is not a sandbox: restricted mode (0013) is.

## Decision

Modes:

- The guard is on in an interactive shell and under `--agent`.
- A script and `psh -c` without `--agent` run as before, unless `set -o guard` (or the option `-o guard`) turns it on.
- `--posix`, and `sh` as `argv[0]`, turn it off at the start. `-o guard` on the command line, and `set -o guard`, still turn it on.
  `set -o posix` in a running shell does not change it.
- `set -o` lists `guard` only when it is on, so the table of a default shell stays the same.
- Restricted mode is not part of this record.

Override:

- Per session: `set +o guard`, or the option `+o guard`.
- Per command: the word `unguarded` before it, a built-in as `command` is: `unguarded rm -rf /mnt/x/*`. The command, its redirections
  and all that it runs (a function, `eval`, a trap that runs in that time) have no check. `command unguarded` is the same. A function
  named `unguarded` wins over the built-in. Posix mode keeps the built-in.
- A function definition and the redirection of a compound command take no word before them: only `set +o guard` permits them.

A refused command does not run and has status 1. `set -e` applies as for any status. No redirection of the command is performed.

The message is `psh: guard: <rule>: <command>; use 'unguarded' to run it`. With `--json-errors` (and so under `--agent`) it is one error
line of 0012 with `"kind": "guard"`, the rule in `message`, the command in `command` and status 1. The line has no new field. For the
argument rules `command` is the expanded words; for a redirection and a definition it is the source text.

Rules. Each one reads the syntax tree, or the words after expansion and pathname expansion. There are no heuristics.

| Rule | Refused |
|---|---|
| `fork-bomb` | The definition of a function whose body calls that function as a command of a pipeline of two or more commands, or anywhere in a background list. |
| `rm-root` | `rm` with `-r`, `-R` or `--recursive`, also in a group such as `-rf`, and an operand that is a protected folder. `rm --no-preserve-root` with any operand. |
| `chmod-root` | `chmod`, `chown` or `chgrp` with `-R` or `--recursive` and an operand that is a protected folder. |
| `block-device` | `>`, `>>`, `<>`, `>\|`, `&>` or `&>>` to a block device; `dd` with `of=` a block device; a program `mkfs*` with an operand that is a mounted block device (`/proc/self/mounts`). |

- Protected folders: `/`, `/bin`, `/boot`, `/dev`, `/etc`, `/home`, `/lib`, `/lib64`, `/opt`, `/proc`, `/root`, `/sbin`, `/srv`, `/sys`,
  `/usr`, `/var`, and `$HOME`.
- An operand is taken from the working folder of the shell, and its `.`, `..`, repeated `/` and trailing `/` are removed by text, as
  `cd -L` does: `/tmp/..` is `/`, and `bin` is `/bin` in `/`. A symbolic link is not followed: `rm -r link` removes the link. A `..`
  after a name that is not a folder names nothing. An empty operand names nothing.
- The argument of `--reference` is not an operand. Without `--reference`, the first operand of `chmod`, `chown` and `chgrp`, when
  more follow and it does not start with `/`, is the mode or the owner: `chown -R root ./x` in `/` is not refused.
- The check reads the expanded words, so `rm -rf "$v"/` and `rm -rf "$v"/*` with an empty or unset `v` name `/` or the folders in it.
- A program is matched by its name or its path: `rm`, `/bin/rm`, `command -p rm`, `exec rm`. A function with that name is not a program.
- `fork-bomb` compares the first word of a command after quote removal: `"f"`, `'f'` and `\f` call `f`.

## Not covered

- A program that another program starts: `env rm`, `sudo rm`, `xargs rm`, `sh -c`, `find -delete`. Also a script that runs as a
  program, with or without `#!`.
- Paths that name a protected folder through a symbolic link.
- Short forms of long options, such as `--recurs` or `--ref`.
- `fork-bomb`: a call inside a compound command that is a stage of a pipeline (`{ f; } | { f; }`), because a walk such as
  `ls | while read d; do walk "$d"; done` ends. A call in a command substitution, through an expansion (`$f | $f`) or written as
  `$'...'` with escapes. Two functions that call each other.
- The test of a block device is a `stat` before the command: a path that changes after it is not seen. Where `/dev` has no node
  of a mounted device, the `mkfs` rule does not see the mount.

## Consequences

- `rm -rf ~` and `chown -R user "$HOME"` need `unguarded` in an interactive shell.
- `unguarded` is a new built-in name in all modes.
- A new rule, or a new protected folder, changes this record.
