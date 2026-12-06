# 0076: restricted mode, the Landlock layer (M5 R3a)

bd: psh-0tq.1

## Goal

The first kernel layer of restricted mode (spec/decisions/0013, 0041; R1, R2a, R2b are merged): with `layers.landlock`, the shell
and each program it starts can reach files only inside the profile's paths. R2a checks redirections and `cd` in the shell;
Landlock also closes the link race of `policy.rs` `listed` (its `shortcut:` comment) and limits the permitted programs.

Write decision record `spec/decisions/0042-landlock.md` first, in one `docs(spec)` commit: the crate (the user approved one for
Landlock; the `landlock` crate of the Landlock authors is the usual choice: give its version, size, dependencies, license, and
why not raw syscalls in `sys.rs`), the ABI that pumice asks for and what happens on an older kernel, the access rights for each
kind of path, and the rules below. Change 0013 and 0041 in a sentence if they need it.

## Design

1. When: once, at start, after the profile is selected and the environment is built (R2b), before the shell reads or runs any
   command. Landlock is inherited by each child, and a ruleset can not be removed, so this one call covers the whole session.
2. Rules (my default; say in the report if the kernel makes it wrong):
   - `paths.read`: read files and list folders, and execute files (a permitted program can be in a listed folder).
   - `paths.write`: what `paths.read` gives, and write, create, remove, rename and truncate.
   - Each `commands` `path` (resolved): read and execute of that one file, also when its folder is not listed.
   - Nothing else. Shared libraries, the dynamic loader, `/dev/null` and similar files are not added by the shell: the profile
     lists them in `paths.read` (for example `/nix/store` or `/usr/lib`). Write this in 0042 and in the example profile of 0013.
   - Descriptors that are open before the call (the terminal, the standard streams, the syslog socket if it is open) keep
     working; Landlock checks only new opens.
   - Ask for the highest ABI the crate knows, with all file system rights of that ABI handled. Network rights (ABI 4) are not
     in R3a: `net` is R3b.
3. Levels:
   - `off`: no Landlock.
   - `best-effort`: apply what the kernel supports; a kernel without Landlock starts the shell with no layer and no message.
   - `required` (the default): the kernel must enforce the ruleset completely for the rights pumice asks for (the crate's
     status says this); else the start refusal of R1 (`psh: restricted: landlock is not available`, status 1). Choose in 0042
     whether a partial enforcement (an old ABI that lacks, for example, truncate) is a refusal for `required`, with the reason.
4. Not in R3a: seccomp, `net`, `tmp` and namespaces (R3b); network rights of Landlock.

## Red first

One commit with rows only, each failure quoted in the report. Extend the table in `crates/psh/tests/restricted.rs` through its
helpers and the test root: with `landlock = "required"` and a listed program (for example `cat` and `touch`, by their resolved
paths, with the library folders of the dev shell in `paths.read`), a read outside `paths.read` fails, a write outside
`paths.write` fails, a write inside it works, a read through a link that points outside fails, `off` reads outside. The `required`
refusal on a kernel without Landlock can not be made in a test: cover the decision with a unit row in `policy/tests.rs` on the
crate's status value.

Then one `feat(restricted)` commit.

Budget: 150 source lines net, 80 Rust test lines net. Over it: stop and ask with the numbers from
`git diff --numstat origin/main -- crates`.

## Files to read

- AGENTS.md; docs/review.md; docs/roadmap.md "M5 slices"; spec/decisions/0002, 0006, 0007, 0013, 0028, 0041
- `crates/psh/src/policy.rs` (`Landlock`, `enter`, `listed`, the R2b environment), `main.rs` (start order), `sys.rs`,
  `crates/psh/tests/restricted.rs`, `crates/psh/tests/common/mod.rs`, `deny.toml`

## Your role: one worker on dev-02

One worker, in the `tdm` space `restricted-landlock` on dev-02, branch `restricted-landlock`. Start no other agents. Commit and
push the branch at each green step; never push `main`. Do not run `bd sync` or write bd. Write your report to
`~/reports/build-restricted-landlock.md`, then stop. A question for the user goes in this terminal. No other worker runs.

## Constraints

- The `landlock` crate goes in through `cargo add` (Cargo.lock only through cargo); `make deny` must pass. No other crate, no
  flake input, no new `nix` feature (a dependency change: ask first). No `pub` beyond `pub(crate)`. `#[expect]` with a reason,
  never `#[allow]`. `unsafe` only in `sys.rs`.
- The static musl builds must still build: run `nix build .#psh-static-x86_64` once (the crate is new; aarch64 goes to CI or a
  release check, say so in the report).
- CI: the Landlock rows run on the self-hosted CI runners. If Landlock is not available there (a container that blocks the
  syscalls), do not skip or weaken the rows: stop and ask the user in this terminal (a CI change needs the user's word).
- Zero missed mutants in the critical modules. `make mutants` runs only in its PID-namespace jail (the Makefile does this).
- Plain `psh`, `psh -c`, scripts and `--agent` do not change. `make posix` stays yash-m1 4009/4009 and own all; smoosh, L2, L3,
  compat do not go down.
- Each test row that uses the test root is `#[cfg(debug_assertions)]`, with the constants it uses; run `nix build .#psh` before
  you report (it builds the release tests).
- Never print the environment or a secret. Never use `sudo`, never write under `/etc`. Never use `pkill -f`.
- Scratch folders through `mktemp -d` only, removed with `rm -rf "${d:?}"`.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- Over the line budget, or a check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `restricted-landlock`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"`, `nix build .#psh`
  and `nix build .#psh-static-x86_64` pass; the branch is pushed.
- `make posix`, `make l2`, `make l3`, `make compat` once at the end, counts before and after in the report.
- The Proof cell of the checklist line "Restricted: Landlock, seccomp, network and private tmp layers" (the Landlock part).
- A recording (docs/review.md): `docs/evidence/restricted-landlock.tape` with the settings of `restricted-allowlist.tape`, on a
  debug build with the test root: a listed `cat` reads a file inside `paths.read` and fails on one outside it. Read the
  transcript end and the last frame yourself.
- The report gives red and green, the crate and its numbers, the kernel ABI on dev-02, the differences from this brief (if any),
  net source and test lines.
