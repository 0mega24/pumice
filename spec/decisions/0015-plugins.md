# 0015: Plugins

Status: accepted, 2026-11-15

## Context

Users need to share prompts, completions, keybinds and integrations. Native plugins do not fit: Rust has no
stable ABI, a static musl binary can not load shared objects reliably, and native code runs inside the shell.

## Decision

A plugin is a git repository of Lua files:

```
plugin.lua            manifest: name, version, minimum psh version, entry, lazy triggers, required programs
lua/<name>/init.lua   code
completions/*.lua     optional completion specs
```

- `psh plugin add|update|remove|list` uses the `git` program. Plugins go to `$XDG_DATA_HOME/pumice/plugins`.
- Lock file `$XDG_CONFIG_HOME/pumice/plugins.lock` (TOML): name, URL, commit for each plugin. An update is
  always explicit.
- `config.lua` declares plugins with `psh.plugin("github.com/owner/repo", { tag = "v1.2" })` or a local path.
- Plugins load lazily: at the first use of one of their commands, completions or events.
- Heavy work goes to helper programs, in any language, started with `psh.spawn`. Protocol: JSON lines,
  request `{"id", "method", "params"}`, reply `{"id", "result"}` or `{"id", "error"}`. A helper comes from
  `PATH` and the manifest lists it under required programs. pumice never runs a binary that came from a
  plugin download.
- Plugins load only in interactive mode.
- The home-manager module reads `plugins.lock` and fetches each plugin with `builtins.fetchGit` (URL and
  commit), so Nix users get the same versions with no network access at shell start.

## Consequences

- The built-in integrations (0016) use the same plugin format and are embedded in the binary.
