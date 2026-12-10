# 0155: the JSON error line of an exit has the exit status (agent-json, psh-fne)

## Goal

`psh --agent -c 'echo $NOPE'` writes `{"kind":"exec",...,"message":"NOPE: parameter not set","status":0,...}` and
exits 2. Decision 0012 (line 18): `status` is 0 only when the exit status is not known at the report. Here the shell
ends with 2, so the line must say 2. Fix it for every error that ends a non-interactive shell at once (nounset, a
special builtin error, a redirection error of a special builtin, an expansion error), not only nounset.

## Files to read

- `spec/decisions/0012-*.md` (the JSON contract), `crates/psh/src/shell.rs` (`json_error`, `json_exit`, `report`),
  the callers that end the shell after an error (`rg -n 'json_error\(' crates/psh/src`).
- `crates/psh/tests/cli.rs`: the agent JSON rows.

## Rules

- The schema does not change: same keys, same kinds. Only the value of `status` on a line whose error ends the shell.
- An error that does not end the shell (interactive, or inside `command`, or a non-special builtin) keeps status 0
  where the status is not known.
- The `--cmd-timeout` line followed by a `status` line is as 0012 says: do not change it.

## Tests (red first)

New rows in the existing agent JSON table: `echo $NOPE` (status 2 in the line, exit 2), `${x?gone}`, a special
builtin error (`set -o nosuch`), and one error that does not end the shell (status 0 stays).

Budget: about 40 lines.

## Your role

One worker on dev-02, topic `agent-json`. The rules for every worker: [`_worker.md`](_worker.md).

## Done when

- The rows were red first and are green; the gate passes; the branch is pushed; the report is written.
