# Modes

One `psh` binary behaves in five ways, and it picks the way from how you start it. Each mode exists because one
of these readers needs something different: a person at a prompt, a script, a strict POSIX check, a program that
drives the shell, and a user who may do only a few things.

![The same shell as a script, in posix mode, as an agent, restricted and interactive](demo/features/modes.gif)

| Mode | Start it with | Reads | What it is for |
|---|---|---|---|
| Interactive | `psh` at a terminal | `config.lua`, then all of `.pshrc` | You: highlighting, menus, history, Lua, plugins |
| Script | `psh file`, `psh -c`, a pipe | `.pshrc` up to its guard | Scripts: POSIX results, your `PATH`, no prompt setup |
| POSIX | `--posix`, or the name `sh` | as a script | Checking that a script runs in any `sh` |
| Agent | `--agent` | nothing | Programs: strict defaults, JSON errors, a trace, limits |
| Restricted | `--profile`, `--restricted`, `rpsh-NAME` | root-owned policy only | A user or a key that may run a few things |

## Interactive

This is the shell you live in. `config.lua` sets the prompt, keys, hooks, completions and plugins, then `.pshrc`
runs whole. The guard of `rm -rf /` is on, and `|>` draws tables.

**Why it matters:** none of it can leak into a script. A script never reads `config.lua`, never loads a plugin, and
stops at the guard of `.pshrc`, so your prompt code cannot change what a script does.

## Script

A file, `-c`, or a pipe. The extensions of bash and zsh work, and `.pshrc` runs only up to its guard, so `PATH`
and `EDITOR` are there and your aliases are not.

![Each startup file prints a line, so the order in each mode is visible](demo/startup.gif)

**Why it matters:** a script gives the same result for you, for cron and for a coworker. The extensions never change
what a valid POSIX script does.

## POSIX

`--posix`, or a shell started under the name `sh`, turns every extension off. Arrays, `[[`, brace expansion and `|>`
fail as they would in dash.

![Brace expansion and arrays work by default, and --posix turns them off](demo/features/posix-mode.gif)

**Why it matters:** a script with `#!/bin/sh` must run on systems where `sh` is dash or busybox. Test it with
`psh --pure --posix` and a bash habit shows up as an error now, not on the server later.

## Agent

`--agent` is script mode for programs: no startup file, `errexit`, `nounset` and `pipefail` on, one JSON line for
each error, a trace on request, and limits on time and output.

![psh --agent stops at the first failure and writes one JSON line for each error](demo/features/agent-errors.gif)

**Why it matters:** a coding agent or a CI step must not depend on your dotfiles, must stop at the first failure,
and must be able to read why it stopped. Agent mode is not a sandbox: for that, combine it with a restricted profile.

## Restricted

A profile in `/etc/pumice/` lists the programs, the folders and the variables, and kernel layers (Landlock, seccomp,
no network, a private `/tmp`) hold the programs to it too.

![The profile, then ls and grep work, and cat /etc/passwd and ls .. are refused by the kernel](demo/features/restricted-profile.gif)

**Why it matters:** an ssh key for backups, a kiosk user or an agent sandbox gets exactly what the profile lists.
The user cannot change it, because only root-owned files count, and a bad file stops the start instead of giving a
looser shell.

## Tables or JSON

Output follows its reader too: the same `|>` pipeline draws a table on a terminal and writes JSON lines into a pipe
or a file.

![One pipeline as a table, then as JSON lines through cat and into a file, then as TSV](demo/features/data-output.gif)

More: [Getting started](getting-started.md#the-three-files), [Scripting](scripting.md#posix-first),
[Agent mode](agent.md), [Restricted profiles](restricted.md) and [Data and SQL](data.md).
