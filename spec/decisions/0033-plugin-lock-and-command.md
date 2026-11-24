# 0033: The plugin lock file is JSON; the plugin manager is a built-in

Status: accepted, 2026-11-24. Changes two points of 0015.

## Context

0015 gives a TOML lock file and the command line `psh plugin add|update|remove|list`.

- psh has no TOML parser. The `toml` crate adds about four crates; an own parser is a second parser to
  keep correct. psh has `serde_json` already (0029), and `psh.spawn` needs JSON lines (0015).
- POSIX reads `psh plugin` as "run the script file `plugin`". A subcommand would change what
  `psh NAME` does when a file `plugin` is in the folder.

## Decision

- `$XDG_CONFIG_HOME/pumice/plugins.lock` is JSON, written with `serde_json`:
  `{ "version": 1, "plugins": { "<name>": { "url": "<url>", "commit": "<sha>", "tag": "<tag>" } } }`. Keys
  are sorted, so a change gives a small diff. Nix reads it with `builtins.fromJSON`, as it reads `flake.lock`.
- `tag` is optional: `plugin add URL TAG` writes it and `plugin update` keeps it. Old files still read.
- The plugin manager is the regular built-in `plugin`: `plugin add|update|remove|list`. It works at the
  prompt and with `psh -c 'plugin add URL'`. `psh NAME` keeps its POSIX meaning.

## Consequences

- No new crate. A lock file that is not valid JSON, or has another `version`, is an error that names
  the file; `plugin` never writes over it.
- Plugin Lua code is trusted as `config.lua` is: it can run programs. The rule of 0015 is that psh itself
  (`psh.spawn`, `plugin`) never runs a binary from a plugin download.
- The home-manager module (later) uses `builtins.fromJSON` in place of `builtins.fromTOML`.
