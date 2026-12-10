# Rules

The rules of this repo. Read them before you change code or write a brief. `AGENTS.md` routes here.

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
- Release: set `version` in Cargo.toml, write `docs/releases/vX.Y.Z.md`, merge, then push the tag `vX.Y.Z`. The
  workflow `release.yml` runs `make release` and publishes the assets. Nobody uploads a local `dist/`.
