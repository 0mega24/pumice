# 0139: one docs table for every command (docs-table, psh-uyl.6, D1)

## Goal

`help` knows 10 of 65 built-ins (`USAGES`, `crates/psh/src/builtin.rs` about 537), the data commands have their
usage text in a `match` (`usage()`, `crates/psh/src/data.rs` about 739), `man/psh.1` lists no built-in, and the
book names about six. Make ONE table the source for all of them, nushell style, with runnable examples that are
tests. This slice builds the machine with the current 10 rows plus the data rows that `usage()` has; slices D2-D4
fill the rows.

## Design (chosen; do not redesign)

- New file `crates/psh/src/builtin/docs.rs`: const data only, no crate imports.
  `pub(crate) struct Doc { name, kind, usage, summary, options: &[(&str, &str)], examples: &[(&str, &str)] }`
  (`examples` = script and expected stdout; `kind` = Special | Posix | Bash | Zsh | Data, an enum) and
  `pub(crate) const DOCS: &[Doc]`.
- `help <name>` reads `DOCS`; delete `USAGES`. The first output line keeps today's format exactly (bash-completion
  parses it). Without `-s`, after the usage line: the summary and one line per option.
- `usage()` in `data.rs` reads the same rows; delete its `match`. The error text stays the same.
- New black-box test `crates/psh/tests/docs.rs` that includes the same file
  (`#[path = "../src/builtin/docs.rs"] mod docs;`), so no lib crate and no CLI flag. One table test, three checks:
  1. The built-in names of `DOCS` equal `psh -c 'compgen -b'`. In this slice the 55 built-ins with no row are an
     explicit `const TODO: &[&str]` in the test, so the check passes now and D2/D3 shrink the list to empty.
  2. Each example runs through `common::PSH` (`-c`) and its stdout equals the row. Data rows run only with
     `--features data` (the existing data lane: see how other data tests are gated).
  3. The rendered pages equal the committed files; `PSH_DOCS_WRITE=1` writes them instead.
- Generated, committed files: `docs/book/src/reference/<name>.md` (one per row: usage, summary, options table,
  examples as console blocks) and `docs/book/src/reference/index.md` (a table by kind); a marked block in
  `docs/book/src/SUMMARY.md`; a marked `.SH BUILT-IN COMMANDS` block in `man/psh.1` (it stays committed: the flake
  and PKGBUILD install it from the tree). Markers: `<!-- docs:begin -->`/`<!-- docs:end -->` and the roff
  comment `.\" docs:begin`.
- `make docs`: runs that test with `PSH_DOCS_WRITE=1`. Drift fails the normal test lane with a message that says
  "run make docs". Copy the pattern of `help_names_every_long_option` in `crates/psh/tests/cli.rs` and `make
  posix-record`.
- Known gap for the orchestrator (no `.github` edit here): the docs-only rule in `.github/workflows/ci.yml` (about
  line 54) skips the test lane for changes under `docs/`. Say in the report which paths must count as code.

## Tests

Red first: the `docs.rs` test with check 1 and 3 before `DOCS` exists (it fails to compile or fails on the missing
files). Then `help echo`-style rows for the 10 current ones in cli.rs stay green. `make mutants` zero missed.

Budget: about 250 lines (source + test; generated pages do not count, give them separately).

## Your role: one worker on dev-02

One worker, in the `tdm` space `docs-table` on dev-02, branch `docs-table`. Start no other agents. Commit and
push the branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your
report to `~/reports/build-docs-table.md`, then stop. Ask questions for the user in this terminal, one at a time.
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
