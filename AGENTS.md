# pumice

pumice is a POSIX shell in Rust, with bash and zsh extensions, made to be a daily login shell. The binary is
`psh`. Modes: interactive (own line editor, Lua config, plugins), script, agent (`--agent`) and restricted
(profiles with sandbox layers). An optional `|>` pipeline gives structured data and SQL.

Status: M7 (packaging) done, the trial is next; `psh` runs POSIX scripts, the bash and zsh syntax of a daily `.zshrc`, the unmodified nvm, asdf, sdkman, conda hook and bash-completion 2.16, `--agent` for scripts of agents, and restricted profiles with Landlock, seccomp and namespaces, `psh --ctl`, and `|>` with data commands, SQL and table themes (feature `data`)., packaged as `psh-full`, tarballs, AUR, deb, rpm, home-manager and NixOS modules, with a man page and a book (`make book`). Next: the one-week trial (psh-68c.3).
Plan: docs/roadmap.md. Feature list: docs/v1-checklist.md. Tasks: `bd ready`.

## Build and test

The verbs enter the dev shell (`nix develop -c`) when you are not in it. Do not install tools globally.
`flake.lock` and `Cargo.lock` change only through `nix flake lock` or `cargo`, never by hand: the report quotes the
command. Before a merge the orchestrator compares each new flake input with its tag and `nix flake prefetch`.

| Job | Command |
|---|---|
| All targets | `make help` |
| Merge check: quick, then clippy, test, machete, deny in parallel, then mutants | `make check` |
| No-compile checks (format, comments, spelling, Nix and workflow lints): for docs-only changes | `make quick` |
| Apply every automatic fix, then review `git diff` | `make fix` |
| Build (debug), run | `make build`; `make run ARGS='-c "echo hi"'` |
| Test | `make test` (cargo nextest) |
| Lint | `make lint` (clippy, comments, typos, machete, statix, deadnix, actionlint, zizmor) |
| Format | `make fmt` / `make fmt-check` |
| Licenses and advisories; remove build output; prune worktrees and merged branches | `make deny`; `make clean`; `make prune` |
| Mutation tests: of the diff (BASE=origin/main); full | `make mutants`; `make mutants-all` |
| POSIX suites (yash, smoosh, own); record own expected output from dash | `make posix` (`PSH=path`); `make posix-record` |
| Compat corpus (nvm, asdf, sdkman, conda) | `make compat` |
| Nix builds | `nix build .#psh`, `.#psh-static-x86_64`, `.#psh-static-aarch64`; `nix flake check` |

Fast tests for one area (briefs use these, not `make check`): `nix develop -c cargo nextest run -p <crate>`
(`psh-syntax`, `psh`), `PSH_POSIX_SUITES=own make posix`, and `make mutants` (zero missed).

Each worktree builds in its own `target/`. Do not set `CARGO_TARGET_DIR`. The dev shell sets
`RUSTC_WRAPPER=sccache`, so all worktrees share compiled dependencies (0025).

## Folder map

| Path | Content |
|---|---|
| `crates/psh/` | The binary: modes, expansions, executor, builtins, Lua, jobs, policy. `tests/` has black-box tests. |
| `crates/psh-syntax/` | Lossless lexer, parser and syntax tree. Used by the executor and by highlighting. |
| `tests/posix/` | Own POSIX tests by XCU section, the suite runner `run.sh`, the recorder `record.sh`, `skip.txt`. |
| `Makefile` | Check targets. Lint config: `Cargo.toml [workspace.lints]`, `clippy.toml`, `rustfmt.toml`, `deny.toml`, `typos.toml`, `.cargo/mutants.toml`. |
| `flake.nix` | Dev shell, packages (native and static musl), checks. |
| `spec/decisions/` | Numbered decision records (NNNN-slug.md). |
| `docs/` | `roadmap.md` (M1-M7), `v1-checklist.md` (feature and proof test), `review.md` (PR flow and review), `progress.md`, `known-issues.md`, `briefs/`, `model-routing.md`. |

## Rules and flow

| What | Where |
|---|---|
| Read before you change code or write a brief: contracts, lean rules, decision-record triggers, PR flow | docs/rules.md, docs/review.md |
| Rules for every worker | docs/briefs/_worker.md |
| What else moves when you change X | docs/map/effects.md |
| Decision records (index) | spec/decisions/README.md |
