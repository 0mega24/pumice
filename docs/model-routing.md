# Model routing

## Project overrides

- Review of a code PR (docs/review.md): Codex sol medium, read-only (`codex-reviewer`). The user's
  standing choice (2026-11-22); no question each time.
- Other jobs: the global routing table in the `herdr` skill.

## Log

The orchestrator adds a row after each worker job.

| Date | Job | Model | Result | Rework |
|---|---|---|---|---|
| 2026-11-16 | 0001 POSIX harness (psh-2h0.1) | Claude Sonnet medium | accepted: 3 suites, 103 own tests, `make posix` | 1 (restore `;&` test, revert typos.toml) |
| 2026-11-16 | 0002 psh-syntax lead (psh-2h0.2) | Claude Opus high (lead) | accepted: core, split into 5 jobs, 303 tests, 0 missed mutants | 1 (orchestrator: mutants out of shared target dir) |
| 2026-11-16 | 0002.1 parameter expansion | Claude Sonnet medium | accepted | 0 |
| 2026-11-16 | 0002.2 here-documents | Claude Sonnet medium | accepted; 2 lead fixes after merge | 0 |
| 2026-11-16 | 0002.3 quoting and substitutions | Claude Sonnet medium | accepted | 0 |
| 2026-11-16 | 0002.4 command grammar, errors, recovery | Claude Sonnet medium | accepted | 1 (list item span) |
| 2026-11-16 | 0002.5 corpus tests and yash comparison | Claude Sonnet medium | accepted | 0 |
| 2026-11-16 | 0003 S1 executor core lead (psh-2h0.4) | Claude Opus high (lead) | accepted: core, 3 jobs, 431 tests, own POSIX 35.9% | 1 (review batch; 2 check fails: comment word, equivalent mutants) |
| 2026-11-16 | 0003.1 redirections and here documents | Claude Sonnet medium | accepted | 0 |
| 2026-11-16 | 0003.2 invocation, script on stdin | Claude Sonnet medium | accepted | 0 |
| 2026-11-16 | 0003.3 $'..' decoder and own POSIX tests | Claude Sonnet medium | accepted | 0 |
| 2026-11-16 | 0003 review (sys, redir, exec) | Claude Sonnet high | 0 critical/high, 3 medium, 6 low; 5 fixed, 1 filed | - |
| 2026-11-18 | 0004 lean lints and format (psh-2h0.14) | Claude Sonnet medium | accepted after 2 follow-ups: wrapper -> file cfg(test); mixed comment blocks -> type docs | 0 |
| 2026-11-18 | 0005.1 syntax tests as tables (psh-2h0.15.1) | Claude Opus high | accepted: syntax tests 3742 -> 1903 lines, 300 -> 56 tests (about 740 rows); 1 API drop, resumed | 0 |
| 2026-11-18 | 0006 code cleanup (psh-2h0.17) | Claude Sonnet medium | accepted: 8 commits, cap_lints 351 -> 551 caught, 2 test gaps filled, parser under parse/ | 0 |
| 2026-11-18 | 0007 tooling, CI, sccache (psh-2h0.18) | Claude Sonnet medium | accepted: strict Makefile, quick/fix/prune, nix and actions lints, sccache, GitHub CI | 0 (one permission prompt on a heredoc) |
| 2026-11-18 | 0008 S2 lead (psh-2h0.3) | Claude Opus high (lead) | accepted: own 94/176 -> 201/244, smoosh 25.3%, yash 4.3%, +1040 src lines | 3 check fails (comment words, posix test timeout -> parallel, missed mutants -> 2 tests) |
| 2026-11-18 | 0008.1 vars and builtins | Claude Sonnet medium | accepted; 12 missed mutants fixed by lead | 1 |
| 2026-11-18 | 0008.2 ${..} forms and pattern matcher | Claude Sonnet medium | accepted | 0 |
| 2026-11-18 | 0008.3 field splitting and "$@" | Claude Sonnet medium | accepted | 0 |
| 2026-11-18 | 0009 S3 lead (psh-2h0.8) | Claude Opus high (lead) | accepted: own 201/244 -> 243/276, smoosh 25.3% -> 37.6%, yash 4.4%, +434 src lines | 2 check fails (nix sandbox: getent, /bin paths) |
| 2026-11-18 | 0009.1 tilde, here-doc, redirection words | Claude Sonnet medium | accepted; closes psh-8jd | 0 |
| 2026-11-18 | 0009.2 checked arithmetic evaluator | Claude Sonnet medium | accepted; 1 lead fix (`&&` short circuit on non-numeric) | 0 |
| 2026-11-18 | 0010 S4 lead (psh-2h0.9) | Claude Opus high (lead) | accepted: own 243/276 -> 328/337, smoosh 37.6% -> 53.2%, yash 9.9%, +351 src lines | 3 check fails (comment word, clippy one-row loop, 6 missed mutants in core) |
| 2026-11-18 | 0010.1 for, break, continue | Claude Sonnet medium | accepted | 0 |
| 2026-11-18 | 0010.2 functions, return, unset -f | Claude Sonnet medium | accepted | 0 |
| 2026-11-18 | 0010.3 case and pathname expansion | Claude Sonnet medium | accepted; left a one-row table loop (clippy) | 1 |
| 2026-11-19 | 0011 S5a lead (psh-2h0.5) | Claude Opus high (lead) | accepted: own 328/337 -> 406/412, smoosh 53.2% -> 62.9%, yash 14.1%, +1669 src lines (budget 1100: printf, ulimit) | 2 gate fails (10 missed mutants, nix sandbox setuid) |
| 2026-11-19 | 0011.1 cd pwd umask ulimit times hash type command | Claude Sonnet medium | accepted | 0 |
| 2026-11-19 | 0011.2 read echo printf getopts | Claude Sonnet medium | accepted | 0 |
| 2026-11-19 | 0011.3 test and [ | Claude Sonnet medium | accepted; 10 missed mutants fixed by lead | 1 |
| 2026-11-20 | 0012 S5b lead (psh-2h0.19), dev-02 | Claude Opus high (lead) | accepted: own 406/412 -> 473/473, smoosh 72.6%, yash 15.5%, +948 src lines; decision 0026 | 2 gate fails (3 missed mutants in core, 10 mutant timeouts) |
| 2026-11-20 | 0012.1 wait, kill, $! | Claude Sonnet medium | accepted; signal cases with sleep and open pipes rewritten by lead | 1 |
| 2026-11-20 | 0012.2 set -e -x -v -n, pipefail | Claude Sonnet medium | accepted; deleted shell::unsupported, kept at merge | 0 |
| 2026-11-20 | 0012.3 aliases (0026) | Claude Sonnet medium | accepted | 0 |
| 2026-11-20 | 0013 M1 exit triage (psh-2h0.10, .11), dev-02 | Claude Sonnet medium | accepted: smoosh-ref.txt, limit.c tty fix (posix 15 min -> 1 min), 19 bd tasks; orchestrator found the sighup7-p cause | 1 (blocked on sighup7-p hang) |
| 2026-11-20 | 0014 invocation options (psh-2h0.20, .27), dev-02 | Claude Sonnet medium | accepted: one option table (-9), +i +m -o at invocation, yash-m1/m2 split; psh yash-m1 96.0% (dash 96.4%) | 0 |
| 2026-11-20 | 0015 lean audit, dev-02 | Codex sol medium | accepted: 13 items, est. 144 lines; codebase already lean | 0 |
| 2026-11-20 | 0016 lean cleanup, dev-02 | Claude Sonnet medium | accepted: -17 source, -113 test lines, no behavior change | 0 |
| 2026-11-22 | 0017 m1-stdin, dev-02 | Claude Sonnet medium | accepted: stdin continuation, LINENO, command exec; +31 src | 0 |
| 2026-11-22 | 0017 m1-builtins, dev-02 | Claude Sonnet medium | accepted: 12 builtin groups, 18 approved skips; +212 src (budget 200) | 0 |
| 2026-11-22 | 0017 m1-words, dev-02 | Claude Sonnet medium | accepted: aliases at keywords, ${..} words, patterns, tilde, async signals; +108 src; one hand-written .out removed at merge | 1 (missed mutant after merge, fixed by orchestrator) |
| 2026-11-22 | 0018 m1-finish, dev-02 | Claude Sonnet medium | accepted: M1 exit; +236 src (budget 150, approved); set -h removed then restored on user correction | 1 (set -h reverted) |
| 2026-11-22 | 0019 thin-tests, dev-02 | Claude Sonnet medium | accepted: -372 test lines, make posix 6 min -> 31 s; restored 2 tests after mutants-all | 0 |
| 2026-11-22 | 0020 thin-parser, dev-02 | Claude Sonnet medium | accepted after one fix: mutant cover dropped 38 error messages, one row each restored; own step skipped | 1 |
| 2026-11-22 | 0021 m1-close, dev-02 | Claude Sonnet medium | accepted: cause confirmed, +4 src | 0 |
| 2026-11-22 | 0022 I1 prompt, dev-02 | Claude Opus high | accepted after review fix (Flow::Fatal); +322 src (budget 600) | 1 (review: critical) |
| 2026-11-22 | PR 5 review | Codex sol medium | 1 critical (expansion error under command), confirmed with yash and bash | - |
| 2026-11-22 | 0023 I2 job control, dev-02 | Claude Opus high | accepted after review fix; +577 src (budget 500, accepted) | 1 (review: critical) |
| 2026-11-22 | PR 7 review | Codex sol medium | 1 critical (wait returned on stop without job control), confirmed with dash and yash | - |
| 2026-11-22 | 0024 I3 history and startup, dev-02 | Claude Sonnet medium | accepted after review fix; +467 src (budget 600) | 1 (review: critical) |
| 2026-11-22 | PR 8 review | Codex sol medium | 1 critical (fc ran the command after a failed editor), confirmed in code | - |
| 2026-11-22 | 0025 I4a editor, dev-02 | Claude Sonnet medium | accepted after review fix; +447 src (budget 600) | 1 (review: critical) |
| 2026-11-22 | PR 9 review | Codex sol medium | 1 critical (Backspace at column 0 deleted the first char), confirmed in code | - |
| 2026-11-22 | 0026 I4b vi and kitty, dev-02 | Claude Sonnet medium | accepted after review fix; +450 src (budget 500) | 1 (review: critical) |
| 2026-11-22 | PR 10 review | Codex sol medium | 1 critical (vi count overflow on user input), confirmed in code | - |
| 2026-11-23 | 0027 I5 highlight and suggest, dev-02 | Claude Sonnet medium | accepted after review fix; +415 src (budget 550) | 1 (review: critical) |
| 2026-11-23 | PR 11 review | Codex sol medium | 1 critical (unquoted completion runs commands from file names), confirmed | - |
| 2026-11-23 | 0028 I6 terminal, dev-02 | Claude Sonnet medium | accepted after review fix; +236 src (budget 450) | 1 (review: critical) |
| 2026-11-23 | PR 12 review | Codex sol medium | 1 critical (operand dispatch broke sh operands), fixed as a builtin | - |
| 2026-11-23 | 0029 M2 signals, dev-02 | Claude Sonnet medium | accepted after review fix; +72 src (budget 80); 2 yash cases and 1 smoosh case left | 1 (review: critical) |
| 2026-11-23 | PR 13 review | Codex sol medium | 1 critical (interactive exec of a script without shebang resumed the shell), confirmed | - |
| 2026-11-23 | 0030 M2 last cases, dev-02 | Claude Opus high | accepted after 2 rounds (mutants row, wait cache) and a review fix; +66 src (budget 50) | 2 (orchestrator: 1, review: 1) |
| 2026-11-23 | PR 14 review | Codex sol medium | 1 finding marked critical (operandless wait kept reported pids), medium in fact, fixed | - |
| 2026-11-23 | 0032 eval syntax, dev-02 | Claude Sonnet medium | accepted; 1 src line, 4 own cases from yash | 0 |
| 2026-11-23 | PR 15 review | Codex sol medium | 0 findings | - |
| 2026-11-23 | 0031 harness leak, dev-02 | Claude Sonnet medium | accepted after 1 review fix; ~15 shell lines | 1 (orchestrator) |
| 2026-11-23 | 0033 vi rest, dev-02 | Claude Opus high | accepted after review fixes; +154 src (budget 150) | 1 (review: 2 medium) |
| 2026-11-23 | PR 17 review | Codex sol medium | 2 findings marked high and critical (v quoting, . after u), medium in fact, fixed | - |
| 2026-11-24 | 0034 C1 Lua core, dev-02 | Claude Opus high | accepted after review fixes; +404 src (budget 450); 2 bench limits changed by the user | 1 (review: 3 medium) |
| 2026-11-24 | PR 20 review | Codex sol medium | 3 passes (stop at first critical): 1 withdrawn (--pure lua), 3 medium, fixed | - |
| 2026-11-24 | 0035 bench shells, dev-02 | Claude Sonnet medium | accepted; no Rust | 0 |
| 2026-11-24 | 0038 C4 commands, dev-02 | Claude Sonnet medium | accepted after review fixes; +170 src (budget 250); no red run for abbr | 1 (review: 1 high, 5 medium) |
| 2026-11-24 | PR 22 review | Codex sol medium | 6 findings in one pass (4 marked high; 1 high, 5 medium in fact), fixed | - |
| 2026-11-24 | 0036 C2 prompt, dev-02 | Claude Opus high | accepted after review fixes; +603 src (budget 350) | 1 (review: 1 high, 7 medium, 1 low) |
| 2026-11-24 | PR 23 review | Codex sol medium | 10 findings in one pass (5 marked high; 1 high in fact), 1 withdrawn (budget), fixed | - |
| 2026-11-24 | 0039 C5 completion, dev-02 | Claude Opus high | accepted after review fixes; +632 src (budget 600) | 1 (review: 1 critical, 1 high) |
| 2026-11-24 | PR 25 review | Codex sol medium | 11 findings in one pass: 1 critical, 1 high, 6 medium, 3 low; 1 deferred | - |
| 2026-11-24 | 0037 C3 binds and hooks, dev-02 | Claude Sonnet medium | accepted after review fixes; +409 src (budget 350); no red run in the first pass | 1 (review: 4 high, 6 medium) |
| 2026-11-24 | PR 24 review | Codex sol medium | 12 findings in one pass: 3 marked critical (medium/high in fact), 4 high, 6 medium, 2 low | - |
| 2026-11-24 | 0040 menu fish, dev-02 | Claude Sonnet medium | accepted; +47 src (budget 80); new rows not red alone | 0 |
| 2026-11-24 | 0042 C6b spawn, dev-02 | Claude Sonnet medium | accepted after review fixes; +379 src (budget 200, user accepted); no red run in the first pass | 1 (review: 1 high, 9 medium) |
| 2026-11-24 | PR 28 review | Codex sol medium | 16 findings in one pass (2 marked critical: 1 high, 1 low in fact), 1 deferred | - |
| 2026-11-24 | 0041 C6a plugins, dev-02 | Claude Opus high | accepted after review fixes; +562 src (budget 450, +490 approved) | 1 (review: 2 high, 6 medium) |
| 2026-11-24 | PR 29 review | Codex sol medium | 12 findings in one pass (6 marked critical: 1 high, 2 medium, 1 low, 2 withdrawn) | - |
| 2026-11-24 | 0043 C7a integrations, dev-02 | Claude Sonnet medium | accepted; +41 Rust, 134 Lua (budgets 250, 300); commit and push denied in auto mode, done by the orchestrator | 0 |
| 2026-11-24 | 0044 C7c compat, dev-02 | Claude Sonnet medium | accepted; +71 Rust, 74 Lua (budgets 120, 150); red commit first | 0 |
| 2026-11-24 | 0045 C7b port, dev-02 | Claude Opus high | accepted; no repository change; 5 bugs found | 0 |
| 2026-11-24 | 0046 port fixes, dev-02 | Claude Sonnet medium | accepted; +29 Rust (budget 60) | 0 |
| 2026-11-24 | 0047 M4 suites, dev-02 | Claude Sonnet medium | accepted; +7 Rust, 135 awk/sh (budgets 30, 150); suite rows not red first | 0 |
| 2026-11-24 | 0048 M4 arrays, dev-02 | Claude Opus high | accepted after review: 13 findings (3 high); +927 Rust (budget 450, raised to 930); red commits first; 60.5% of B1 (target 80%) | 1 |
| 2026-11-24 | 0052 M4 options, dev-02 | Claude Sonnet medium | accepted after review: 30 findings (12 high groups); +519 Rust (budget 440, raised to 640); red commit first; one blocked rm on a variable path | 1 |
| 2026-11-24 | 0051 M4 globs, dev-02 | Claude Sonnet medium | accepted after review: 12 findings (4 high); +341 Rust (budget 280, raised to 375), over it once without asking; red commit first; make check never green in the worker run (load) | 1 |
| 2026-11-24 | 0049 M4 tests and arithmetic, dev-02 | Claude Opus high | accepted after review: 13 findings fixed; +739 Rust (budget 620, raised to 740); merged with 3 missed mutants hidden by a flaky test | 1 |
| 2026-11-24 | 0050 M4 expansions, dev-02 | Claude Opus high | accepted after review: 17 findings (1 critical, 7 high), 11 fixed; +639 Rust (budget 560, raised to 645); gate failed twice (own slow case, one mutant) | 1 |
| 2026-11-24 | 0054 posix parentheses, dev-02 | Claude Sonnet medium | accepted after review: 4 findings, 2 fixed; -1 Rust (budget 20); red run skipped (the orchestrator ran it), one regression found by a dash probe | 1 |
| 2026-11-24 | 0053 M4 dirstack, dev-02 | Claude Sonnet medium | accepted after review: 12 findings, 10 fixed; +386 Rust (budget 240, raised to 390); line count reported 80 too low; one regression in its fixes | 1 |
| 2026-11-24 | 0055 M4 completion, dev-02 | Claude Opus high | accepted after review: 7 findings (3 high), 5 fixed; +749 Rust (budget 450, raised to 730 and 760); asked before it went on; red commits first; mutants all unviable | 1 |
| 2026-11-24 | 0056 M4 compat, dev-02 | Claude Sonnet medium | accepted after review: 11 findings, 10 fixed; +202 Rust (budget 130); asked before it went over; its report said the recording showed steps that it did not show | 1 |
| 2026-11-24 | 0057 M4 extglob, dev-02 | Claude Opus high | accepted after review: 6 findings (1 high), 4 fixed; +247 Rust (budget 230); 18 minutes to the first complete commit; a `pkill -f` ended its own shell | 1 |
| 2026-11-24 | PR 50 review | Codex sol medium | 6 findings in one pass (1 high); read-only: could not run psh, so the orchestrator reproduced each one | - |
| 2026-11-25 | 0058 fix-daily, dev-02 | Claude Sonnet medium | accepted after review: 10 findings (2 high), 10 fixed; +126 Rust (budget 120); the first fix of the full row missed the escape that the user's prompt has | 1 |
| 2026-11-25 | PR 51 review | Codex sol medium | 9 findings in one pass (2 high), with a pty script that reproduced four; read-only | - |
| 2026-11-26 | 0059 M4 bashvars, dev-02 | Claude Sonnet medium | accepted after review: 10 findings (3 high), 9 fixed, 1 deferred; +215 Rust (budget 230); under budget; the recording used a fixed /tmp folder and `rm -rf` | 1 |
| 2026-11-26 | PR 52 review | Codex sol medium | 9 findings in one pass (3 high), 8 reproduced, 1 not (a slice that was right); read-only | - |
| 2026-11-26 | 0060 M4 bashcomp, dev-02 | Claude Sonnet medium | accepted after review: 7 findings (2 high), 7 fixed; +193 Rust (budget 230); asked before two parts the brief did not name; found its own getopts bug | 1 |
| 2026-11-26 | PR 53 review | Codex sol medium | 7 findings in one pass (2 high), 3 runtime ones reproduced; read-only | - |
| 2026-11-26 | 0061 M4 perf, dev-02 | Claude Sonnet medium | accepted: goal met with +8 lines; found that the cost was in the parser, not in the places the brief named; careful timing (interleaved runs) | 1 |
| 2026-11-26 | 0062 lastpipe, dev-02 | Claude Sonnet medium | accepted after review: 3 findings (2 high), 3 fixed; +98 Rust (budget 120); three permission prompts for `rm -rf $d` in its scratch scripts | 1 |
| 2026-11-26 | PR 57 review | Codex sol medium | 3 findings in one pass (2 high), all reproduced; read-only | - |
| 2026-11-26 | 0063 floats, dev-02 | Claude Sonnet medium | accepted after review: +223 Rust (budget 230); clear report with every zsh and bash difference; fix of 1 finding +8 lines | 1 |
| 2026-11-26 | PR 58 review | Codex sol medium | 3 findings, all inferred; 1 reproduced, 2 already listed as deliberate differences | - |
| 2026-11-26 | 0064 bash gaps, dev-02 | Claude Sonnet medium | accepted after review: 7 items, +131 Rust (budget 150), one commit per item; asked one good question (read-only UID); fix of 3 findings +1 line | 1 |
| 2026-11-26 | PR 59 review | Codex sol medium | 5 findings, all inferred; 3 reproduced, 2 were decisions | - |
| 2026-11-26 | 0065 zsh follow-ups, dev-02 | Claude Sonnet medium | accepted: 6 items reproduced first, +132 Rust (budget 150); asked one good question (%d and PWD); a comment word failed CI on an intermediate push | 1 |
| 2026-11-26 | 0066 agent core, dev-02 | Claude Sonnet medium | accepted after review: +99 Rust (budget 200); listed 10 open points of the contract; the fix went 20 test lines over and did not stop to ask; put an unsafe block outside sys.rs | 1 |
| 2026-11-26 | PR 63 review | Codex sol medium | 4 findings, all inferred; 3 reproduced | - |
| 2026-11-26 | 0067 agent trace, dev-02 | Claude Sonnet medium | accepted after review: +119 Rust (budget 120); clear report of the process change under a trace; the fix asked before it went past the budget | 1 |
| 2026-11-26 | PR 64 review | Codex sol medium | 9 findings, all inferred; 6 reproduced, 3 real by reading (pty, exec forms) | - |
| 2026-11-26 | 0068 agent timeouts, dev-02 | Claude Sonnet medium | accepted after review: +200 Rust (budget 150, asked first); no report after the review fix, a second worker finished it | 1 |
| 2026-11-26 | PR 65 subreaper fix, dev-02 | Claude Sonnet medium | accepted: proof with and without the call; found the zombie side effect and fixed it; clear open items | 1 |
| 2026-11-26 | 0069 agent output cap, dev-02 | Claude Sonnet medium | accepted after review: +188 Rust (budget 120, asked first); the review fix in one round with red rows | 1 |
| 2026-11-26 | PR 66 review | Codex sol medium | 3 findings, all inferred; 3 reproduced | - |
| 2026-11-27 | 0070 footgun guard, dev-02 | Claude Sonnet medium | accepted after review: +225 Rust (budget 200, asked first); review fix in one round reusing `split_options` and `cd::logical`; stopped correctly on a CI push it could not make | 1 |
| 2026-11-27 | PR 67 review | Codex sol medium | 6 findings, all inferred; 5 reproduced, 1 the accepted budget | - |
| 2026-11-27 | 0071 restricted policy, dev-02 | Claude Sonnet medium | accepted after review: +418 Rust (budget 260, asked twice, the user accepted); a careful crate comparison in 0041; found a contract bug on main | 1 |
| 2026-11-27 | PR 68 review | Codex sol medium | 3 findings, all inferred; 2 real (1 reproduced), 1 the accepted budget | - |
| 2026-11-27 | 0072 pure script, dev-02 | Claude Sonnet medium | accepted: +3 Rust in budget, clear red and green | 1 |
| 2026-11-28 | 0073 mutants timeout and jail, dev-02 | Claude Sonnet medium | accepted: found the PID collision in the jail, full audit, honest corrections; gate failed twice on its own lint and comment words | 2 |
| 2026-11-28 | 0074 restricted forbidden, dev-02 | Claude Sonnet medium | accepted: thorough red table, stopped on the release test error as told; one medium review fix | 2 |
| 2026-11-29 | 0075 restricted allowlist, dev-02 | Claude Sonnet medium | accepted: found the multi-call bypass and the environment hole and asked; three review fixes | 2 |
| 2026-11-30 | 0076 restricted landlock, dev-02 | Claude Sonnet medium | accepted: small, found the ABI rule and the syslog socket right; fixed the CI fixture and the review high | 1 |
| 2026-11-30 | 0077 restricted seccomp and namespaces, dev-02 | Claude Sonnet medium | accepted: stopped on the CI namespace limit as told, fixed the aarch64 number and the x32 mutant; one review fix | 2 |
| 2026-11-30 | 0078 m5 demo, dev-02 | Claude Sonnet medium | accepted: clean recording, honest notes on the test root and stale README text | 1 |
| 2026-11-30 | 0079 ipc socket, dev-02 | Claude Sonnet medium | accepted: careful, found its own false caught mutants and checked them by hand; over the test aim; three review fixes | 3 |
| 2026-11-30 | 0080 psh --ctl, dev-02 | Claude Sonnet medium | accepted: asked at each budget step, found false caught mutants and reran them alone; four review fixes | 3 |
| 2026-11-30 | 0081 bench baseline, dev-02 | Claude Sonnet medium | accepted: careful drift table with interleaved runs, found the one real cause and the test-harness artifact | 1 |
| 2026-11-30 | 0082 timings, dev-02 | Claude Sonnet medium | accepted: stopped at the budget with three costed options, timed the fix from Rust when the suggested pcall broke Ctrl-C; two review fixes | 3 |
| 2026-11-30 | 0083 async hooks, dev-01 (dev-02 down) | Claude Sonnet medium | accepted: asked at each budget step; found and fixed a fork race; extended the limit to read, wait and psh.spawn beyond the brief; the gate failed twice on mutants hidden by psh-5zi | 4 |
| 2026-11-30 | 0084 snappy close, dev-02 | Claude Sonnet medium | accepted: measured with instruction counts and proved the cause by swapping the prelude; no code where none was needed | 1 |
| 2026-12-01 | 0085 data core, dev-02 | Claude Sonnet medium | accepted: asked at each budget step and at each CI timeout, fixed the parser stack growth without touching the depth tests; recorded once with the real HOME of dev-02 | 4 |
| 2026-12-01 | 0086 data csv, dev-02 | Claude Sonnet medium | accepted: found four data-loss gaps of the brief itself and fixed them exactly at the budget | 2 |
| 2026-12-01 | 0087 data commands, dev-02 | Claude Sonnet medium | accepted: asked at each budget step, added the restricted read check that the brief missed; one review fix | 2 |
| 2026-12-01 | 0088 data table, dev-02 | Claude Sonnet medium | accepted: found that my -a rule failed on real df -h and proposed the working rule; four review fixes; far over the line budget | 3 |
| 2026-12-01 | 0089 lean prelude, dev-02 | Claude Sonnet medium | accepted: measured both options before it chose, said plainly which targets it missed and why | 1 |
| 2026-12-01 | 0090 test reliability, dev-02 | Claude Sonnet medium | accepted: measured the failure rate before and after for each bead and found the causes; asked before each test that it made less strict; my double-run check could not pass in one worktree | 1 |
| 2026-12-01 | 0091 lean pass, dev-02 | Claude Sonnet medium | accepted: asked at the floor and said plainly there was nothing safe to cut; shallow read (3 min), no duplicate tool | 1 |
| 2026-12-01 | 0092 data sql, dev-02 | Claude Sonnet medium | accepted: well under budget, found that the attach limit needs the limits feature and wrote it in 0050; four review fixes, each with a row or an strace proof | 1 |
| 2026-12-01 | 0093 data lua, dev-02 | Claude Sonnet medium | accepted: on budget, wrote the extra list rule into 0051; four review fixes fast, each with a row | 1 |
| 2026-12-01 | 0099 last beads, dev-01 | Claude Sonnet medium | accepted: small diff, proved the load fix with 24 of 24 double runs; raised tries to 100 without asking (same kind of change the user approved for 25) | 1 |
| 2026-12-01 | 0094 editor bugs, dev-01 | Claude Sonnet medium | accepted: two fixes with rows; tried pty, tmux and vhs for the third and said plainly it did not reproduce | 1 |
| 2026-12-02 | 0097 table themes, dev-02 | Claude Sonnet medium | accepted: under budget, wrote the markdown and none rules into 0052; three review fixes, one row red first | 1 |
| 2026-12-01 | 0095 text bugs, dev-02 | Claude Sonnet medium | accepted: seven beads in one slice under budget, one shared decoder, measured the speed; asked about the locale; seven review fixes in one round | 1 |
| 2026-12-02 | 0096 process bugs, dev-02 | Claude Sonnet medium | accepted: six beads; asked before the larger after-fork change; found the real cause of the CI timeout line in exec.rs, not where I pointed | 1 |
| 2026-12-02 | 0098 restricted bugs, dev-02 | Claude Sonnet medium | accepted: four beads on the security boundary; the critical fix walks with descriptors; its local mutants run missed what CI found after the merge | 2 |
| 2026-12-02 | 0100 table tools, dev-01 | Claude Sonnet medium | accepted: on budget, one markdown writer for both uses; review fixes folded as fixups under the new git rules | 1 |
| 2026-12-02 | 0101 table named, dev-01 | Claude Sonnet medium | accepted: inside the budget; the gate failed three times (fmt, then too_many_lines twice) before it passed, against the two-failures rule | 1 |
| 2026-12-02 | 0102 M6 close, dev-02 | Claude Sonnet medium | accepted: a real recording; supplied the missing font with a local fontconfig; asked twice for an unquoted rm in its own temp folder | 1 |
| 2026-12-02 | 0103 full builds and man page, dev-02 | Claude Sonnet medium | accepted: the man page facts match the code; Nix 62 changed lines against a budget of 40, for one shared mkPsh | 1 |
| 2026-12-02 | 0104 hygiene audit, laptop | Codex gpt-6.2-sol low | accepted: thorough evidence, read-only kept; misread the end-of-line note rule for Options | 1 |
| 2026-12-02 | 0105 comment cleanup, dev-02 | Claude Sonnet medium | accepted after one fix: removed the Options field notes on the audit's wrong advice; the orchestrator restored them | 1 |
| 2026-12-02 | 0106 release packages, dev-02 | Claude Sonnet medium | accepted after one fix: tarballs were not reproducible (the orchestrator added a fixed mtime and gzip -n); one permission prompt from a python heredoc | 1 |
| 2026-12-02 | 0107 nix modules, dev-02 | Claude Sonnet medium | accepted after two fixes: configLua was not tested (and used a wrong API), the release warning; a wrong claim about cat in profiles, corrected by its own test | 2 |
| 2026-12-02 | 0108 readme rewrite, dev-01 | Claude Sonnet medium | accepted after orchestrator fixes: a stale count and a NixOS example that would not work, copied from old text | 1 |
| 2026-12-02 | 0109 example configs, dev-02 | Claude Sonnet medium | accepted after review fixes: a copied test helper, the README sample check; found the wrong psh.editor call in the README; a monitor on an output pattern kept it "working" 20 min after it was done | 1 |
