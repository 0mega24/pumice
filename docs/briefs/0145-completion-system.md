# 0145: completion specs for system tools (completion-system)

bd: psh-64x.2

## Goal

systemctl, journalctl, sv (runit), nmcli and bluetoothctl complete their subcommands and their values from the
system, with descriptions: units, services, connections, devices.

## Files to read

- AGENTS.md; `docs/research/completions-plan.md` (Worker rules); `docs/research/completions-corpus.md`.
- `crates/psh/completions/make.lua`, `ssh.lua` (dynamic values), `git.lua` (subcommands); `crates/psh/src/lua.rs`
  (`SPECS`); book section Completions in `docs/book/src/config/lua.md` (`psh.args.from`, `psh.args.flag`).
- `crates/psh/tests/interactive.rs`: `COMPLETION_ROWS`, the row "The specs that ship in psh".

## Design

- `systemctl.lua`: the common subcommands with descriptions (start, stop, restart, reload, status, enable,
  disable, mask, unmask, is-active, is-enabled, edit, cat, show, list-units, list-unit-files, daemon-reload,
  reboot, poweroff, suspend). Units for start/stop/restart/reload/status/show/cat/edit:
  `systemctl list-units --all --plain --no-legend --no-pager --full` (word: unit, description: the last column).
  For enable/disable/mask/unmask/is-enabled: `systemctl list-unit-files --plain --no-legend --no-pager`.
  `--user` in the words adds `--user` to these calls. Flags: `--user`, `--system`, `--now`, `-a`, `-t`, `-q`.
- `journalctl.lua`: flags `-u/--unit` (units as above, one line with `psh.args.from`), `--user-unit`, `-b/--boot`,
  `-f`, `-e`, `-k`, `-n`, `-p/--priority` (the fixed list emerg to debug), `--since`, `--until`, `-o/--output` (the
  fixed list of formats), `--no-pager`. No file names.
- `sv.lua`: the commands of `sv` (status, up, down, once, restart, start, stop, reload, shutdown, force-stop,
  force-restart, force-reload, force-shutdown, check, hup, term, kill, exit) with descriptions. Services: the
  folder names in the service folder: `$SVDIR` if set, else the first of `/var/service`, `/run/runit/service`,
  `/etc/service` that exists. Read the folder in Lua or with `ls`; run no `sv`.
- `nmcli.lua`: objects `general`, `networking`, `radio`, `connection`, `device` (also the short forms `c`, `con`,
  `d`, `dev`). `connection up|down|show|delete|modify`: names from `nmcli -t -f NAME,TYPE connection show`
  (description: the type; `\:` in a name is a colon). `device connect|disconnect|show|reapply`: from
  `nmcli -t -f DEVICE,TYPE device`. `device wifi connect`: SSIDs from
  `nmcli -t -f SSID,SIGNAL device wifi list --rescan no` (no scan: Tab stays fast).
- `bluetoothctl.lua`: commands power, scan, pair, connect, disconnect, trust, untrust, remove, info, devices,
  paired-devices, discoverable, pairable, agent. Device MACs with the name as description from
  `bluetoothctl --timeout 1 devices` (`Device <MAC> <name>` lines). `--timeout 1` is required: without bluetoothd
  the call waits forever. `on`/`off` for power, scan, discoverable, pairable.

`systemctl.lua` and `journalctl.lua` both list units: two copies of a one-line call are allowed (extract at the third).

## Tests

Red first. One new row in `COMPLETION_ROWS`, "The system specs": fake `systemctl`, `nmcli` and `bluetoothctl` on
`PATH` that print fixed output, and a service folder made in the row (`SVDIR`). One pair for each spec:
`systemctl restart ss\t` gives the unit and its description; `journalctl -u ss\t`; `sv up ag\t`;
`nmcli c up ho\t`; `bluetoothctl connect AA\t` with the device name.

Budget: about 280 net lines.

## Done when

- The red row failed because the specs did not exist, and is green now.
- The gate of the Worker rules passes; the branch `completion-system` is pushed; the report is written.
