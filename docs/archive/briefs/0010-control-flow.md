# 0010: Control flow (slice S4)

bd: psh-2h0.9

## Goal

`psh` runs `if`, `while`, `until`, `for`, `case` (with `;&`), function definitions and calls, `return`,
`break` and `continue`, and pathname expansion, with the output and exit status of dash. Scripts like
this work:

```sh
greet() { for n in "$@"; do case $n in a*|b?) echo "hi $n";; *) return 3;; esac; done; }
greet ann bo; echo $?
for f in src/*.rs; do if [ -s "$f" ]; then continue; fi; echo "$f"; done
i=0; while :; do i=$((i + 1)); [ "$i" -ge 3 ] && break; done; until false; do break; done
```

## Your role: lead

You are an Opus lead. You may start up to 3 workers; this brief permits it. Same process as brief 0008
(read its "Your role" section): write the core first and commit it on branch `2h0.9`, split the rest into
jobs with sub-briefs `docs/briefs/0010.N-slug.md`, ask the user in this terminal to pick each worker's
model after `omega-usage --advice`, merge each job into `2h0.9`, and report with
`hc send <orchestrator>`. Write `hc wait` with `--timeout 3600`.

The core: the new `Flow` variants and the loop and function state in `Shell`, `if`, `while` and
`until`. A sensible split for the rest: (1) `for`, `break`, `continue`; (2) functions, `return`,
`unset -f`; (3) `case` and pathname expansion (both use the matcher in `pattern.rs`).

## Files to read

- AGENTS.md, docs/known-issues.md, spec/decisions/0006, 0007, 0022, 0023, 0024
- POSIX.1-2024 XCU 2.6.6 (pathname expansion), 2.9.1.1 (command search order), 2.9.4 (compound
  commands), 2.9.5 (functions), 2.13 (patterns, and 2.13.3 for file names), and the `break`,
  `continue`, `return` pages
- `crates/psh/src/` (all; about 3,500 lines), `crates/psh-syntax/src/tree.rs` (`CompoundKind`,
  `ForClause`, `CaseClause`, `CaseItem`, `CaseTerminator`, `IfClause`, `LoopClause`,
  `FunctionDefinition`)

## Plan (implement this; do not redesign it)

Patterns to copy: the `run_compound` dispatch in `exec.rs`; `Exec = Result<u8, Flow>`; builtins as
`Builtin` variants; `shell::report` for errors; `Pattern::new` and `Pattern::matches`; a later-slice
feature stays one `unsupported` arm.

Data structures:

- `Flow` gets `Break(u32)`, `Continue(u32)` and `Return(u8)`. A loop catches `Break(1)` and
  `Continue(1)` and passes `Break(n - 1)` and `Continue(n - 1)` up. `child_status` maps each new variant
  to a status as dash does (record `(break)` and `(return 4)` in a loop and a function).
- `Shell.loop_depth: u32` and `Shell.function_depth: u32`. `break n` with `n` above the depth stops at
  the outermost loop. `break`, `continue` and `return` outside a loop or function behave as in dash.
- `Shell.functions: HashMap<Vec<u8>, Rc<Function>>`, with `Function { body: CompoundCommand, src }`.
  `src` is the source text that the body's spans point into (the script, or a backquote's text). Share
  it with `Rc<str>`: one copy per source text, not one per function. A call clones the `Rc`, so the
  function can redefine or unset itself while it runs.
- A call saves `Shell.positional`, sets it to the arguments, runs the body, and restores it, also on
  `Err`. `Return(n)` stops at the call and gives `n`.

Rules:

- Command search (XCU 2.9.1.1): special builtins, then functions, then other builtins, then `PATH`.
- `if`, `while` and `until` statuses follow XCU 2.9.4 (no branch run gives 0; a loop that ran no body
  gives 0).
- `for name` with no `in` uses `"$@"`. The words expand as command words (with pathname expansion). A
  read-only `name` is an error as in dash.
- `case`: the subject expands with `Mode::Single`. Each pattern expands with `Mode::Single` and keeps the
  origin mask, so a quoted `*` is a plain byte. The first match runs; `;&` also runs the next body.
  If dash does not accept `;&`, check yash, and test it in Rust.
- Pathname expansion replaces the `unsupported` arm in `expand.rs`. Match per `/` component with
  `std::fs::read_dir`. A leading `.` only matches a pattern `.`, and `/` never matches a pattern. Sort
  the results by bytes (record with `LC_ALL=C`). With no match, the field stays unchanged. `set -f`
  (`Options.noglob`) turns it off. A component with no pattern byte is not read from the disk.

Not in this slice (keep `unsupported`): the footgun guard (M5), `set -e` and traps (S5), `local`, the
other XCU chapter 3 builtins (S5), aliases.

## Tests (0024 style)

- Suite cases under `tests/posix/2.9.4`, `2.9.5`, `2.6.6`, `2.13` and the builtin pages, recorded from
  dash with `make posix-record`, added to `tests/posix/must-pass.txt`. Cover: each compound command and
  its status, nested loops with `break 2` and `continue 2`, `break` above the depth, `return` with and
  without a status, recursion, positional parameters restored after a call, a function that redefines
  itself, command search order, `case` with `|`, quoted patterns, `;&` and no match, globs with `*`,
  `?`, brackets, a leading `.`, several components, no match, and `set -f`. Glob cases make their own
  files in a scratch folder.
- Pathname expansion: a table test in a new module's `tests.rs` only for what a suite case can not show.
- Fill the Proof cells in docs/v1-checklist.md for pathname expansion and the control-flow row.

## Constraints

- No new crate. No change in `crates/psh-syntax` unless the tree lacks a fact you need: then stop and ask.
- Keep it lean: plain functions, no trait for one type, no layer that only forwards. A rough budget is
  700 new source lines; say why if you need more.
- Suite cases must not use `/bin/*` paths or `getent`: the nix sandbox has neither.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `flake.nix` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal, as in S2.

## Done when:

- On branch `2h0.9`, once: `make check` and `nix build .#psh` pass, with zero missed mutants.
- The full `make posix`: give the own, smoosh and yash pass rates before (own 243/276, smoosh 37.6%,
  yash 4.4%) and after.
- Your report gives the source and test line counts before and after, each check you could not add, and
  any bd task you filed.
