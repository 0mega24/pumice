# 0110: the pumice book, part 1 (B1)

## Goal

pumice needs real docs beyond the README and the man page. The user chose an mdBook in this repo (`docs/book/`), so a
change of behavior and its docs go in one PR, and a site can be published from it later (not in this slice). B1 makes
the book and its first chapters; B2 adds data, agent mode, restricted profiles, plugins and IPC.

## Design

1. **Book.** `docs/book/book.toml` and `docs/book/src/SUMMARY.md` with the full table of contents of both slices; the
   B2 chapters are listed as draft entries (mdBook `- [Title]()`), so the reader sees what comes. `mdbook` from nixpkgs
   in the dev shell (`flake.nix`, one line; no flake input). A `book` target in the Makefile group "Build":
   `mdbook build docs/book` to `target/book` (so it is ignored and cleaned with `target`). `make quick` does not build
   the book.
2. **B1 chapters** (`docs/book/src/`), in the public docs tone (`docs/demo`, README: lively, short paragraphs, real
   commands with real output; not spec prose):
   - `introduction.md`: what pumice is and is not, the modes, and where to start (short; link the README highlights
     instead of repeating them);
   - `install.md`: every install path of the README, plus the login shell, plus `psh --init-config`;
   - `getting-started.md`: the three startup files and who reads them (0003), a walk through the starter config
     (`examples/config.lua`) and `examples/pshrc`, the hint, `--pure`;
   - `interactive.md`: the line editor (keys of emacs and vi mode, the menus, suggestions, history search, job control,
     abbreviations, `timings`);
   - `scripting.md`: POSIX first (`--posix`), and the bash and zsh syntax that works, as short tables with an example
     each: the L2 and L3 features of `docs/v1-checklist.md`. What does not work yet, honestly (from `docs/known-issues.md`
     and the checklist);
   - `config/lua.md`: the Lua API reference: every `psh.*` function and table that a config may use (prelude.lua,
     lua.rs, plugin.lua, loader.lua, complete.lua), each with its signature, one line, and a short example. Group by
     topic: editor and keys, prompt and theme, abbreviations and binds, hooks and `psh.async`, completions, running
     commands and variables, options (`psh.opt`), integrations (`psh.use`), tables (`psh.table`). No invented API: each
     entry must exist in the code; leave out internal names (a leading `_`, `host.*`).
3. **Proof.** A test keeps the Lua reference true: in `crates/psh/tests/` (the table pattern of the area), every
   ```lua block of `docs/book/src/config/lua.md` loads as `config.lua` in an interactive psh with no error (as
   `the_examples_stay_valid` does for the README; reuse its helper, do not copy it). Add `docs/book/` to the nix source
   filter only if the test needs it in the sandbox (it does, if the test uses `include_str!`): run `nix build .#psh`
   once to prove it.
4. **Links.** README "Documentation": the book is built with `make book`; replace "A book is next." The man page SEE ALSO
   gets one line. No hosting yet.

Not in B1 (YAGNI): the B2 chapters, a site workflow or Pages (a CI change, later, with the user's OK), a theme or custom
CSS, search tuning, translations, generated API docs.

Budget: docs about 900 lines in total; Rust test about 30 lines; Makefile and flake about 5.

## Your role: one worker on dev-01

One worker, in the `tdm` space `book-core` on dev-01, branch `book-core`. Start no other agents. Commit and push the
branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-book-core.md`, then stop. Ask questions for the user in this terminal, one at a time. Git: a fix to an
earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main into
the branch. Make file edits with the Edit or Write tool, not shell heredocs, and quote paths in `rm`
(`rm -f -- "${d:?}"/x`). Run long checks as `cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line, never
for a pattern that a clean run may not print.

## Constraints

- No Rust source change; only the test. No new crate, no flake input.
- Every command shown with output is run with the `psh-full` build of this branch in a scratch `HOME` (`mktemp -d`);
  paste the real output. No real user names or paths in shown output. Never print the environment or a secret.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, `.config/` or `.github/`.
- If you go over the budget, stop and ask the user with the numbers. If a check fails twice, stop and ask the user in
  this terminal.

## Done when

- `make book` builds with no warning; `make quick` passes.
- The Lua reference test was red with a wrong call (try one, then remove it) and is green; `cargo nextest run -p psh`
  for that test file and `nix build .#psh` pass. The branch is pushed.
- The report lists each chapter with its line count, each command shown with output and where it ran, and the API
  names in the reference with the file that defines each.
