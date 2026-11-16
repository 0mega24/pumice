# 0002 sub-briefs: common rules

Each sub-brief `0002.N-*.md` refers to this file. Read it first.

## Setup

- Your worktree is `../pumice-2h0.2.N` on branch `2h0.2.N`. Work and commit only there.
- Enter the dev shell for each command: `nix develop -c <cmd>`.
- Export these in your shell:

```sh
export CARGO_TARGET_DIR=/home/omega24/projects/pumice/target
export PUMICE_YASH_TESTS=/nix/store/7dd4x75afwbbvpjwjaq11jidh8cb72cf-source/tests
export PUMICE_SMOOSH_TESTS=/nix/store/3c2rdlj68h4n4xbbl4kwkj25yswv729r-source/tests/shell
export YASH=/nix/store/1psp3cm5ql7wqx0b6zbl5ry9fi39spd7-yash-2.61/bin/yash
```

## Files to read

- AGENTS.md, docs/briefs/0002-syntax.md (the parent brief: its Design section is the contract)
- spec/decisions/0006, 0007, 0008, 0021
- crates/psh-syntax/src/ (all files: the types and the core parser are settled)
- crates/psh-syntax/tests/syntax/main.rs and common.rs
- POSIX.1-2024 XCU chapter 2: the sections that your sub-brief names

## How the parser works

- `Parser` (src/lexer.rs) is one recursive-descent parser that also makes the token list. It keeps at
  most one open token (the piece): `open(kind)`, `close()`, `consume(kind, n)`. `skip_continuations()`
  removes `\<newline>` and splits the open piece around it.
- `peek_raw()` sees the next raw character. `cooked()` looks ahead with line continuations removed.
- Errors: `expected(what)` (kind `Incomplete` at end of input, else `Unexpected`), `unclosed(offset,
  msg)` for an open quote or construct, `error(kind, offset, msg)`. Each gives `Stop`; return it with
  `Err`. The top level records the error, skips to the next newline and continues.
- `enter()` / `leave()` count nesting depth. Call them around each recursive construct.

## Rules

- Change only the files that your sub-brief gives you. If a fix is necessary in another file, do not
  make it: describe it in your report.
- Do not edit `tests/syntax/main.rs` or `tests/syntax/common.rs`. Put a helper that only your module
  uses in your module.
- No new dependencies. No new `pub` items unless a test needs them; give the reason in the report.
- 0006 and 0007 apply in full: no `#[allow]`; each assertion has a message; test names say the behavior
  (`brace_group_needs_a_separator_before_close`); comments say only why or cite a POSIX section.
- Tests use only the public interface (`psh_syntax::parse`, `parse_next` and the tree and token types).
- When the POSIX text is not clear, do what `$YASH` does, and name the section in the test comment.
  Try a case with `$YASH -n -c '...'; echo $?`.
- Commits: Conventional Commits, scope `syntax`, lowercase, for example `feat(syntax): read here-document
  bodies`. Focused commits.

## Checks

Run these in your worktree. All must pass before you report.

```sh
nix develop -c cargo fmt --all --check
nix develop -c cargo clippy --workspace --all-targets --locked -- -D warnings
nix develop -c cargo nextest run -p psh-syntax
nix develop -c make comments
nix develop -c typos
```

Mutation test of your files (zero missed, zero timeouts). Use a separate target folder so that you do not
lock the shared one, and run it in place in your worktree:

```sh
CARGO_TARGET_DIR=/home/omega24/projects/pumice/target/mutants-2h0.2.N \
  nix develop -c cargo mutants --in-place -p psh-syntax -f crates/psh-syntax/src/<file>.rs
```

Do not edit files while it runs. If a mutant can not be killed because the mutated code is equivalent,
change the code so that the equivalent form is gone, or list the mutant in your report with the reason.

## Report

Write `docs/briefs/0002.N.report.md` (ASD-STE100 style): result, the commands and their result, each
grammar production or rule with the names of its tests, the mutants result, open problems. Commit it on
your branch. Then send `hc send t24t "0002.N done: <one line>"`, or `"0002.N stuck: <reason>"`.
