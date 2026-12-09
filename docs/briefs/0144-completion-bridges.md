# 0144: completion bridges for cobra tools and nix (completion-bridges)

bd: psh-64x.1

## Goal

kubectl, helm, gh, docker, podman and nix complete in psh with the values that the tool itself gives (pods,
releases, pull requests, containers, images, flake outputs), each with its description. The tools have their own
completion protocol; psh asks it at each Tab. Two spec files do it: `cobra.lua` for the five cobra tools, `nix.lua`
for nix.

## Files to read

- AGENTS.md; `docs/research/completions-plan.md` (Worker rules); `docs/research/completions-corpus.md`
  (section "How a shipped spec and bash-completion interact").
- `crates/psh/src/complete.lua` (engine), `crates/psh/src/lua.rs` (`SPECS`), `crates/psh/completions/make.lua`
  (a spec with an `args` function), `crates/psh/integrations/carapace.lua` (runs a tool for completions).
- `docs/book/src/config/lua.md` (section Completions), `docs/book/src/interactive.md`.
- `crates/psh/tests/interactive.rs`: `COMPLETION_ROWS`, the row "The specs that ship in psh", and the fake
  programs of `INTEGRATION_ROWS`.

## Design

Engine, two small changes in `complete.lua`:

1. `lookup` calls the spec chunk with the command name: `chunk(command)`. A spec file reads it with
   `local command = ...`. One file can then serve more than one command.
2. An `args` function can give a second value: `false` means no file names at this place. Today `files` is only a
   static key of the spec.

Document both in the book table of `psh.complete` (one line each).

`cobra.lua` (`local command = ...`): a spec `{ args = fn }` with no flags and no subcommands. `fn(words, current)`
runs `<command> __complete <words[2..]> <current>` (an argv table, through the same call that `carapace.lua` uses;
no shell text). Output: lines `word<TAB>description`, then a last line `:<directive>`. Directive bit 4 (value 4):
no file names, so return `list, false`. Bit 1 (error): no words. Ignore the other bits. Stderr is not shown.

`nix.lua`: `args` runs `nix` with the environment variable `NIX_GET_COMPLETIONS=<n>`, where `<n>` is the index of
the current word among the arguments after `nix`, and the arguments are `words[2..]` and then `current`. The first
output line is `normal` (no file names) or `filenames`; then `word<TAB>description` lines. Check the exact protocol
with the real nix in the dev shell before you write it, and write it down in a comment.

`SPECS`: add `kubectl`, `helm`, `gh`, `docker`, `podman` (all point at `cobra.lua`) and `nix`.

Check with each real tool where you can (`gh __complete pr ""`, `docker __complete ""`, nix). A tool that is not on the
build VM: say so in the report; do not install it globally.

## Tests

Red first. One new row in `COMPLETION_ROWS`, "The bridge specs": fake `kubectl` and `nix` programs on `PATH` that
print fixed protocol output (and log their arguments, so the row can check the argv). Pairs: `kubectl get po\t`
completes from the fake output with a description; a directive 4 gives no file names; `nix bu\t` completes `build`.
The engine change for `chunk(command)` is proven by the kubectl pair (cobra.lua reads the name).

Budget: about 200 net lines.

## Done when

- The red row failed because the specs did not exist, and is green now.
- The gate of the Worker rules passes; the branch `completion-bridges` is pushed; the report is written.
