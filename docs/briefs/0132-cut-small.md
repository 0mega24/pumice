# 0132: the last two real copies (Pumice Lean Plan, code cut)

## Goal

Remove the two copies that an Opus check confirmed as real (same rule, change together). Same behavior. After
this slice the code-cut track closes. The user asked for it; the merge needs their word.

## Work, one commit each

1. `Return` of a sourced file. Both callers of `script::run_sourced` map `Err(Flow::Return(status))` to
   `Ok(status)`: `sourced` (`crates/psh/src/script.rs`, about line 201) and `dot` (`crates/psh/src/builtin.rs`,
   about line 472). Move that mapping into `run_sourced` and delete it in both callers. The interactive
   `Flow::Error | Flow::Fatal` arm in `dot` stays where it is: `reload` needs those errors.
2. `dup3` in `crates/psh/src/sys.rs`. `move_fd` (about line 1045) and `dup_to` (about line 1102) have the same
   `dup3_raw` block with the same SAFETY comment. `move_fd` keeps its own `fd == target` case (it clears
   close-on-exec), and in the other case calls `dup_to(fd.as_raw_fd(), target)`; `fd` then drops and closes as
   now. Keep the `#[expect(unsafe_code, reason = ...)]` and SAFETY comments correct for what remains.

Not in this slice: the `BorrowedFd::borrow_raw` pattern (changing `unsafe` code for 7 lines is not worth it), and
everything else from the audit (different rules).

Budget: net negative, about -10 source lines.

## Your role: one worker on dev-02

One worker, in the `tdm` space `cut-small` on dev-02, branch `cut-small`. Start no other agents. Commit and push
the branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report
to `~/reports/build-cut-small.md`, then stop. Ask questions for the user in this terminal, one at a time. Git: a
fix to an earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main
into the branch. Make file edits with the Edit or Write tool, not shell heredocs. Run long checks as
`cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line. Run tests that start psh in a pty through
`~/.config/herdr-core/sigclear setsid -w`. Gates on dev-02 take turns: `flock -o /tmp/pumice-gate.lock <cmd>`.

## Constraints

- No new crate, no flake input, no CI change. Do not edit AGENTS.md, docs/progress.md, docs/roadmap.md or `.github/`.
- Do not change or delete existing tests. A failing test means the behavior changed: undo that commit.
- Before you report: `make quick`, `cargo nextest run -p psh`, `PSH_POSIX_SUITES=own make posix`,
  `make check MUTANTS_JOBS=8` (under flock), and `make mutants` with zero missed.
- If a check fails twice, stop and ask the user in this terminal.

## Done when

- Two commits, each green; the commands above pass; the branch is pushed; the report gives net source and test
  lines.
