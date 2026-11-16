# pumice

pumice is a POSIX-like shell in Rust. The binary is `psh`.
One binary has three modes: interactive (fish-like QoL, Lua config), script (`-c`, files, `--pure`) and
restricted (allowlist policy, rrsh-like). An optional `|>` pipeline gives structured data, tables and SQL.

Status: skeleton. The binary builds and does nothing yet. See docs/progress.md.

## Build and test

Enter the dev shell first: `nix develop`. Do not install tools globally.

| Job | Command |
|---|---|
| Merge check (all below) | `make check` |
| Build (debug) | `cargo build` |
| Test | `make test` (cargo nextest) |
| Lint | `make clippy` |
| Format | `make fmt` / `make fmt-check` |
| Unused crates, typos, licenses | `make machete`, `make typos`, `make deny` |
| Mutation test of the diff | `make mutants` (BASE=origin/main) |
| Mutation test, full | `make mutants-all` |
| Nix build, native | `nix build .#psh` |
| Nix build, static x86_64 | `nix build .#psh-static-x86_64` |
| Nix build, static aarch64 | `nix build .#psh-static-aarch64` |
| All flake checks | `nix flake check` |

Long runs (static builds, `nix flake check`): `hc run --bg --rm --name test -- <cmd>`, then `hc wait test`.

Worktree workers share one build folder: `export CARGO_TARGET_DIR=/home/omega24/projects/pumice/target`.

## Folder map

| Path | Content |
|---|---|
| `src/` | Shell source. `main.rs` is the entry point. |
| `tests/` | Black-box tests of the `psh` binary. |
| `Makefile` | Check targets. Lint config: `Cargo.toml [lints]`, `clippy.toml`, `rustfmt.toml`, `deny.toml`, `typos.toml`, `.cargo/mutants.toml`. |
| `flake.nix` | Dev shell, packages (native and static musl), checks. |
| `spec/decisions/` | Numbered decision records (NNNN-slug.md). |
| `docs/progress.md` | Dated log, newest last. |
| `docs/known-issues.md` | Gotchas and open problems. |
| `docs/briefs/` | Worker briefs and reports. |
| `docs/model-routing.md` | Worker job log and project routing overrides. |

## Rules for this repo

Contracts that must not break:

- `|` is always a POSIX byte pipe. Structured data uses `|>` only (spec/decisions/0004).
- Script mode never reads `config.lua`. `--pure` reads no startup file (spec/decisions/0003).
- Restricted mode reads only the root-owned policy file. User files and user Lua never change it (spec/decisions/0002).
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

- Worktree folder: `../pumice-<id>`, branch `<id>`.
- Before a merge, the orchestrator runs: `nix develop -c make check && nix build .#psh`
- Static builds (`.#psh-static-*`) run before a release or when a brief touches `flake.nix` or C dependencies.
- Routing overrides: see docs/model-routing.md.

## Session start and end

Start: read AGENTS.md, docs/progress.md, docs/known-issues.md. Run `bd ready`.

End: add one dated line to docs/progress.md. Put gotchas in docs/known-issues.md. Write a decision record if a
choice was settled. Run the reflect skill.
