# 0018: Finish M1

bd: psh-2h0.48

## Goal

The M1 exit check of decision 0020 passes: 100% of `yash-m1`, 100% of the smoosh target list, 100% of
own. Now: yash-m1 3995/4026, smoosh target 138/159, own 499/499 (dev-02, after brief 0017).

## Your role: one worker on dev-02

One worker, in the `tdm` space `m1-finish` on dev-02, branch `m1-finish`. Start no other agents. Commit
and push the branch at each green step; never push `main`. `bd sync` (under zsh) at start and end;
append notes to psh-2h0.48; never close a task. Write your report to `~/reports/build-m1-finish.md`,
then stop. A question for the user goes in this terminal.

## Files to read

- AGENTS.md ("Lean rules"), docs/known-issues.md, spec/decisions/0008, 0020, 0024
- `bd show psh-2h0.48` (the case list), `tests/posix/run.sh`, `tests/posix/skip.txt`

## Plan

1. Harness, decision 0020 (edit its text in the same commit):
   - A yash case that yash's own harness reports as `SKIPPED` (its prerequisite is a yash-only
     feature; dash skips it too) does not count in pass or total. 14 cases now (exit-p 115-186,
     testtty-p 10-42).
   - A smoosh test that needs job control or interactive mode counts for M2, as the yash `-i`/`-m`
     cases do: `builtin.jobs`, `builtin.kill.jobs`, `sh.monitor.bg`, `sh.monitor.fg`,
     `builtin.readonly.assign.interactive`, and any other you find. `run.sh` prints a target line for
     M1 and one for M2. One list in the harness names them.
   - The user approves now: `skip.txt` entries for the 6 cases that need `cat` and `echo` in the
     standard path (command-p 60, 275, 280; simple-p 172, 207, 270), with the reason "the host has no
     utilities in the standard path (confstr `_CS_PATH`); NixOS hosts have none". If psh's standard path
     is not `confstr(_CS_PATH)`, fix that first; it is a psh bug then, not a host case.
2. The real yash-m1 cases: alias-p 545, cmdsub-p 198, fnmatch-p 252, input-p 89, option-p 339, path-p
   93, redir-p 90 and 290, set-p 150, return-p 159 (passes unexpectedly: find out why yash expects a
   failure). builtins-p 344 (`jobs`) is M2: count it as M2 by the same rule as step 1.
3. The smoosh target tests that psh fails (except the M2 ones): builtin.dot.path, builtin.hash.nonposix,
   builtin.test.numeric.spaces.nonposix, builtin.trap.exitcode, builtin.trap.supershell,
   semantics.background.pipe.pid, semantics.backtick.ppid, semantics.-h.nonposix,
   semantics.pattern.hyphen, semantics.pattern.rightbracket, semantics.subshell.background.traps,
   semantics.subshell.break, semantics.traps.async, semantics.traps.inherit, semantics.var.dashu,
   semantics.wait.alreadydead.
4. For each case in steps 2 and 3: reproduce by hand with psh, dash and yash; a suite case that fails
   first; the fix. Where dash and yash differ, the POSIX text decides. Where POSIX leaves it open or the
   test needs a feature outside POSIX (the `.nonposix` tests): ask the user in this terminal before a
   `skip.txt` entry, with the section and text.

## Constraints

- Lean rules. Budget: 150 net source lines; over it, stop and say why.
- Scratch folders: remove them by a literal path (`rm -rf /home/omega24/tmp/x`), never by a variable;
  a variable in `rm -rf` stops you at a permission prompt.
- Record on dev-02 only (docs/known-issues.md). Never write an expected file by hand.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `flake.nix`, `.config/`
  or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when:

- On branch `m1-finish`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed.
- `make posix` prints 100% for `yash-m1`, the M1 smoosh target and own, or the report lists each case
  that is left, with the reason.
- The report gives the net source and test lines, each skip with the user's answer, and the M2 lists.
