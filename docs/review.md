# Review

How a change gets to `main`, and what a review checks. AGENTS.md points here.

## Flow

1. One topic is one branch and one pull request. Nobody pushes to `main`. GitHub does not protect the
   branch on this plan, so this is a rule, not a setting.
2. The worker commits on its branch, pushes it, and runs its "Done when:" check on dev-02.
3. The orchestrator opens the PR (`gh pr create --base main --head <topic>`). The body gives the goal,
   the brief, the check results and the net source and test lines.
4. CI runs on the PR. `ci-passed` must be green. CI runs on the merge result, so it is the merge
   check; the orchestrator does not run `make check` again.
5. Review (below). The worker fixes the findings on the same branch.
6. Merge: `gh pr merge <n> --merge --delete-branch`. A merge commit keeps the small commits, and
   `git revert -m 1 <merge>` removes the whole topic. Use `--squash` only when the commits are
   fix-ups with no value alone.
7. The log lines (docs/progress.md, docs/model-routing.md) go on the branch before the merge, so that
   `main` changes only through merges.

## Who reviews

- A PR that changes code gets one review pass by a reviewer that did not write it: a new agent with
  only the PR number and this file, read-only. It reads `gh pr diff <n>` and the code around each
  change, not the worker's report. It writes its findings as one PR comment.
- A docs-only PR: the orchestrator reads the diff. No reviewer agent.
- A second pass only when a critical fix changed the design.

## What a review checks

In this order. Stop at the first critical finding and report it.

1. Correctness. The change does what its brief says. Check the edge cases and the error paths. For
   shell behavior, the POSIX text decides: give the XCU section.
2. Contracts. Each contract in AGENTS.md ("Contracts that must not break"). A break is critical.
3. Safety.
   - Each `unsafe` has a `SAFETY:` comment that is true.
   - A signal handler only sets atomics. The child of a `fork` does nothing that can deadlock or
     depend on another thread.
   - File descriptors: closed or `O_CLOEXEC`; saved copies restored on every path.
   - No panic on user input: no `unwrap`, indexing or slicing that input controls.
   - Shell arithmetic is checked.
   - Trust boundaries: restricted mode, the IPC socket, plugin downloads (0002, 0013, 0014, 0015).
4. Tests (0028). Each new test has a reason. Script behavior is a suite case. Expected files are
   recorded, not written by hand. The critical modules have zero missed mutants.
5. Lean (AGENTS.md "Lean rules"). A second function that does the job of an existing one, a helper
   for one caller, code that the change made dead, a budget overrun.
6. Scope. Files or changes outside the brief.
7. Readability. Names say what a thing does. Comments say why (0007).

A review does not check formatting or lints: CI does.

## Findings

| Severity | Meaning |
|---|---|
| critical | Wrong result, crash, data loss, security hole, or a broken contract. |
| high | A bug in a likely path, or a critical module invariant with no test. |
| medium | A bug in an edge case, a lean rule broken, or code that is hard to follow. |
| low | Names, comments, small style points. |

Each finding gives:

- the place (`file:line`);
- what is wrong, in one sentence;
- an input or a sequence of steps that shows it (no finding without one);
- the fix, in one line.

Do not write a finding that says the code is fine. An empty list is a valid result.

Fix order: critical and high one at a time, each with its own check. Medium and low together, in one
`fix(...)` commit that lists them, with one check.
