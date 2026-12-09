# 0146: completion specs for package managers (completion-packages)

bd: psh-64x.3

## Goal

pacman, paru, yay, apt and flatpak complete their operations and package names from the local package database,
with descriptions. No completion touches the network or refreshes a database.

## Files to read

- AGENTS.md; `docs/research/completions-plan.md` (Worker rules); `docs/research/completions-corpus.md`.
- `crates/psh/completions/make.lua`, `git.lua`, `cargo.lua`; `crates/psh/src/complete.lua` (`wraps`, short flags in
  one word); `crates/psh/src/lua.rs` (`SPECS`); book section Completions in `docs/book/src/config/lua.md`.
- `crates/psh/tests/interactive.rs`: `COMPLETION_ROWS`, the row "The specs that ship in psh".

## Design

- `pacman.lua`: the operations `-S -R -Q -U -F -D -T` and their long forms, with descriptions, and the common
  flags of each (for example `-y -u -s -i -l -n -c -d`). The operation is the upper-case letter in the first flag
  word (`-Syu` is `-S`). An `args` function picks the values by operation:
  `-S`: repo packages from `pacman -Sl` (word: name, description: repo and version); `-R`, `-Q`: installed
  packages from `pacman -Q` (description: version); `-U`: file names. `-S` with `-g`: groups from `pacman -Sgq`.
- `paru.lua`, `yay.lua`: `wraps = "pacman"`, plus their own common flags (`--aur`, `--repo`, `-G/--getpkgbuild`,
  `-c/--clean` for paru; `-G/--getpkgbuild`, `-Y`, `-P` for yay). No AUR names: they need the network.
- `apt.lua`: subcommands with descriptions (install, remove, purge, reinstall, autoremove, update, upgrade,
  full-upgrade, search, show, list, policy, depends, rdepends). install, show, policy, depends, rdepends:
  `apt-cache --no-generate pkgnames <current>` (current as one argv word; apt filters by prefix). remove, purge,
  reinstall: installed packages from `dpkg-query -W -f '${binary:Package}\n'`.
- `flatpak.lua`: subcommands with descriptions (install, uninstall, update, run, list, info, search, remotes,
  remote-add, remote-delete, kill, ps, override). run, uninstall, info, update, override: installed apps from
  `flatpak list --app --columns=application,name` (description: name). kill: `flatpak ps --columns=application`.
  install: the remote names from `flatpak remotes --columns=name`, then apps from
  `flatpak remote-ls --app --cached --columns=application,name <remote>` (`--cached`: no network).

Check each command's output format with the real tool where it is on the build VM; else take it from the man page
in nixpkgs and say so in the report.

## Tests

Red first. One new row in `COMPLETION_ROWS`, "The package specs": fake `pacman`, `apt-cache`, `dpkg-query` and
`flatpak` on `PATH` that print fixed output. Pairs: `pacman -S fi\t` (repo package with description),
`pacman -R li\t` (installed package), `paru -S fi\t` (through `wraps`), `apt install fi\t`, `flatpak run org.\t`.
yay has no pair of its own if it only adds flags to `wraps`; say so in the report.

Budget: about 280 net lines.

## Done when

- The red row failed because the specs did not exist, and is green now.
- The gate of the Worker rules passes; the branch `completion-packages` is pushed; the report is written.
