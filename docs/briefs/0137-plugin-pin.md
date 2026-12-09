# 0137: load a plugin only at its locked commit (plugin-pin)

## Goal

The README and the book say plugins are "pinned in a lock file". But `find` in
`crates/psh/src/builtin/plugin.rs` (about line 92) checks only that the clone folder exists. A clone that is
at another commit (a `git pull` or `git checkout` by hand, a half-done `plugin update`) loads with no word. Make
the load check the commit.

## Design

- In `find`, for a plugin from the lock (the `else` branch), compare the commit of the clone with the lock
  entry's commit. The clone is a detached checkout (`checkout` writes `--detach`), so `.git/HEAD` holds the
  full sha. Read that file; do not start a `git` process (startup time is a budget: decision 0045/0046 and
  `make bench`). A `.git` that is a file (worktree) or a HEAD that is a ref: treat as a mismatch.
- Mismatch: the plugin does not load. One line on stderr that names the fix, in the style of the
  "is not installed" line, for example
  `psh: plugin NAME is at 1a2b3c4, the lock says 5d6e7f8: plugin update NAME, or git -C DIR checkout 5d6e7f8`.
  The shell starts anyway (same as a plugin that is not installed).
- Folder sources (`/`, `~/`, `./`) have no lock entry: no change.
- Out of scope, write it in the book: changed files in the clone with the same HEAD are not found. The clone is
  in the user's own data folder; whoever can write there can also write `config.lua`. The pin is for a
  repeatable setup, not a security wall. Say that in one sentence in `docs/book/src/config/plugins.md`.

Red first: a row in the plugin git table of `crates/psh/tests/interactive.rs` (`plugin_git_rows` or
`plugin_git_update_rows`): add a plugin, move its clone to another commit with git, start psh, expect the line
and no plugin. Copy the helpers those rows use.

Budget: about 60 lines (source + test + docs), net.

## Your role: one worker on dev-02

One worker, in the `tdm` space `plugin-pin` on dev-02, branch `plugin-pin`. Start no other agents. Commit and
push the branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your
report to `~/reports/build-plugin-pin.md`, then stop. Ask questions for the user in this terminal, one at a time.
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
