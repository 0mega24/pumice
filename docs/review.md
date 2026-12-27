# Review

How a change gets to `main`, and what a review checks. AGENTS.md points here.

## Flow

1. One topic is one branch and one pull request. Nobody pushes to `main`. The rulesets of
   the repository require a green `ci-passed` there, and refuse a force push and the deletion of the branch.
2. The worker commits on its branch, pushes it, and runs its "Done when:" check on dev-02.
   Before each PR that changes code or tests it also runs `make test-ubuntu`, which finds what only a CI runner shows.
3. The orchestrator opens the PR (`gh pr create --base main --head <topic>`). The body gives the
   evidence below.
4. CI runs on the PR. `ci-passed` must be green. CI runs on the merge result, so it is the merge
   check; the orchestrator does not run `make check` again. After a change of the PR's base branch, close and
   reopen the PR: the base decides which lanes run, and only a reopened PR starts a run with the new one. A re-run
   keeps the old base.
5. Review (below). The worker fixes the findings on the same branch.
6. Before the merge, the branch history is clean: changes from `main` come by `git rebase origin/main`, never by
   merging `main` into the branch; a fix to an earlier commit is `git commit --fixup=<sha>`; then
   `GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` folds the fixups, and each commit is one logical
   step that builds. Push with `git push --force-with-lease`; CI on that head is the merge check.
7. Merge with a merge commit: `gh pr merge <n> --merge --subject "<type(scope): topic summary>"
   --body "<3 to 10 lines: what changed and why>"`. `git revert -m 1 <merge>` removes the whole topic. The branch
   `origin/<topic>` stays on GitHub as history; after the merge, only the local `tdm` spaces are deleted
   (`tdm delete -d <topic>` on each machine).
8. The log lines (docs/progress.md, docs/model-routing.md) are a commit on the branch before the merge, so that
   `main` changes only through merges of PRs.
9. Before the merge, the docs that a user reads match the change: README ("Works today" and its demos, "Status"),
   `docs/v1-checklist.md`, `--help` text, and the man page. The "Docs" part of the PR body names each file that
   changed, or says why none had to.

## PR body

The PR is opened at the first push, so CI runs early. From that first push its body is a real one, from
`.github/pull_request_template.md`: "What and why" in full (what a user gets, an example, the design, the
decisions), and each later part marked "Pending" with what will go there. A note at the top says the work is in
progress. The orchestrator updates the body (`gh pr edit <n> --body-file <file>`) at each step: gate, review, fixes,
recording. Before the merge, no part is "Pending" and the in-progress note is gone:

- The body is for a reader who did not see the work: what changed for a user, then the proof.
  No terminal names, no worker chatter, no "this PR fills as it pushes".
- Each part of the template is filled, or deleted when it does not apply.
- Numbers are copied from command output, not from memory: the gate lines, the suite counts, the
  net lines.
- The review part lists each finding with its fix commit, also when the fix was in the test or the
  record, not the code.
- Choices of the user during the work (questions in the terminal) are named in "Differences".
- A PR with a one-line body, or a merge with a part still "Pending", is a process error.

## Evidence

A PR body shows what the change does, not only that checks passed. It gives:

- the goal and the brief, in two lines;
- each check that ran, with its command and the last lines of its output (`make check`, `nix build`);
- `make posix` counts before and after, as a table;
- the red and the green result of the new tests: the test name and the failure text before the fix;
- the net source and test lines;
- the review findings and how each one was fixed (added after the review).

A change that a person sees in a terminal (interactive mode, the editor, prompts, job control, CLI
options, messages) also gets a recording of a real session:

1. Write `docs/evidence/<topic>.tape` (vhs) that shows the new behavior and one error case. Copy the
   settings of `docs/evidence/i1-prompt.tape`. Start `psh` with `env -u PS1`, so no prompt of the
   recording shell leaks in.
2. On dev-02, after `make build`: `docs/evidence/record.sh <topic>`. It puts the GIF and a text
   transcript on the `evidence` branch (it never merges) and prints the Markdown for the PR body.
3. The tape merges with the PR, so the recording can be made again.

## Who reviews

- A PR that changes code gets one review pass by a reviewer that did not write it: a new agent with
  only the PR number and this file, read-only. The reviewer also checks that the evidence shows the
  behavior that the PR claims. It reads `gh pr diff <n>` and the code around each
  change, not the worker's report. It writes its findings as one PR comment.
- A docs-only PR: the orchestrator reads the diff. No reviewer agent.
- A second pass only when a critical fix changed the design.

## What a review checks

In this order. Stop at the first critical finding and report it.

1. Correctness. The change does what its brief says. Check the edge cases and the error paths. For
   shell behavior, the POSIX text decides: give the XCU section.
2. Contracts. Each contract in docs/rules.md ("Contracts that must not break"). A break is critical.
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
