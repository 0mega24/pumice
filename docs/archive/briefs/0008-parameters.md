# 0008: Parameters (slice S2)

bd: psh-2h0.3

## Goal

`psh` has variables, positional and special parameters, every XCU 2.6.2 `${..}` form, field splitting with
`IFS`, and the builtins `set`, `shift`, `export`, `unset` and `readonly`, with the output and exit status of
dash. Scripts like this work:

```sh
set -- "a b" c
IFS=:; x=one:two; printf '[%s]' $x "$@" ${y:-none} ${x%%:*} ${#x}
export PATH="$PATH:/opt/bin"; readonly x; unset y
```

## Your role: lead

You are an Opus lead. You may start up to 3 workers; this brief permits it.

1. Write the core yourself first, because the workers build on it: the variable table in `Shell`, the
   `Expanded` origin in `Field`, and the new `expand(sh, word, Mode)` entry (0023). Commit it on branch
   `2h0.3` before you split the work.
2. Split the rest into jobs with clear file boundaries. A sensible split:
   - variables and builtins: assignments (XCU 2.9.1), the environment, `export`, `unset`, `readonly`,
     `set`, `shift`, special parameters;
   - parameter expansion: all `Modifier` and `ParamOp` forms, and the pattern matcher that `#`, `##`,
     `%`, `%%` need;
   - field splitting and `"$@"` / `"$*"`.
   Each job gets a bd child of psh-2h0.3 and a sub-brief `docs/briefs/0008.N-slug.md` that points to this
   file for the rules.
3. Before each worker: run `omega-usage --advice`, then ask the user in this terminal to pick the model and
   reasoning level (2-4 options, the "pick:" line first). Wait for the answer.
4. Names `build-2h0.3.N`, worktrees `../pumice-2h0.3.N` from branch `2h0.3`. You read each diff and merge
   it into `2h0.3`. Clean up each worker, worktree and branch (`make prune` helps).
5. When all is merged, run the "Done when:" list once on `2h0.3` and report with `hc send <orchestrator>`.

## Files to read

- AGENTS.md, docs/roadmap.md ("How we build", "M1 slices"), docs/known-issues.md
- spec/decisions/0006, 0007, 0020, 0022, 0023, 0024
- POSIX.1-2024 XCU 2.5 (parameters and variables), 2.6.2 (parameter expansion), 2.6.5 (field
  splitting), 2.6.7 (quote removal), 2.8.1 (errors), 2.9.1 (simple commands, assignments, environment),
  2.13.1 (patterns), and the `set`, `shift`, `export`, `unset`, `readonly` pages
- `crates/psh/src/` (all; about 1,300 lines), `crates/psh-syntax/src/tree.rs` (`Parameter`, `Modifier`,
  `ParamOp`, `Assignment`)

## Plan (implement this; do not redesign it)

Patterns to copy: errors through `shell::report`; a feature of a later slice is one match arm that calls
`shell::unsupported`; system calls only in `sys.rs`; builtins as `Builtin` variants in `builtin.rs`.

Data structures:

- `Shell.vars: HashMap<Vec<u8>, Var>`, with `Var { value: Option<Vec<u8>>, exported: bool, readonly: bool }`.
  `value: None` is a variable that is exported or read-only but not set. One map lookup per expansion.
- `Shell.positional: Vec<Vec<u8>>`, `Shell.name` (`$0`), `Shell.last_bg: Option<Pid>` (`$!`).
- `Field` gets `Origin::Expanded` (0023). `expand` returns `Vec<Field>`: field splitting runs only on
  `Expanded` bytes; `"$@"` makes field breaks directly. `Mode::Single` (assignment values, redirection
  targets, here-document bodies) skips splitting.
- The environment of a child is built **before** `fork`, together with `argv` (bd psh-2h0.13): no
  allocation in the child. The child runs `execve` with that list.
- The pattern matcher: `fn matches(pattern: &Field, text: &[u8]) -> bool` with the origin mask (a quoted
  `*` is a plain byte), `*`, `?` and bracket expressions with ranges and `!`. Bytes, not characters
  (record from dash). Prefix and suffix removal try each cut length: O(n) matches of O(n·m) each; words
  are short. S4 uses the same matcher for `case` and pathname expansion; build it so, but add nothing
  that only S4 needs.

Rules:

- Assignments: before a special builtin they stay in the shell; before an external command they go only
  into that command's environment; alone they set shell variables. A read-only variable is an error
  (status 1, or exit for a special builtin, XCU 2.8.1).
- `set`: `--` and positional parameters, option letters stored in `Shell.options`; `-u` (nounset) and
  `-a` (allexport) act in this slice, others are stored for S5. `$-` shows them.
- `${v?msg}` and `set -u` errors exit a non-interactive shell (XCU 2.8.1).
- A script run as a new shell (no `#!`, `exec.rs::run_as_script`) gets only the exported variables.

Not in this slice (keep `unsupported`): tilde expansion, command and arithmetic substitution (S3),
pathname expansion, `case`, functions, loops (S4), traps, `set -e` and the other option effects (S5),
arrays and `${v//a/b}` (L2).

## Tests (0024 style)

- Script behavior: own POSIX suite cases under `tests/posix/<XCU section>/`, recorded from dash with
  `make posix-record`, added to `tests/posix/must-pass.txt` when psh passes. Cover each `ParamOp` with and
  without `:`, unset versus empty, `IFS` (default, custom, empty, unset, whitespace and non-whitespace),
  `"$@"` with 0, 1 and 3 parameters, the five builtins with their errors, and `export -p` / `readonly -p`
  output.
- The matcher and field splitting: table tests in `field/tests.rs` or a new module's `tests.rs`.
- Rust tests through the binary only for what a suite case can not show.
- Fill the Proof cells in docs/v1-checklist.md for parameter expansion and field splitting.

## Constraints

- No new crate. No change in `crates/psh-syntax` unless the tree lacks a fact you need: then stop and ask.
- Keep it lean: plain functions, no trait for one type, no layer that only forwards. A rough budget is
  1,000 new source lines; say why if you need more.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `flake.nix` or `.github/`.

## Done when:

- On branch `2h0.3`, once: `make check` and `nix build .#psh` pass, with zero missed mutants.
- `PSH_POSIX_SUITES=own make posix` and the full `make posix`: give the own, smoosh and yash pass rates
  before (own 94/176) and after.
- Your report gives the source and test line counts before and after, and each check you could not add.
