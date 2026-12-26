# Change impact: what else moves

When you change X, the files in its row move too. First order only: open them before you start, and name
them in a brief. Lines that several branches edit at the same time (marked **shared**) give merge
conflicts; one branch at a time, or rebase after each merge. Keep each row true: fix the row in the PR
that makes it wrong.

| Change | Also touch |
|---|---|
| A shipped completion spec | `crates/psh/completions/<cmd>.lua`; the `SPECS` array in `crates/psh/src/lua.rs` (**shared**: its length and sorted rows); the spec list in `docs/book/src/interactive.md` (**shared**); the completion Proof cell in `docs/v1-checklist.md` (**shared**); one row in `completion_rows`, `crates/psh/tests/interactive.rs` |
| An integration (`psh.use`) | `crates/psh/integrations/<name>.lua`; the `INTEGRATIONS` array in `crates/psh/src/lua.rs` (**shared**); `programs` in `crates/psh/src/plugin.lua` when the program has another name; the `psh.use` names in `docs/book/src/config/lua.md` (**shared**); one row in `integration_rows`, `crates/psh/tests/interactive.rs` |
| A builtin, or its help text | its row in `crates/psh/src/builtin/docs.rs`; then `make docs`, which writes `docs/book/src/reference/*.md` (the docs site lists that folder) and the `.SH BUILT-IN COMMANDS` block of `man/psh.1`; `crates/psh/tests/docs.rs` fails until they are current |
| A book page added, removed or renamed | its sidebar entry in `site/astro.config.mjs` (the command reference comes from its folder); links to it in the other pages, which `make book` checks |
| A color of the docs, the demos or the site | `docs/colors.md` first, then the files it lists under "Where they live"; a demo tape change is recorded again with `make demos` |
| A psh feature that a recording shows | the tape in `docs/demo/features` and its gif (`make demos TAPES=...`) |
| A command-line option | the `Options:` help text and `parse_options` in `crates/psh/src/main.rs`; `.SH OPTIONS` in `man/psh.1`; the book page of its mode (`agent.md`, `restricted.md`, `interactive.md`); a row in `crates/psh/tests/cli.rs`. Mode detection: a decision record first (`docs/rules.md`) |
| `--agent` JSON errors or traces | a contract (0012): `json_error` and `json_exit` in `crates/psh/src/shell.rs`; the agent rows in `crates/psh/tests/cli.rs`; `docs/book/src/agent.md` |
| A restricted-mode layer or rule | `crates/psh/src/policy.rs`; a decision record when the policy format changes; `docs/book/src/restricted.md`; `crates/psh/tests/restricted.rs` (needs the `test-hooks` feature, which the make targets turn on) |
| The Lua API (`psh.*`) | `crates/psh/src/prelude.lua`; its section in `docs/book/src/config/lua.md`, which the test suite loads as a `config.lua`, so its examples must run |
| POSIX behavior | a suite case in `tests/posix/<section>/` (`.sh`, `.out`, `.status`); `tests/posix/skip.txt` when a case is known to fail; a deliberate deviation needs a decision record |
| A critical module | zero missed mutants: the list in `.cargo/mutants.toml` |
| A runtime crate or flake input | a decision record first; `Cargo.lock` or `flake.lock` only through cargo or nix; `deny.toml` for its license; the minimal build (no `data`) stays free of SQL and table crates |
| `flake.nix` or a C dependency | the static builds `.#psh-static-x86_64` and `.#psh-static-aarch64` |
| A make check target | the CI lanes in `.github/workflows/ci.yml` call the make targets (a `.github` change is pushed from the laptop); the `changes` job picks the lanes of a pull request from its files, so a new top-level folder or a page that a test reads needs a look there; a tool that a lane runs goes in `ciShellArgs` of `flake.nix`, or only the default shell has it |
| A new decision record | the next free number (`spec/decisions/README.md`); `make decisions` rewrites that index |
| A finished slice | one line in `docs/progress.md` (**shared**, at most 300 characters); close its bd task |
