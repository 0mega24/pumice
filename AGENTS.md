# pumice

pumice is a POSIX shell in Rust, with bash and zsh extensions, made to be a daily login shell. The binary is
`psh`. Modes: interactive (own line editor, Lua config, plugins), script, agent (`--agent`) and restricted
(profiles with sandbox layers). An optional `|>` pipeline gives structured data and SQL.

Status: design done (spec/decisions/0001-0019), code is a skeleton. Plan: docs/roadmap.md. Feature list:
docs/v1-checklist.md. Tasks: `bd ready`.

## Build and test

The verbs enter the dev shell (`nix develop -c`) when you are not in it. Do not install tools globally.

| Job | Command |
|---|---|
| Merge check (all below) | `make check` |
| Build (debug) | `make build` |
| Run psh | `make run ARGS='-c "echo hi"'` |
| Test | `make test` (cargo nextest) |
| Lint | `make lint` (clippy, comments, typos, machete) |
| Format | `make fmt` / `make fmt-check` |
| Licenses and advisories | `make deny` |
| Remove build output | `make clean` |
| Mutation test of the diff | `make mutants` (BASE=origin/main) |
| Mutation test, full | `make mutants-all` |
| POSIX suites (yash, smoosh, own) | `make posix` (`PSH=path`, default `target/debug/psh`) |
| Record own POSIX test output from dash | `make posix-record` |
| Nix build, native | `nix build .#psh` |
| Nix build, static x86_64 | `nix build .#psh-static-x86_64` |
| Nix build, static aarch64 | `nix build .#psh-static-aarch64` |
| All flake checks | `nix flake check` |

Long runs (`make check`, static builds, `nix flake check`):
`hc run --bg --rm --name check-<id> -- ~/.config/herdr-core/sigclear make check`, then `hc wait check-<id>`.

Each worktree builds in its own `target/`. Do not set `CARGO_TARGET_DIR`.

## Folder map

| Path | Content |
|---|---|
| `crates/psh/` | The binary: modes, expansions, executor, builtins, Lua, jobs, policy. `tests/` has black-box tests. |
| `crates/psh-syntax/` | Lossless lexer, parser and syntax tree. Used by the executor and by highlighting. |
| `crates/psh-editor/` | Line editor and terminal protocols. |
| `tests/posix/` | Own POSIX tests by XCU section, the suite runner `run.sh`, the recorder `record.sh`, `skip.txt`. |
| `Makefile` | Check targets. Lint config: `Cargo.toml [workspace.lints]`, `clippy.toml`, `rustfmt.toml`, `deny.toml`, `typos.toml`, `.cargo/mutants.toml`. |
| `flake.nix` | Dev shell, packages (native and static musl), checks. |
| `spec/decisions/` | Numbered decision records (NNNN-slug.md). |
| `docs/roadmap.md` | Milestones M1-M7 and their exit checks. |
| `docs/v1-checklist.md` | Each v1 feature and the test that proves it. |
| `docs/progress.md` | Dated log, newest last. |
| `docs/known-issues.md` | Gotchas and open problems. |
| `docs/briefs/` | Worker briefs and reports. |
| `docs/model-routing.md` | Worker job log and project routing overrides. |

## Rules for this repo

Contracts that must not break:

- `|` is always a POSIX byte pipe. Structured data uses `|>` only (spec/decisions/0004).
- Script mode never reads `config.lua`. `--pure` reads no startup file (spec/decisions/0003).
- Restricted mode reads only root-owned policy files. User files, Lua and plugins never change it (0002, 0013).
- `--agent` never reads startup files or plugins. Its JSON error and trace schemas are a contract (0012).
- The IPC socket accepts only the same uid (`SO_PEERCRED`) and exists only in interactive mode (0014).
- Plugins load only in interactive mode. pumice never runs a binary from a plugin download (0015).
- `psh-syntax` stays lossless and accepts incomplete input (0009).
- The minimal build (no `data` feature) has no SQL or table dependencies.
- The static musl binaries must build for x86_64 and aarch64.
- Code and test quality rules are in spec/decisions/0006: `#[expect]` with a reason, never `#[allow]`; no
  `pub` beyond `pub(crate)`; extract at the third copy; zero missed mutants in changed lines.
- Comments say why, never history, origin or process (spec/decisions/0007). `make comments` checks words.

A decision record is necessary before you:

- Add a runtime dependency (crate) or a flake input.
- Turn off a lint for the whole crate, or add a mutants exclusion.
- Change POSIX behavior on purpose (a deviation), or add syntax.
- Change startup file order, mode detection or the restricted policy format.
- Change the packaging outputs or supported targets.

## Orchestration (project part)

- Working model: the user oversees, workers build. The orchestrator checks each job itself (below) and reads
  the diff. There is no separate reviewer step. No CI: all checks run locally (0018).
- Worktree folder: `../pumice-<id>`, branch `<id>`.
- Before a merge, the orchestrator runs: `nix develop -c make check && nix build .#psh`
- A brief that adds a feature also fills its Proof cell in docs/v1-checklist.md.
- Static builds (`.#psh-static-*`) run before a release or when a brief touches `flake.nix` or C dependencies.
- Routing overrides: see docs/model-routing.md.

## Session start and end

Start: read AGENTS.md, docs/progress.md, docs/known-issues.md. Run `bd ready`.

End: add one dated line to docs/progress.md. Put gotchas in docs/known-issues.md. Write a decision record if a
choice was settled. Run the reflect skill.
