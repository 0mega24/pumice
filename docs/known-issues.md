# Known issues

Gotchas and open problems. Remove an entry when it is fixed.

- Restricted mode has no PID namespace and no Landlock scope: a permitted program can send a signal to another process of the
  user.
- The name `psh` is also used by the Perl Shell (Debian/Ubuntu package `psh`). Distro packages can collide.
  See spec/decisions/0005.
- `a |> b` is valid POSIX today (pipe into an empty command that creates file `b`). `--posix` must turn off
  `|>`. See spec/decisions/0004.
- `make posix` against a shell that hangs costs 10 s for each case (dash: 16 minutes). Use
  `PSH_POSIX_SUITES=own` while you work.
- The nix dev shell `sh` is bash. Tests that start `sh` get dash through `PATH` in `tests/posix/run.sh`.
- `hc run -- <cmd>` starts `<cmd>` with SIGHUP, SIGINT, SIGUSR1, SIGUSR2 and SIGTERM blocked (SigBlk 0x4a03,
  from herdr-core). A SIGTERM timeout (`timeout`, cargo-mutants, nextest) then does not stop a hung test.
  The templates clear the mask; a plain command must use the helper:
  `hc run --bg --rm --name test-<id> -- ~/.config/herdr-core/sigclear <cmd>`.
- A script (file, `-c` or standard input) that is not valid UTF-8 is rejected, because `psh-syntax` takes
  `&str`.
- Run `make posix-record` on dev-02 only. The smoosh test `semantics.errexit.carryover` needs `/bin/echo`: a host with it (the laptop) writes a different `tests/posix/smoosh-ref.txt`.
- `unsetopt` of `APPEND_HISTORY`, `INC_APPEND_HISTORY` or `SHARE_HISTORY` is an error: psh always has them (0011).
- Two `make test` runs at the same time in one worktree fail with `Text file busy`: both use `target/debug/psh`, and with the build dir on another filesystem (dev VMs: `/var/cache`) each build copies it again. Give each run its own worktree (`tdm new`).
- `make mutants` ends a mutant that hangs only at the limit of cargo-mutants (180 s) and reports it as `timeout`, which fails the check: give the hanging test a deadline of its own.
- The static musl binary takes `/bin:/usr/bin` as the standard path (`confstr(_CS_PATH)` of musl), used by
  `command -p` and when `PATH` is unset. On NixOS those folders hold almost nothing, so three yash `command -p`
  cases fail there (4006/4009); the nix package (glibc) and other distributions pass.
- `make bench-check` fails on a loaded machine (first prompt +30-60%, zsh and fish slower by the same part): run it when the load is below 2. An A/B of two commits in one session is the proof of a regression, not one gate run.
