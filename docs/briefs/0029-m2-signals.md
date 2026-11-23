# 0029: M2 exit: the yash signal matrix

bd: psh-xhl.10

## Goal

`PSH_POSIX_SUITES="yash m2" make posix` gives yash-m2 100%. Now it is 5826/7041. All 1,215 failures
are in the `sig*-p.tst` files. These files come from `signal_action_test` in yash `tests/signal.sh`,
which gives the expected result for each combination of: target (shell, child, exec), context (main,
subshell, cmdsub, async), sender, `-i`/`+i`, `-m`/`+m`, the disposition from the parent (default,
ignored), and the trap set outside and inside the context. Its `final_trap`, `default_action` and
`reset_action` lines are the full rule set. Read them first.

Failures seen on `main` (b220a1f), with the rule that psh breaks:

| Case | Expected | psh | Rule |
|---|---|---|---|
| sighup8 8001: USR1, main, `-i -m`, ignored at start, `trap -` | killed by USR1 | spared | An interactive shell can trap and reset a signal that was ignored at start. Only `+i` keeps it ignored. |
| sigurg6 7004: URG, `-i +m`, ignored at start, trap command | `trapped` | no output | Same rule. |
| sigtstp4 8000: TSTP, child, `+i -m`, ignored at start | `ok` (spared) | 148 (stopped) | A child of a `-m` shell gets the TSTP/TTIN/TTOU disposition of the shell's parent, not always the default. `sys::job_signals` now matches dash here. |
| sigint3 8022: INT, subshell, sender other, `+i -m`, outside trap command | killed by INT | `trapped` | A subshell resets a command trap to the default. |
| sigquit5 7015: QUIT, subshell, `-i +m`, `trap -` outside | killed by QUIT | spared | In a `-i` shell, a context with no own trap gets the default when the outside trap is not `keep` (`reset_action`). The interactive QUIT/TERM ignore must not reach the subshell. |

Per-file failure counts are in psh-xhl.10. To see the details of one file, run it directly:
`./ptwrap ./resetsig dash ./run-test.sh $psh sighup8-p.tst` in a copy of `$PUMICE_YASH_TESTS`
(with `resetsig`, `ptwrap`, `checkfg` built from their `.c` files), then read `sighup8-p.trs`.

Also: smoosh target-m2 4/5. Make `builtin.readonly.assign.interactive` pass, or tell the user why
it can not.

## Your role: one worker on dev-02

One worker, in the `tdm` space `m2-signals` on dev-02, branch `m2-signals`. Start no other agents.
Commit and push the branch at each green step; never push `main`. `bd sync` (under zsh) at start and
end; append notes to psh-xhl.10 with `--append-notes` (never `--notes`); never close a task. Write your
report to `~/reports/build-m2-signals.md`, then stop. A question for the user goes in this terminal.

## Files to read

- AGENTS.md, spec/decisions/0028
- yash `tests/signal.sh` (the rules), one `sig*-p.tst` file of each group
- `crates/psh/src/sys.rs` (`init`, `note_start`, `is_ignored`, `ignore_interrupts`, `job_signals`,
  `spawn`), `crates/psh/src/builtin/trap.rs` (`trap`, `in_child`, `set_interactive`, `INTERACTIVE`)
- XCU 2.11 (signals and error handling) and the `trap` page: "ignored on entry to a non-interactive
  shell"

## Plan

1. Red: run the m2 files on the branch base and save the failure list (`fail: yash ...` lines).
2. Green, one rule at a time, in the order of the table. After each rule, run only the affected
   `sig*` files and commit when the count goes up and nothing that passed fails.
3. Keep one place for each rule. The "ignored at start" state is already in `note_start` and
   `is_ignored`: extend that state; do not add a second table.
4. Where a case expects behavior that dash does not have, follow yash and the XCU text, and say so in
   the comment (the comment says why, not history).
5. Last: the smoosh case.

## Constraints

- Budget: 80 net source lines. No Rust test: the yash cases are the proof.
- No new module, trait or option. No `skip.txt` entry without the user's word.
- Scratch folders: remove them by a literal path (`rm -rf /home/omega24/tmp/x`), never by a variable.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `flake.nix`,
  `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when:

- On branch `m2-signals`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed.
- `PSH_POSIX_SUITES="yash m2 smoosh own" make posix`: yash-m1 4009/4009, yash-m2 7041/7041, smoosh
  target and target-m2 100%, own 100%.
- The M2 Proof cells in docs/v1-checklist.md that these cases prove are filled.
- The report gives the red and green counts, the rules changed, and the net source lines.
