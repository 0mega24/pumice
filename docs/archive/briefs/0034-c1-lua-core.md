# 0034: C1 Lua core

bd: psh-cvo.1

## Goal

An interactive `psh` loads `$XDG_CONFIG_HOME/pumice/config.lua` (default `~/.config/pumice/config.lua`)
and runs it in one embedded Lua 5.4. The file can set variables, environment, history options and
aliases, and run shell code. A script, `-c` and `--pure` never load it (contract of 0003). Every later
M3 slice (C2 to C7) builds on this Lua state, so its shape must be final, not a stub.

## Design

- Dependency: `mlua` with features `lua54` and `vendored` (decision 0001 chose it; the user approved
  it with the M3 plan). Use the current release (`cargo add`). `make deny` must pass. No other crate.
- One new module, `crates/psh/src/lua.rs` (a new topic). The `Shell` owns the Lua state as an
  `Option<mlua::Lua>`: `None` in every mode that is not interactive. The state is made only when
  `config.lua` exists or `lua` runs, so a shell without a config pays nothing.
- Lua reaches the `Shell` only during a call from the shell into Lua: wrap each entry (`config.lua`,
  the `lua` builtin, later the hooks of C3) in `Lua::scope`, with scoped functions that borrow the
  `Shell`. No raw pointer, no global, no `unsafe`. Check this fits the mlua API of the version you
  add before you build on it; if it does not, stop and tell the user the options.
- Load order (0003 table, with `ENV` of XCU 2.5.3): interactive login: `~/.profile`, `config.lua`,
  `ENV`, `~/.pshrc`; interactive: `config.lua`, `ENV`, `~/.pshrc`. Extend `script::startup`.
- The `psh` table:

  | Name | Behavior |
  |---|---|
  | `psh.api` | The API version string, `"0.1.0"` (semver, 0010). |
  | `psh.var` | A table view of the shell variables: read gives a string or `nil`; write sets; `nil` unsets. A read-only variable gives a Lua error. |
  | `psh.env` | The same for exported variables; a write exports. |
  | `psh.opt` | The history options of 0011: `history_size`, `ignore_dups`, `ignore_space`. Unknown names give a Lua error. Later slices add options here. |
  | `psh.alias(name, text)` | Defines an alias, as the `alias` builtin (0026). |
  | `psh.run(code)` | Runs shell code in the current shell environment (it can set variables and aliases) and gives `status, stdout, stderr`. Copy the capture of `subst::output` where it fits; the output must not deadlock on a large write (use a file, not a pipe that nobody reads). |

- The `lua 'chunk'` builtin runs a chunk in the same state. Outside an interactive shell it fails
  with `lua: only in an interactive shell` and status 2 (0010).
- Errors: an error in `config.lua` or in a `lua` chunk prints `psh: <file>:<line>: <message>` on
  stderr, and the shell goes on with what was set before the error (0003). A syntax error too.
- `os.exit(n)` ends the shell through the normal exit path (the `EXIT` trap runs, history is saved),
  not `std::process::exit`.
- Standard libraries: the safe set of mlua (no `debug`, no `ffi`).

## Your role: one worker on dev-02

One worker, in the `tdm` space `c1-lua` on dev-02, branch `c1-lua`. Start no other agents. Commit and
push the branch at each green step; never push `main`. `bd sync` (under zsh) at start and end; append
notes to psh-cvo.1 with `--append-notes` (never `--notes`); never close a task. Write your report to
`~/reports/build-c1-lua.md`, then stop. A question for the user goes in this terminal.

## Files to read

- AGENTS.md, spec/decisions/0001, 0003, 0010, 0011, 0017, 0026, 0028
- `crates/psh/src/script.rs` (`startup`, `source`, `run_text`), `crates/psh/src/shell.rs` (`Shell`,
  variables, `aliases`), `crates/psh/src/subst.rs` (`output`), `crates/psh/src/builtin.rs` (the table)
- `crates/psh/tests/interactive.rs` and `crates/psh/tests/common/` (the pty helper)
- `bench/bench.sh` (the first-prompt measure)

## Plan

Red first for each behavior, as rows of one table test in `interactive.rs` (a `config.lua` in a
scratch `XDG_CONFIG_HOME`):

1. `config.lua` sets `psh.var.X`, `psh.env.Y`, `psh.alias`; the prompt sees them.
2. Script mode, `-c` and `--pure` do not load it (the config writes a file; it must not exist).
3. An error on line 3 prints `config.lua:3:` and the shell still runs a command.
4. `psh.run("echo hi; x=1")` gives `0, "hi\n", ""` and `x` is set; a large output (1 MiB) does not hang.
5. `lua 'print(psh.var.HOME)'` interactive; `psh -c "lua 'x'"` fails with status 2.
6. `os.exit(3)` runs the `EXIT` trap and exits 3.
7. `psh.opt.ignore_dups = false` keeps a repeated line in the history.

Then the bench: the first-prompt measure loads a `config.lua` of about 50 lines (variables, aliases,
`psh.run`), so the budget of 0017 covers the config. `make bench` and `make bench-check` on dev-02.

## Constraints

- Budget: 450 net source lines.
- The static builds must work: `nix build .#psh-static-x86_64` and `nix build .#psh-static-aarch64`
  (the vendored Lua is C). If one fails, stop and ask the user before you edit `flake.nix`.
- Script mode never touches Lua: no Lua state, no link-time cost at run time. Check that
  `psh -c true` stays within 5% of `main` (`make bench`).
- Scratch folders: remove them by a literal path (`rm -rf /home/omega24/tmp/x`), never by a variable.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when:

- On branch `c1-lua`, on dev-02, once: `make check MUTANTS_JOBS=8`, `nix build .#psh` and both static
  builds pass; the branch is pushed.
- `PSH_POSIX_SUITES="yash m2 smoosh own" make posix`: the same counts as `main`.
- `make bench-check` passes; the report gives first prompt and `psh -c true` before and after.
- The Proof cells of the M3 checklist lines "Startup files and modes as in the 0003 table; `--pure`",
  "`.pshrc` guard" (its proof exists from I3: name it) and "Lua errors print file and line" are filled.
- A vhs tape `docs/evidence/c1-lua.tape`: a `config.lua` with a variable, an alias, `psh.run`, and an
  error line; then `psh` shows them and goes on. Record it with `docs/evidence/record.sh c1-lua` and
  put the GIF line and the last transcript frame in the report.
- The report gives the red and green results, the net source lines, and the binary size before and
  after (`ls -l target/release/psh`).
