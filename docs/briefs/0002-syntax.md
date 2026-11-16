# 0002: psh-syntax lexer and parser

bd: psh-2h0.2

## Goal

`psh-syntax` parses all of the POSIX.1-2024 XCU 2.10 grammar into a typed syntax tree. The token stream is
lossless: the token texts, joined, give back the exact input. Parse errors give a line and a column. Input
that stops too early (open quote, open `if`, here document with no end line, trailing `&&`) gives an
`Incomplete` error, not a syntax error and not a panic, so that the line editor can run the parser on each
key press and the shell can show PS2.

## Your role: lead

You are an Opus lead for this brief. You may start workers; this brief permits it.

1. Read the files below and the `herdr` skill. Run `omega-usage --advice`.
2. Write the core yourself: token kinds, tree types, error type, the lexer and parser skeleton, and the
   public entry points. The workers build on these types, so settle them before you split the work.
3. Split the rest into jobs with clear file boundaries (for example: quoting and word parts, `${..}` and
   substitutions, here documents, compound commands, error recovery and `Incomplete`, corpus tests). For
   each job, make a bd child task of psh-2h0.2 and a sub-brief `docs/briefs/0002.N-slug.md`.
4. Models: Claude Sonnet medium (`sonnet-builder`) for build jobs, Claude Haiku (`builder`) for small or
   mechanical jobs (test tables, one production with a clear spec), `reviewer` (Haiku) for diff checks.
   Pick per job. At most 3 workers at a time.
5. Names: `build-2h0.2.N`. Worktrees: `../pumice-2h0.2.N`, branch `2h0.2.N`, made from branch `2h0.2`.
   Set `CARGO_TARGET_DIR=/home/omega24/projects/pumice/target`.
6. Rerun each worker's "Done when:" check yourself and read its diff before you merge it into `2h0.2`.
   Clean up each worker, worktree and branch after the merge. Close the bd child tasks you made. Do not
   close psh-2h0.2.
7. When all is merged, run the "Done when:" list below on `2h0.2`, write docs/briefs/0002.report.md, and
   report with `hc send <orchestrator id>`. Add to the report a table of each worker job: model, result,
   rework rounds. Do not edit docs/model-routing.md or docs/progress.md.

## Files to read

- AGENTS.md
- spec/decisions/0004, 0006, 0007, 0008, 0009, 0021
- POSIX.1-2024 XCU 2.2 (quoting, with 2.2.4 `$'..'`), 2.3 (token recognition), 2.4 (reserved words), 2.6
  (only to find where a word part ends), 2.7.4 (here documents), 2.9, 2.10 (grammar)
- crates/psh-syntax/, Cargo.toml (workspace lints), clippy.toml, Makefile

## Design (from 0021)

- One entry: `parse(src: &str) -> Parse`. `Parse` has the token list, the program and the error list. A
  second entry gives the next complete command from a byte offset, because the shell reads and runs one
  complete command at a time (XCU 2.10). `parse` is a loop over it.
- Tokens: kind and byte range. The parser classifies tokens in context (reserved word or word, `IO_NUMBER`,
  assignment word, here-document body), so the highlighter gets correct kinds. Blanks, comments and line
  continuations are tokens too.
- Tree: typed enums and structs, each node with a byte span. Program, complete command, and-or list,
  pipeline (with `!`), simple command (assignments, words and redirections in source order), compound
  commands (brace group, subshell, `for`, `case` with `;;` and `;&`, `if`, `while`, `until`), function
  definition, redirection (fd number, operator, target word or here document).
- Words have parts: literal, backslash escape, single quotes, `$'..'`, double quotes (with inner parts),
  parameter (`$x`, `$1`, `$@`, and `${..}` with its operator and inner word), command substitution `$(..)`
  (parsed into a nested program), backquotes (raw text plus the program parsed from the unescaped text),
  arithmetic `$((..))` (raw text only; psh-2h0.3 parses it).
- Here documents: the body is read after the next newline, attached to its redirection, with the delimiter,
  the quoted flag and the `<<-` flag.
- Errors: `SyntaxError { kind, offset, line, column, message }`. Line and column are 1-based; the column
  counts characters, not bytes. Kinds: at least `Incomplete` and `Unexpected`. After an `Unexpected` error,
  the parser skips to the next newline at depth 0 and continues, so that later commands get tokens and
  nodes.
- Nesting depth limit (for example 1000). Deeper input gives an error, never a stack overflow.

## Constraints

- No dependencies. Hand-written lexer and parser.
- No `|>` token (0004 adds it with the `data` feature). `|>` lexes as `|` then `>`.
- No alias substitution. It belongs to the executor tasks. Do not add a hook for it.
- Public items: only what the tests in `crates/psh-syntax/tests/` use. Everything else is private or
  `pub(crate)`. Each `pub` item needs a reason in the report.
- 0006 and 0007 apply in full: no `#[allow]`, assertion messages, zero missed mutants (`make mutants`),
  comments only say why, `make comments` passes.
- Tests through the public interface. One test module per grammar area. Test names say the behavior.
- Corpus tests in `crates/psh-syntax/tests/corpus.rs` read `PUMICE_YASH_TESTS` and `PUMICE_SMOOSH_TESTS`
  and, when it exists, `tests/posix/` in the repo. The test fails with a clear message when a variable is
  not set. For every file in the corpus:
  - the token texts give back the exact file;
  - every prefix that ends at a line break lexes and parses with no panic, and its tokens give back the
    prefix.
- An example `crates/psh-syntax/examples/check.rs`: `cargo run -p psh-syntax --example check -- FILE...`
  prints `FILE: ok` or `FILE:LINE:COL: message` and exits 1 if any file has an error.
- Do not touch `flake.nix`, `Makefile`, `tests/posix/` or `crates/psh`. Brief 0001 (psh-2h0.1) changes them
  at the same time. When the orchestrator tells you that 0001 is merged, rebase `2h0.2` on `main`.
- Fill the Proof cells of the first two M1 lines in docs/v1-checklist.md with the test paths.
- Commits: Conventional Commits, scope `syntax`, for example `feat(syntax): lex here documents`.

Paths until 0001 is merged (the same revisions that 0001 pins). Export them in your shell and in each
worker brief:

- `PUMICE_YASH_TESTS=/nix/store/7dd4x75afwbbvpjwjaq11jidh8cb72cf-source/tests`
- `PUMICE_SMOOSH_TESTS=/nix/store/3c2rdlj68h4n4xbbl4kwkj25yswv729r-source/tests/shell`
- `YASH=/nix/store/1psp3cm5ql7wqx0b6zbl5ry9fi39spd7-yash-2.61/bin/yash`

## Done when:

- `nix develop -c make check` passes on `2h0.2`, with zero missed mutants.
- The corpus tests pass for all files.
- For each file in the yash `*-p.tst` and smoosh `*.test` corpus, the exit status of `$YASH -n FILE` and of
  the `check` example are the same. The report lists each file where they differ, with the POSIX section
  that shows psh-syntax is correct. Target: zero.
- The report lists the public items and the grammar productions with their test names.
