# 0060: A login shell reads `/etc/profile`, and `-l` makes one

Status: accepted, 2026-12-20

## Context

0003 gave a login shell `~/.profile` only. On NixOS the whole `PATH` and environment come from `/etc/profile`
(`set-environment`), so a user who logs in to psh through login(1) or greetd (`argv[0]` `-psh`) gets
`PATH=/run/wrappers/bin` and no `git` or `nix`. Other systems hide the gap because their default `PATH` holds
`/usr/bin`. Sessions also start a login shell with `-l` (`$SHELL -l -c 'exec sway'`), which psh refused.

## Decision

- A login shell is one whose name starts with `-` (XCU `sh`), or one started with `-l` or `--login`.
- A login shell reads `/etc/profile`, then `~/.profile`, before every other startup file, as sh, dash and bash do.
  This holds in interactive and in script mode (`psh -l -c CMD`), as in dash and bash. A file that can not be read
  is passed over.
- No `~/.psh_profile`: `~/.profile` is the one user file of the login environment.
- `--pure`, `--agent` and restricted mode still read no startup file; a restricted login shell reads neither
  profile (0002, 0013). `--posix` changes nothing here.
- No `--noprofile`: `--pure` covers the need, and the lean rules ask for no option with one use.
- `psh -c CMD` without `-l`, which sshd runs for `ssh host cmd`, is not a login shell: it reads `~/.pshrc` up to
  its guard, as bash reads `.bashrc` there.
- A build with the feature `test-hooks` reads the file that `PSH_TEST_ETC_PROFILE` names instead of
  `/etc/profile`, so that tests do not depend on the machine.

## Consequences

| Mode | `/etc/profile` | `~/.profile` | `config.lua` | `~/.pshrc` |
|---|---|---|---|---|
| Interactive login | 1 | 2 | 3 | 4 (whole file) |
| Interactive | no | no | 1 | 2 (whole file) |
| Script login (`-l`, `-psh -c`) | 1 | 2 | no | 3 (until the guard) |
| Script (`-c`, file) | no | no | no | 1 (until the guard) |
| `--pure`, `--agent`, restricted | no | no | no | no |

- An error in `/etc/profile` acts as one in `~/.profile`: an interactive shell goes on, a script stops.
- `/etc/profile` adds its time to every login start (about 27 ms on NixOS).
