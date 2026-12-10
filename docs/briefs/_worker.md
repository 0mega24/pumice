# Worker rules

Every brief links here. A brief names its topic (`<topic>`), its VM and what it may change; these rules hold for
every worker. A brief that needs another rule says so in its own Constraints.

## Your role

- One worker, in the `tdm` space `<topic>` on the VM the brief names (dev-02 by default), branch `<topic>`.
  Start no other agents.
- Commit and push the branch at each green step (`git push -u origin <topic>`). Never push `main`.
- Do not run `bd sync` and do not write to bd.
- Do not ask questions in the terminal: a blocker goes in the report under "Blocked", then stop.
- Write your report to `~/reports/build-<topic>.md`, then stop.

## Git

- A fix to an earlier commit of the branch is `git commit --fixup=<sha>`. Before you report, fold them with
  `GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`.
- Never merge main into the branch.
- Commit messages: `type(scope): subject`, lowercase. Each commit ends with the `Claude-Session:` line that the
  start prompt gives. No other trailer.

## Working

- Make file edits with the Edit or Write tool, not shell heredocs.
- Run long checks as `cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line.
- Run tests that start psh in a pty through `~/.config/herdr-core/sigclear setsid -w`.
- Load, stress or starvation tests run only in a capped scope:
  `systemd-run --user --scope -q -p AllowedCPUs=28-31 -p CPUQuota=400% <cmd>`.
- Never print the environment or secrets.

## Constraints

- No new crate, no flake input, no `.github/` change, no lock file change.
- Do not edit `AGENTS.md`, `docs/progress.md` or `docs/roadmap.md`.
- Do not change existing test rows. A row that fails because of the new behavior: stop and report it.
- The lean rules and the code rules in `docs/rules.md`: search before you write, table tests through the existing
  helpers, delete what your change makes dead, stay in the budget (over it: stop and say why).
- Comments say why, never history (0007; `make comments`).
- No private names in committed text: no host names, home paths or session links (only the trailer).
- Before you report: `flock -o /tmp/pumice-check.lock make check MUTANTS_JOBS=8 && nix build .#psh`.
  A check that fails twice: stop and report.

## Report

`~/reports/build-<topic>.md`: the red and green test output, the gate command and result, net source, test and
docs lines (`git diff --stat origin/main`), and "Blocked" if any.
