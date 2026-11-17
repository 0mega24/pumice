# 0003 common: rules for the workers of brief 0003

Each sub-brief of 0003 (`0003.N-slug.md`) points here. Read this file first.

## Files to read

- AGENTS.md, docs/known-issues.md
- docs/briefs/0003-executor-core.md (Scope, Out of scope, Constraints)
- spec/decisions/0006, 0007, 0021, 0022, 0023
- The executor core in `crates/psh/src/` (all files; about 800 lines) and `crates/psh/tests/exec.rs`
- `crates/psh-syntax/src/tree.rs` (the tree you run)

## The core

These `pub(crate)` items exist. Use them; do not make a second copy.

| Module | Items |
|---|---|
| `sys` | `Child`, `init`, `ignore_interrupts`, `spawn`, `wait`, `exit`, `exec`, `pipe`, `move_fd`, `close`, `is_executable`, `is_regular`, `is_noexec`, `error_text` |
| `shell` | `Shell { status, options, hash }`, `Options { noclobber }`, `Flow::Exit`, `Exec`, `child_status`, `report`, `report_line`, `unsupported` |
| `field` | `Origin { Quoted, Literal }`, `Field { push, mark_quoted, parts, has_quoted_part, into_bytes }` |
| `expand` | `Unsupported { offset, feature }`, `expand(word)` |
| `exec` | `run_list`, `exec_external`, `search` |
| `builtin` | `Builtin { find, run }` (`:`, `exec`, `exit`) |
| `script` | `run(sh, src)`, `run_file(path)` |

- All system calls go through `sys.rs`. `nix` and `unsafe` are used only there. Each `unsafe` block has a
  local `#[expect(unsafe_code, reason = "...")]` and a `// SAFETY:` comment.
- Error messages: `shell::report(src, offset, ...)` writes `psh: line N: message` to stderr.
- A feature of a later slice is one match arm that calls `shell::unsupported` (`psh: line N: <feature>: not
  supported yet`, the shell exits with 2). No other placeholder code.
- A command in a child: `sys::spawn(|| child_status(...))`, then `sys::wait`.

## Rules

- 0006 and 0007 apply in full: `#[expect]` with a reason, never `#[allow]`; nothing beyond `pub(crate)`;
  assertion messages; comments say why, never history or process; zero missed mutants in changed lines.
- No new crate. No change in `crates/psh-syntax`.
- Do not edit docs/progress.md, docs/model-routing.md, docs/v1-checklist.md, AGENTS.md, the Makefile,
  flake.nix, or the files of another sub-brief, except where your sub-brief says so.
- Own POSIX tests: `tests/posix/<section>/<name>.sh`, first comment line names the XCU section. Record the
  expected files with `make posix-record`; never write them by hand. Commit only the files of your tests
  (`git status` must show no change to other expected files).
- Commands that can hang or run long (nextest, mutants, posix) go through the helper of
  docs/known-issues.md: `~/.config/herdr-core/sigclear <cmd>`.
- Each worktree builds in its own `target/`. Do not set `CARGO_TARGET_DIR`.
- Commit on your branch with Conventional Commits (`type(scope): subject`, lowercase). Do not merge.
- Do not start agents.

## Done when:

Run each once, at the end, and put each command and its result in your final message:

- `~/.config/herdr-core/sigclear nix develop -c cargo nextest run -p psh`
- `make lint`
- `~/.config/herdr-core/sigclear make mutants BASE=<base commit of your sub-brief>`: zero missed.
- `PSH_POSIX_SUITES=own ~/.config/herdr-core/sigclear make posix`: the own pass rate before your change
  (on the base commit) and after.

The final message also lists: each new `pub(crate)` item, each deviation from dash that you found, and
open problems. Report with `hc send <lead terminal> "<message>"`.
