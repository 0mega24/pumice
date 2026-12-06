# 0003: Executor core (slice S1)

bd: psh-2h0.4

## Goal

`psh` runs scripts that use only literal and quoted words. `psh -c 'ls | wc -l'`, `psh script.sh` and
`printf 'echo a\n' | psh` work and give the same output and exit status as dash. This slice builds the
final process model of 0022 and the `Field` type of 0023. Later slices add to it; they do not replace it.

## Your role: lead

You are an Opus lead for this brief. You may start workers; this brief permits it.

1. Write the core yourself: `sys.rs`, `Shell`, `Field`, the run loop and the command dispatch. Workers build on
   these types, so settle them before you split the work.
2. Split the rest into jobs with clear file boundaries (for example redirections, invocation, `$'..'` and
   quoting, POSIX tests). Each job gets a bd child task of psh-2h0.4 and a sub-brief
   `docs/briefs/0003.N-slug.md`.
3. Before each worker: run `omega-usage --advice`, then ask the user in this terminal to pick the model and
   reasoning level (2-4 options, the "pick:" line first). Wait for the answer. At most 3 workers at a time.
4. Names `build-2h0.4.N`, worktrees `../pumice-2h0.4.N` made from branch `2h0.4`. A worker runs the fast
   tests of its area, `make lint` and `make mutants` once, at the end, and puts commands and results in its
   final message. You read each diff and merge it into `2h0.4`. Clean up each worker, worktree and branch.
5. When all is merged, run the "Done when:" list once on `2h0.4` and report with `hc send <orchestrator id>`.

## Files to read

- AGENTS.md, docs/roadmap.md (sections "How we build" and "M1 slices")
- spec/decisions/0006, 0007, 0020, 0021, 0022, 0023
- POSIX.1-2024 XCU 2.2 (quoting), 2.7 (redirection), 2.8.1 and 2.8.2 (errors and exit status), 2.9.1 (simple
  commands, command search), 2.9.2 (pipelines), 2.9.3 (lists), 2.9.4.1 and 2.9.4.2 (groups), 2.12 (shell
  execution environment), XCU chapter 3 `sh` (invocation), and the `exit`, `exec` and `:` pages
- crates/psh-syntax/src/lib.rs and tree.rs (the tree you run), crates/psh/src/main.rs, crates/psh/tests/cli.rs

## Scope

- `crates/psh/src/sys.rs`: all system calls, through `nix` (0022). The only module with `unsafe`.
- `Shell` state struct with what this slice needs: last status, options from the command line, the command
  hash table. Later slices add fields.
- `Field` and `Origin` (0023). Word parts in this slice: `Literal`, `Escaped`, `SingleQuoted`,
  `DollarSingleQuoted` (decode the XCU 2.2.4 escapes), and `DoubleQuoted` with these parts inside.
- Simple commands: command search (XCU 2.9.1.4: special builtins, then builtins, then `PATH`), exit status
  126 and 127, `128 + n` for a signal.
- Pipelines with `!`, and-or lists, `;` lists, `&` (no job control: stdin from `/dev/null`, XCU 2.9.3.1),
  subshells `( )`, brace groups `{ }`, redirections on compound commands.
- All redirections of 0021 (`<`, `>`, `>>`, `>|`, `<>`, `<&`, `>&`, `n>&-`), save and restore for
  builtins, here documents with a quoted delimiter or with a body that has no expansion part.
- Builtins: `:`, `exit`, `exec` (with and without a command).
- Invocation: `psh -c string [name [arg...]]`, `psh file [arg...]`, and a script on stdin when stdin is not
  a terminal. When stdin is the script, read only up to the end of each complete command, so that a command
  that reads stdin gets the rest (XCU chapter 3 `sh`, "INPUT FILES"). A terminal on stdin gives a clear
  "interactive mode is not available yet" error and exit status 2.
- Run one complete command at a time with `parse_next` (0022).

## Out of scope

- Parameters, command substitution, arithmetic, tilde, field splitting, pathname expansion (S2 to S4).
- `if`, `while`, `until`, `for`, `case`, function definitions (S4). Aliases (S5).
- A word part or a command kind that is not in this slice gives the error
  `psh: line N: <feature>: not supported yet` and exit status 2. Each such error is one match arm that a
  later slice replaces. No other placeholder code.

## Constraints

- New dependency: `nix` only, `default-features = false`, features `process`, `signal`, `fs`, `term`,
  `resource` (0022 permits it). Use the latest release. `make deny` must pass.
- `crates/psh-syntax`: no changes in this slice.
- A script file that is not valid UTF-8 gives a clear error and exit status 2. Add this to
  docs/known-issues.md as an open problem.
- 0006 and 0007 apply in full: `#[expect]` with a reason, `// SAFETY:` on each unsafe block, nothing beyond
  `pub(crate)`, assertion messages, zero missed mutants on the diff.
- Tests: own POSIX tests in `tests/posix/<section>/` for each behavior you add that no current test covers.
  Record the expected files with `make posix-record`; never write them by hand. Unit tests for `Field` and
  for the `$'..'` decoder. Black-box tests for invocation in `crates/psh/tests/cli.rs`.
- Fill the Proof cells in docs/v1-checklist.md for these lines: "Quoting", "Simple commands, pipelines,
  ...", "Redirections". If a line is only partly done, leave `-` and say why in the report.
- Do not edit docs/progress.md, docs/model-routing.md, AGENTS.md, the Makefile or flake.nix.
- Worktree `../pumice-2h0.4`, branch `2h0.4`. Do not set `CARGO_TARGET_DIR`.

## Done when:

- These give the same stdout and exit status as with `dash`: `psh -c 'ls | wc -l'`,
  `psh -c 'false || echo ok'`, `psh -c 'echo a >f; cat <f'`, `psh -c '(exit 3)'`,
  `psh -c 'echo "a  b" '\''c'\'' $'\''d\tx'\'''`, `psh -c '! true'`.
- `make check` passes. Run it with
  `hc run --bg --rm --name check-2h0.4 -- ~/.config/herdr-core/sigclear make check`.
- `nix build .#psh` and `nix build .#psh-static-x86_64` pass.
- `make test` is under 30 s and `make posix` against psh is under 2 min (0006).
- `make posix` pass rates for yash, smoosh and own are higher than the baseline (yash 2.5%, smoosh 0%,
  own 0%). The report gives the before and after numbers for each suite.
- The final message to the orchestrator has: result, the commands of this list and their output, the pass
  rates before and after, each `pub(crate)` item that other modules use, a table of worker jobs (model,
  result, rework rounds), and open problems. No report file.
