# pumice

pumice is a POSIX shell in Rust, with bash and zsh extensions, made to be a daily login shell. The binary is
`psh`. Modes: interactive (own line editor, Lua config, plugins), script, agent (`--agent`) and restricted
(profiles with sandbox layers). An optional `|>` pipeline gives structured data and SQL.

Status: M7 (packaging) done; the one-week trial is next (psh-68c.3).
Plan: docs/roadmap.md. Feature list: docs/v1-checklist.md. Tasks: `bd ready`.

## Build and test

The verbs enter the dev shell (`nix develop -c`) when you are not in it.
`flake.lock` and `Cargo.lock` change only through `nix flake lock` or `cargo`, never by hand: the report quotes the
command. Before a merge the orchestrator compares each new flake input with its tag and `nix flake prefetch`.

| Job | Command |
|---|---|
| All targets; run the shell | `make help`; `make run ARGS='-c "echo hi"'` |
| Merge check: quick, then clippy, test, machete, deny in parallel, then mutants | `make check` |
| The tests as on a CI runner, also under load (docker), before each PR that changes code or tests | `make test-ubuntu` |
| No-compile checks (format, comments, spelling, Nix and workflow lints): for docs-only changes | `make quick` |
| Apply every automatic fix, then review `git diff` | `make fix` |
| Licenses and advisories; remove build output; prune worktrees and merged branches | `make deny`; `make clean`; `make prune` |
| Mutation tests: of the diff (BASE=origin/main); full | `make mutants`; `make mutants-all` |
| POSIX suites (yash, smoosh, own); record own expected output from dash | `make posix` (`PSH=path`); `make posix-record` |
| Compat corpus (nvm, asdf, sdkman, conda) | `make compat` |
| Nix builds | `nix build .#psh`, `.#psh-static-x86_64`, `.#psh-static-aarch64`; `nix flake check` |

Fast tests for one area (briefs use these, not `make check`): `nix develop -c cargo nextest run -p <crate>`
(`psh-syntax`, `psh`), `PSH_POSIX_SUITES=own make posix`, and `make mutants` (zero missed).

Do not set `CARGO_TARGET_DIR`. The dev shell sets
`RUSTC_WRAPPER=sccache`, so all worktrees share compiled dependencies (0025).

## Folder map

| Path | Content |
|---|---|
| `crates/psh/` | The binary: modes, expansions, executor, builtins, Lua, jobs, policy. `tests/` has black-box tests. |
| `crates/psh-syntax/` | Lossless lexer, parser and syntax tree. Used by the executor and by highlighting. |
| `tests/posix/` | Own POSIX tests by XCU section, the suite runner `run.sh`, the recorder `record.sh`, `skip.txt`. |
| `Makefile` | Check targets. Lint config: `Cargo.toml [workspace.lints]`, `clippy.toml`, `rustfmt.toml`, `deny.toml`, `typos.toml`, `.cargo/mutants.toml`. |
| `docs/` | `roadmap.md` (M1-M7), `v1-checklist.md` (feature and proof test), `review.md` (PR flow and review), `progress.md`, `known-issues.md`, `colors.md` (the palette of the docs and demos), `briefs/`, `model-routing.md`. |

## Rules for this repo

| What | Where |
|---|---|
| Read before you change code or write a brief: contracts, lean rules, decision-record triggers, PR flow | docs/rules.md, docs/review.md |
| Rules for every worker | docs/briefs/_worker.md |
| What else moves when you change X | docs/map/effects.md |
| Decision records (index) | spec/decisions/README.md |
