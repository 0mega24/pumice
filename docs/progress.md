# Progress

Dated log, newest last. One line for each session.

- 2026-11-15: Project start. Wrote AGENTS.md, decision records 0001-0005, Cargo skeleton and flake.nix.
- 2026-11-15: Pushed to origin. Added lint, format and test-quality setup from lode (decision 0006), Makefile, CLI tests.
- 2026-11-15: Design rounds done. Decisions 0008-0019, roadmap, v1 checklist, 3-crate workspace, bd epics M1-M7.
- 2026-11-16: Brief 0001: POSIX harness (`make posix`, `make posix-record`), 102 own XCU tests, yash and smoosh flake inputs.
- 2026-11-16: M1 parser done: psh-syntax lexer and parser (0002), 303 tests, 0 missed mutants. Test time budget in 0006; make check 142 s.
- 2026-11-16: Project standard adopted, rules pruned to the global check budget, M1 replanned as slices (0022, 0023); S1 executor started.
- 2026-11-16: S1 executor core merged (psh runs scripts with literal words): own POSIX 35.9%, smoosh 12.4%.
- 2026-11-18: Decision 0024 (lean lints, format, test style). Brief 0004 merged: Rust 10,672 -> 8,946 lines, no logic change.
- 2026-11-18: Brief 0005 merged (test diet): Rust 8,946 -> 6,572 lines; mutants-all 808/351 caught/0 missed before and after; own POSIX suite in make test (94/176). Footgun guard planned (psh-0tq.3).
- 2026-11-18: Briefs 0006 (cleanup, parser under parse/, mutants cap_lints) and 0007 (strict Makefile, sccache, GitHub CI, decision 0025) merged.
- 2026-11-18: S2 parameters merged (brief 0008): own POSIX 201/244, smoosh 25.3%, yash 4.3%. Filed psh-8jd, psh-98g.
- 2026-11-18: S3 substitutions merged (brief 0009): command substitution, checked arithmetic, tilde; own POSIX 243/276, smoosh 37.6%, yash 4.4%. Closed psh-8jd.
- 2026-11-18: S4 control flow merged (brief 0010): if, while, until, for, case, functions, break, continue, return, globs; own POSIX 328/337, smoosh 53.2%, yash 9.9%. Filed psh-pqr.
- 2026-11-19: S5a builtins merged (brief 0011): ., eval, cd, read, printf, test, getopts, command and the rest; own POSIX 406/412, smoosh 62.9%, yash 14.1%. Filed psh-z36. S5b is psh-2h0.19.
- 2026-11-20: S5b signals and options merged (brief 0012, run on dev-02): trap, wait, kill, set -e -x -v -n, pipefail, aliases (0026); own POSIX 473/473, smoosh 72.6%, yash 15.5%. M1 slices done.
- 2026-11-20: M1 exit triage merged (brief 0013): smoosh target 136/159, yash 15.5% (97% of yash cases need -i/+m: interactive and job control), own 100%; 19 bd tasks psh-2h0.20-.38; 0020 drops both-fail triage.
- 2026-11-20: Brief 0014 merged: option table, +i/+m/-o at invocation, yash rate split. psh yash-m1 96.0% (dash 96.4%), yash-m2 32.3%; 163 M1 cases left in bd groups. Lean rules and a 75k soft size limit in AGENTS.md.
- 2026-11-20: Lean audit (0015, Codex) and cleanup (0016) merged: -17 source, -113 test lines; Rust source about 8,400 lines.
- 2026-11-22: Brief 0017 merged (three parallel jobs on dev-02): yash-m1 99.2% (3995/4026), smoosh target 86.8%, own 499/499. 31 yash-m1 and 21 smoosh-target cases left. Rust source about 8,750 lines.
- 2026-11-22: Brief 0018 merged; M1 exit check passes (dev-02): yash-m1 4009/4009, smoosh target 153/153, own 514/514. Decision 0027 (dash behavior for built-ins without a PATH search). Rust source 8,981 lines (soft limit 75,000). Open: psh-zxr (one SIGSEGV in wait/trapped-signal).
- 2026-11-22: Decision 0028 (each test needs a reason; mutants only in critical modules). Brief 0019 merged: make posix 6:02 -> 0:31 (M2-only yash files run with PSH_POSIX_SUITES=m2; smoosh and own in parallel), make test 11.6 -> 4.9 s, -372 test lines.
- 2026-11-22: Brief 0020 merged: parser test rows 725 -> 171 (one row kept per error message), -742 test lines; own-suite dedup skipped (data, fast).
- 2026-11-22: Brief 0021 merged: no nested trap actions (stack overflow in a signal storm, psh-zxr). M1 closed. Rust source about 8,985 lines.
- 2026-11-22: README and checklist match M1 (PR #2). PR flow and review principles (docs/review.md, PR #3): changes reach main only through PRs. M2 slices I1-I6 in the roadmap (PR #4).
- 2026-11-22: I1 Prompt merged (brief 0022, PR #5): interactive mode, psh-editor, pty tests. yash -i cases 2 -> 3505/4622, yash-m2 82%. Review found one critical (expansion error under command), fixed. +322 source lines.
- 2026-11-22: I2 Job control merged (brief 0023, PR #7): process groups, jobs/fg/bg, job IDs, Ctrl-Z, set -b. target-m2 0/5 -> 4/5, yash-m2 82.7%. Review found one critical (wait with WUNTRACED and no job control), fixed. +577 source lines. Evidence rules (PR #6).
- 2026-11-22: I3 History and startup merged (brief 0024, PR #8): shared history file, Up/Down/Ctrl-R, fc, ~/.profile, ~/.pshrc with its guard, --pure, is-interactive; decision 0029 (serde_json). U2 reached. Review: one critical (fc -e with a failed editor ran the command), fixed. +467 source lines.
- 2026-11-22: I4a Editor merged (brief 0025, PR #9): emacs keymap of named actions, multi-line buffer, wide characters (decision 0030, unicode-width), resize; redraw 19 µs per key in release. Review: one critical (Backspace at column 0), fixed. +447 source lines.
- 2026-11-22: I4b merged (brief 0026, PR #10): set -o vi (command mode, d/c/y with counts, undo, k/j, /), set -o emacs, kitty keyboard protocol with fallback. Review: one critical (vi count overflow), fixed. +450 source lines. I4 done.
- 2026-11-23: I5 merged (brief 0027, PR #11): highlighting from psh-syntax tokens, unknown commands marked, history suggestions, Tab completion; redraw about 100 µs release. Review: one critical (completed file names inserted unquoted: command injection), fixed. +415 source lines.
- 2026-11-23: I6 merged (brief 0028, PR #12): OSC 133/7, one poll event loop with a self-pipe (no idle wake-ups), history import builtin (zsh, bash, fish), make bench and bench-check (psh -c true 1.77 ms, first prompt 1.9 ms). Transient prompt and async segments moved to M3. Review: one critical (psh history import took a script operand), fixed as a builtin. +236 source lines. M2 slices done; the yash -i/-m cases are left (5826/7041).
- 2026-11-23: M2 signal matrix merged (brief 0029, PR #13): an interactive shell traps and resets signals ignored at start; -m children keep the start job signals; subshell trap resets; bg sets $!; a failed exec keeps an interactive shell; kill -- -pgid. yash-m2 5826 -> 7039/7041. Review: one critical (exec of a script without shebang resumed the shell), fixed. +72 source lines. Left for the M2 exit: yash fg-p:34, job-p:8 (race), smoosh readonly.assign.interactive.
- 2026-11-23: M2 last cases merged (brief 0030, PR #14): psh -i on a script file goes on after an error; job control takes /dev/tty and never spins (cause: a trap - TTOU shell stopped on tcsetpgrp and left the terminal with a dead group); exec gives the terminal back; wait keeps a reported status once. yash-m2 7041/7041, smoosh target-m2 5/5. Review: one finding (operandless wait kept reported pids), fixed. +66 source lines (budget 50; +15 from an orchestrator request).
- 2026-11-23: eval and dot syntax errors merged (brief 0032, decision 0031, PR #15): a syntax error in eval or . text ends a non-interactive shell, also under command (POSIX.1-2024; yash agrees, dash differs). Review: no findings. 1 source line.
- 2026-11-23: harness leak fixed (brief 0031, PR #16): each POSIX case runs with an environment mark that holds the work folder of the run; reap kills what holds it after the case. 0 processes left; run time unchanged. Review (orchestrator): the mark was the same for all runs, fixed.
- 2026-11-23: vi commands merged (brief 0033, PR #17): r, ~, ., n, N, [number]v, Backspace as a move, a count with cw; O is not in XCU. Review: two findings (v lost quotes in VISUAL; . after u repeated the undone change), fixed. +154 source lines (budget 150).
