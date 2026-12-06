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
  `pub` beyond `pub(crate)`; extract at the third copy.
- Each test needs a reason: behavior a user sees, or an invariant of a critical module. Zero missed
  mutants only in the critical modules (spec/decisions/0028, `.cargo/mutants.toml`).
- Comments say why, never history, origin or process (spec/decisions/0007). `make comments` checks words.

Lean rules (every brief and worker; the report gives net source and test lines):

- Before you write a function, search for one that does the job (`rg`). Extend it; do not add a second.
- Script behavior is a suite case (data, no code). A Rust test is a table: one test function, one row per
  case, through the helpers in `crates/psh/tests/common/` or the module's `tests.rs`. No copied test bodies.
- No new helper, module, trait, option or flag for one caller. A new file only for a new topic.
- Delete what your change makes dead, in the same branch.
- Stay in the brief's line budget. Over it: stop and say why before you go on.
- Size limit (soft): all Rust source (no tests) stays under 75,000 lines for v1, the size of the fish core.
  Aim far lower. Each milestone exit gives the count in docs/progress.md.

A decision record is necessary before you:

- Add a runtime dependency (crate) or a flake input.
- Turn off a lint for the whole crate, or add a mutants exclusion.
- Change POSIX behavior on purpose (a deviation), or add syntax.
- Change startup file order, mode detection or the restricted policy format.
- Change the packaging outputs or supported targets.

## Orchestration (project part)

- Changes reach `main` only through a pull request; nobody pushes to `main`. The flow, the review and its
  checklist are in docs/review.md.
- Merge check: CI on the PR (`ci-passed`), which runs the targets of `make check` in parallel lanes and
  `nix build .#psh` on the merge result (0025). The worker runs `make check MUTANTS_JOBS=8 && nix build .#psh`
  on dev-02 before it reports. A red run on `main` gets a fix PR.
- Worktrees: one `tdm` space per topic and per worker (`tdm new <id> pumice`), branch `<id>`. Builds and
  workers run on dev-02.
- Workers also run `make mutants` (zero missed in the critical modules) once, at the end.
- A brief that adds a feature also fills its Proof cell in docs/v1-checklist.md.
- Static builds (`.#psh-static-*`) run before a release or when a brief touches `flake.nix` or C dependencies.

## Session start and end

Default.
