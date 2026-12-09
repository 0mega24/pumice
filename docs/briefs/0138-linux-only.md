# 0138: say Linux only, and run without the dev shell (linux-only)

## Goal

Three rough edges that an outside user or contributor hits first:

1. pumice is Linux only (Landlock, seccomp, `libc::SYS_*` in `crates/psh/src/policy.rs`), but nothing says so.
   A build on macOS or a BSD fails with many unclear compile errors.
2. `cargo test` outside `nix develop` panics: `crates/psh/tests/posix.rs:67`
   (`expect("PUMICE_OILS_TESTS is set ...")`), and `tests/posix/run.sh:18-19` stop. Other tests skip politely
   (`interactive.rs`, `PUMICE_NVM`: `eprintln!("skipped: ...")` and return).
3. The README says "Rust 1.85 or newer", but `Cargo.toml` has no `rust-version`, and nothing checks it.

## Design

1. One `compile_error!` for `cfg(not(target_os = "linux"))` in `crates/psh/src/main.rs`, with a message that says
   pumice runs on Linux only. The README install section and `docs/book/src/install.md` say "Linux (x86_64,
   aarch64)" once each.
2. The suite tests in `posix.rs` that need a corpus skip with the same `skipped: X is not set` line when the
   variable is absent; copy the `PUMICE_NVM` pattern. `run.sh` keeps its error (a direct run asks for a suite on
   purpose). The Makefile: when `nix` is not on PATH and we are not in the dev shell, `make` stops with one line
   that says "install Nix, or run cargo build / cargo test directly". Read the preamble at `Makefile:15-25`.
3. Find the real minimum Rust: build `-p psh --all-features` once with older toolchains (`nix shell
   github:oxalica/rust-overlay#...` or `nix run nixpkgs#rustup`-free ways; do not add a flake input). Bisect
   down from the flake's version to 1.85 by minor version (2024 edition needs 1.85). Set
   `rust-version` in `[workspace.package]` and `rust-version.workspace = true` in each crate, and fix the
   README number. No CI change.

No test first for items 1 and 3 (build config and docs). Item 2: run `cargo nextest run -p psh --test posix`
in a shell with the variables unset (`env -u ...`) before and after: before it panics, after it skips.

Budget: about 40 lines.

## Your role: one worker on dev-01

One worker, in the `tdm` space `linux-only` on dev-01, branch `linux-only`. Start no other agents. Commit and
push the branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your
report to `~/reports/build-linux-only.md`, then stop. Ask questions for the user in this terminal, one at a time.
Git: a fix to an earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main
into the branch. Make file edits with the Edit or Write tool, not shell heredocs. Run long checks as
`cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line. Run tests that start psh in a pty through
`~/.config/herdr-core/sigclear setsid -w`.


## Constraints

- No new crate, no flake input, no `.github/` change. Do not edit AGENTS.md, docs/progress.md or docs/roadmap.md.
- Lean rules of AGENTS.md: search before you write, table tests through the existing helpers, delete what your
  change makes dead, stay in the budget (over it: stop and say why).
- Comments say why, never history (0007; `make comments`).
- Before you report, on dev-02: `make check MUTANTS_JOBS=8 && nix build .#psh` (take turns: `flock -o
  /tmp/pumice-check.lock make check ...`). On dev-01: affected tests, clippy and `make mutants`; the orchestrator runs
  the full gate.

## Done when

- The red test failed for the expected reason and is green now; the branch is pushed; the report gives the red and
  green output, the gate result and net source and test lines.
