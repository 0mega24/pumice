# 0157: two test flakes under load (test-flakes, psh-87x, psh-lan)

## Goal

1. psh-87x: in `crates/psh/tests/interactive.rs` `integration_rows`, the mcfly row failed on a loaded VM because
   the `post_exec` hook "took over 1 s" (psh warns when a hook is slow). The fake `mcfly` on `PATH` is the slow part.
   Make the row hold under load without weakening what it checks (the hook runs `mcfly add` with the exit code),
   for example a fake that does less work, or a row that does not count the warning as a failure if the warning is
   not what the row tests. Check the other integration rows for the same pattern.
2. psh-lan: `crates/psh/tests/restricted.rs` makes a fixture folder `/tmp/psh-layers-<pid>`. Parallel mutants
   jails can run with the same pid and share it. Give each run its own folder (for example from `tempfile`-style
   unique names the tests already use, or the pid plus a random suffix); the profiles that name the folder must
   still find it.

## Steps

- Red: reproduce each under a capped load (see `_worker.md`): the mcfly row in a loop with busy loops; for psh-lan,
  two runs of the restricted test at once with a forced equal folder name. Give the failure counts.
- Green: 50 runs under the same load, 0 failures, for each.

Budget: about 40 lines.

## Your role

One worker on dev-02, topic `test-flakes`. The rules for every worker: [`_worker.md`](_worker.md).

## Done when

- The red counts and the green counts are in the report, with each cause; the gate passes; the branch is pushed.
