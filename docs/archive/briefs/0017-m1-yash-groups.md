# 0017: The last M1 yash groups (three parallel jobs)

## Goal

psh passes the M1 part of the yash suite (`yash-m1` in `make posix`; now 3881/4044, dash 3900/4044).
The 163 failing cases are in bd groups under psh-2h0. This brief splits them into three jobs that run
at the same time on dev-02, one worker each. Each worker does only its own job section below.

## Rules for all three jobs

- Your space and branch: `tdm new <job> pumice` on dev-02, branch `<job>` (`m1-stdin`, `m1-builtins`,
  `m1-words`). Commit and push the branch at each green step. Never push `main`. Start no other agents.
  `bd sync` (under zsh) at start and end; `bd update <id> --status in_progress` and `--append-notes` for
  each task you take; never close a task. Write your report to `~/reports/build-<job>.md`, then stop.
- Read AGENTS.md ("Lean rules"), docs/known-issues.md, spec/decisions/0006, 0008, 0020, 0024, and the bd
  task of each group (`bd show <id>`: cause, reproduction, test names).
- Red-green: reproduce each group by hand with psh, dash and yash first. Then a suite case in
  `tests/posix/<section>/` that fails, then the fix. One suite case file per topic, many lines in it.
  Record with `make posix-record`; a case that dash fails is recorded from yash and listed in
  `record-with-yash.txt`.
- dash and yash differ in some groups (the bd task says "dash: same"). Read the POSIX text:
  - POSIX requires yash's result: fix psh.
  - POSIX leaves the result unspecified, or yash's choice is outside POSIX: do not change psh. Ask the
    user in this terminal before you add a `skip.txt` entry; give the case, the section, and the text
    that leaves it open.
- Lean: search before you write (`rg`), extend existing functions, no helper for one caller, delete
  what becomes dead. Budget per job below; over it, stop and say why.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `flake.nix`, `.config/`
  or `.github/`. Edit `tests/posix/must-pass.txt` only by appending your new cases at the end (the
  three jobs merge together).
- A check that fails twice: stop and ask the user in this terminal.
- Done when, per job: on your branch, once, `make check MUTANTS_JOBS=8` and `nix build .#psh` pass; the
  branch is pushed; `make posix` gives `yash-m1` before and after. The report gives the cases fixed per
  group, the skip requests, the net source and test lines, and the groups left.

## Job m1-stdin: scripts read from standard input (budget 120 source lines)

- psh-2h0.23: backslash-newline in a script read from stdin is not a line continuation (20+ cases).
  The run loop in `script.rs` gives the parser one line at a time; a line that ends in a continuation
  must make the loop read the next line, as an incomplete command does.
- psh-2h0.26: `LINENO` (3 cases): the line of the current command, in scripts, stdin and `-c`.
- psh-2h0.24: `command exec` keeps its redirections; redirections before assignments (12 cases).
- psh-2h0.38: after the two fixes above, run the single-case failures again; fix those that are
  stdin problems, and update the task with the rest.
- psh-2h0.47: find why 14 cases (exit-p, testtty-p) are SKIPPED for psh; fix it if it is psh.

## Job m1-builtins: builtins (budget 200 source lines)

- psh-2h0.40 `read` with `IFS` and delimiters (10); psh-2h0.41 `command -v`/`-V`, search with `PATH`
  unset (9); psh-2h0.42 `cd` empty operand, read-only `PWD`/`OLDPWD`, `-e` (7); psh-2h0.25 `--` after
  `.`, `eval`, `exec`, `shift`, `return`, `exit` (7); psh-2h0.30 `export A=$a` as a declaration utility
  (6); psh-2h0.35 `alias name` output (5); psh-2h0.36 `kill -s BUS` and other fault signals (4);
  psh-2h0.28 `$(trap)` lists the traps (3); psh-2h0.29 default status of `return`/`exit` in a trap (3);
  psh-2h0.37 `wait` for an unknown pid, `cd -L` through a non-directory (3); psh-2h0.33 `getopts` and
  `OPTARG` (2); psh-2h0.31 a function named like a special builtin (13).
- For .25, .29, .31, .33, .37: dash gives psh's result. Apply the POSIX rule above before you change
  anything.

## Job m1-words: words, patterns, aliases and signals (budget 150 source lines)

- psh-2h0.39 alias substitution before `for`/`case`/`in`/`do`/`esac` words and in a command
  substitution (14); decision 0026 is the design.
- psh-2h0.43 quotes and tilde in the word of `${a-b}`, `${a+b}`, `${a=b}` and in patterns (6);
  psh-2h0.44 `"$@"` in the word of `${1+...}` and `${foo:-...}`, empty field removal (4); psh-2h0.32 a
  backslash from an expansion is special in a case pattern (3); psh-2h0.34 `~` with an empty `HOME` and
  a `HOME` with a trailing slash (4); psh-2h0.45 arithmetic relational, assignment and conditional
  operators (4).
- psh-2h0.46 SIGINT and SIGQUIT to an async child with `+i +m` (8).
