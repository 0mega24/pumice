# Known issues

Gotchas and open problems. Remove an entry when it is fixed.

- The name `psh` is also used by the Perl Shell (Debian/Ubuntu package `psh`). Distro packages can collide.
  See spec/decisions/0005.
- `a |> b` is valid POSIX today (pipe into an empty command that creates file `b`). `--posix` must turn off
  `|>`. See spec/decisions/0004.
- "100% POSIX" is defined by the yash, smoosh and own test set. The Open Group suite is not freely
  available. See spec/decisions/0008.
- `make posix` with a shell that ignores TERM or hangs costs 10 s for each case (dash: 16 minutes in total).
  Run it with `hc run --bg --rm --name test-<id> -- ...`.
- The nix dev shell `sh` is bash. Tests that start `sh` get dash through `PATH` in `tests/posix/run.sh`.
- `hc run -- <cmd>` starts `<cmd>` with SIGHUP, SIGINT, SIGUSR1, SIGUSR2 and SIGTERM blocked (SigBlk 0x4a03,
  from herdr-core). A SIGTERM timeout (`timeout`, cargo-mutants, nextest) then does not stop a hung test.
  The templates clear the mask; a plain command must use the helper:
  `hc run --bg --rm --name test-<id> -- ~/.config/herdr-core/sigclear <cmd>`.
