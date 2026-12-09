# 0147: completion specs for project runners (completion-runners)

bd: psh-64x.4

## Goal

npm, pnpm, yarn, bun, just, go and rustup complete the values of the project and the toolchain: the scripts and
dependencies of `package.json`, the recipes of the justfile, go subcommands and packages, rustup toolchains,
targets and components. Each value has a description where the source has one.

Starts after 0144 is merged: it uses the command name that a spec chunk gets (`local command = ...`) and the
`false` second value of an `args` function.

## Files to read

- AGENTS.md; `docs/research/completions-plan.md` (Worker rules); `docs/research/completions-corpus.md`.
- `crates/psh/completions/cobra.lua` (one file, many commands), `make.lua` (reads a file as text),
  `cargo.lua`; `crates/psh/src/lua.rs` (`SPECS`); book section Completions in `docs/book/src/config/lua.md`
  (`psh.json`, `psh.args.from`).
- `crates/psh/tests/interactive.rs`: `COMPLETION_ROWS`, the row "The bridge specs" of 0144.

## Design

- `node.lua` (`local command = ...`), for npm, pnpm, yarn and bun. Find `package.json` in the current folder or the
  nearest folder above it; read it with `io.open` and `psh.json`. Scripts (description: the script text, cut to 60
  characters) for `run` of all four, and also as top-level words for `pnpm`, `yarn` and `bun`. Dependency names
  (keys of `dependencies` and `devDependencies`) for `uninstall`/`remove`/`rm`/`update`. Subcommands with
  descriptions: npm (install, ci, uninstall, update, run, test, start, exec, ls, outdated, init, publish), pnpm
  (install, add, remove, update, run, exec, dlx), yarn (install, add, remove, upgrade, run), bun (install, add,
  remove, update, run, x). No file names after `run`.
- `just.lua`: recipes and their doc comments from `just --dump --dump-format json` (parse with `psh.json`;
  `recipes.<name>.doc`). `-f/--justfile` and `-d/--working-directory` pass on to that call. No file names.
- `go.lua`: subcommands with descriptions (build, clean, doc, env, fix, fmt, generate, get, install, list, mod, work,
  run, test, tool, version, vet, help); `go mod` subcommands (download, edit, graph, init, tidy, vendor, verify, why);
  `go env` variable names from `go env -json`; `go help` topics from the subcommand list; `go tool` names from
  `go tool`. build, test, vet, install, run: `./...` plus file and folder names.
- `rustup.lua`: subcommands (show, update, default, toolchain, target, component, override, run, which, doc, self);
  installed toolchains from `rustup toolchain list` (drop ` (default)` and the like, keep it as description) for
  default, run, `toolchain uninstall`, `override set`; `target add` from `rustup target list` without the installed
  ones, `target remove` from `rustup target list --installed`; `component add`/`remove` the same with
  `rustup component list`.

`SPECS`: add npm, pnpm, yarn, bun (all `node.lua`), just, go, rustup.

## Tests

Red first. One new row in `COMPLETION_ROWS`, "The runner specs": a `package.json` with two scripts and a dependency
made in the row, fake `just`, `go` and `rustup` on `PATH`. Pairs: `npm run bu\t` (script with description),
`pnpm bu\t` (top-level script), `npm uninstall le\t` (dependency), `just te\t` (recipe with doc),
`go mod ti\t`, `rustup target add aarch\t`.

Budget: about 280 net lines.

## Done when

- The red row failed because the specs did not exist, and is green now.
- The gate of the Worker rules passes; the branch `completion-runners` is pushed; the report is written.
