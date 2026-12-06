# 0007: Build tooling, CI and shared cache

bd: psh-2h0.18

## Goal

Make the Makefile strict and self-documenting, add fast and fix targets, lint the Nix and workflow
files, share one compile cache across worktrees, and add GitHub CI that runs the same make targets
(spec/decisions/0025). Copy the patterns of `~/projects/tandem` (`Makefile`, `.github/workflows/ci.yml`,
`.envrc`); adapt them to Rust, do not copy Go parts.

## Files to read

- AGENTS.md, spec/decisions/0006, 0018, 0024, 0025
- `Makefile`, `flake.nix`, `.gitignore`, `.config/nextest.toml`, `.cargo/mutants.toml`
- `~/projects/tandem/Makefile` (shell flags, `help`, `unchanged`, `quick`, `check`, `fix`, `lint-nix`,
  `lint-actions`), `~/projects/tandem/.github/workflows/ci.yml`, `~/projects/tandem/.envrc`

## Work

1. Makefile:
   - `SHELL := bash`, `.SHELLFLAGS := -euo pipefail -c`, `.DELETE_ON_ERROR`, `.SUFFIXES:`,
     `MAKEFLAGS += --warn-undefined-variables --no-builtin-rules --no-print-directory`. Keep `LOWPRIO`
     and the `DEV` logic.
   - `make help` as the default goal, from `## ` comments on each target and `##@` section headers.
   - `quick`: no-compile checks: `fmt-check`, `comments`, `typos`, `nixfmt --check` on `*.nix`.
   - `check`: `quick`, then `clippy test machete deny` in parallel (`-j4 --output-sync=target`), then
     `mutants`. Keep the time print per step if it stays simple; drop `check-steps` if not.
   - `lint`: add `lint-nix` (`statix check`, `deadnix --fail`) and `lint-actions` (`actionlint`,
     `zizmor --offline` on `.github/workflows`).
   - `fix`: `cargo clippy --fix --allow-dirty`, `cargo fmt`, `nixfmt`, `statix fix`, `deadnix --edit`,
     `typos --write-changes`; then print "Review the changes with git diff".
   - `mutants-all`: `mkdir -p target` first (bd psh-2h0.16).
   - `prune`: `git worktree prune`, then delete local branches that are merged into `main` (never
     `main` itself, never the current branch). Print what it deletes.
2. `flake.nix`: add `sccache`, `actionlint`, `zizmor`, `statix`, `deadnix`, `nixfmt` to the dev shell;
   set `RUSTC_WRAPPER = "sccache"` in the dev shell only (not in package builds); add
   `formatter = nixfmt`. Format all `*.nix` with nixfmt and fix statix and deadnix findings.
3. `.envrc` with `use flake`. Do not commit `.direnv/`: add it to `.gitignore`.
4. `.github/workflows/ci.yml`, after tandem's: a `changes` job (docs-only when every changed file is
   Markdown, `LICENSE*` or under `docs/`), a `check` job (`nix develop -c make check BASE=<commit before
   the push or the PR base>` for code, `make quick` for docs only), a `nix` job (`nix build .#psh -L`,
   Linux only), and a `ci-passed` job that needs them all. Pin each action by commit hash with the
   version in a comment (use the hashes that tandem uses). `permissions: {}` at the top, `contents:
   read` per job, `persist-credentials: false`, `concurrency` with `cancel-in-progress`, timeouts.
   sccache in CI: the `mozilla-actions/sccache-action` (pinned) with `SCCACHE_GHA_ENABLED=true`.
   Cache `~/.cargo/registry` and `~/.cargo/git` keyed on `Cargo.lock`.

## Constraints

- Do not touch `crates/`, `Cargo.toml` or `.cargo/mutants.toml` (brief 0006 changes them at the same
  time). Do not edit AGENTS.md or docs/progress.md: list the AGENTS.md lines that need a change (for
  example the "No CI" line) in your final message.
- No new crate. The tools are nixpkgs packages in the dev shell only.
- Comments in the Makefile, flake and workflow say why, never history (0007).

## Done when:

- `make help`, `make quick`, `make lint` and `make check` pass once at the end; `make check` is not
  slower than before (give both times).
- `nix build .#psh` and `nix flake check` pass.
- `actionlint` and `zizmor --offline` pass on the workflow. The workflow can not run on GitHub from the
  worktree; say so, do not claim it ran.
- A second `cargo build` in a new worktree shows sccache hits (`sccache --show-stats`); give the numbers.
