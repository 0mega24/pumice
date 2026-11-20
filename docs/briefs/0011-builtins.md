# 0011: Builtins (slice S5a)

bd: psh-2h0.5

S5 is in two briefs, so that each branch stays reviewable and one revert removes it. This brief (S5a)
adds the builtins that scripts use. Brief 0012 (S5b) adds `trap`, signals, `wait`, `kill`, the `set`
option effects, aliases and the exit status rules.

## Goal

`psh` has the XCU chapter 3 builtins that a non-interactive script needs, and the common regular
builtins that dash has, with the output and exit status of dash. Scripts like this work:

```sh
. ./lib.sh; eval "x=\$$#"; command -v git >/dev/null || exit 1; type cd
while IFS=: read -r user _ uid _; do [ "$uid" -ge 1000 ] && printf '%-8s %5d\n' "$user" "$uid"; done <passwd
while getopts ab:c opt; do case $opt in b) echo "b=$OPTARG";; esac; done; shift $((OPTIND - 1))
cd -P "${TMPDIR:-/tmp}" && pwd; cd - >/dev/null; umask 022; ulimit -n; times; true; false || echo no
```

## Your role: lead

You are an Opus lead. You may start up to 3 workers; this brief permits it. Same process as brief 0008
(read its "Your role" section): write the core first and commit it on branch `2h0.5`, split the rest into
jobs with sub-briefs `docs/briefs/0011.N-slug.md`, ask the user in this terminal to pick each worker's
model after `omega-usage --advice`, merge each job into `2h0.5`, and report with
`hc send <orchestrator>`. Use `hc wait --timeout 3600`.

Workers run `make mutants` with `BASE=origin/main`, not `BASE=2h0.5`, so that the core lines are in
their mutant set too.

The core: the special and regular builtin classes, `.`, `eval`, `true`, `false`, the startup
variables, and psh-pqr. A sensible split for the rest: (1) `cd`, `pwd`, `umask`, `ulimit`, `times`,
`hash`, `type`, `command`; (2) `read`, `echo`, `printf`, `getopts`; (3) `test` and `[`.

## Files to read

- AGENTS.md, docs/known-issues.md, spec/decisions/0006, 0007, 0022, 0023, 0024
- POSIX.1-2024 XCU 1.7 (intrinsic utilities), 2.8.1 (errors of special and other builtins), 2.9.1.1
  (command search), 2.15 (special builtins: `.`, `eval`, `times`), and the pages of each builtin above
- `crates/psh/src/` (all; about 3,900 lines), in particular `builtin.rs`, `builtin/vars.rs`, `exec.rs`,
  `script.rs`

## Plan (implement this; do not redesign it)

Patterns to copy: `Builtin` variants with `find` and `run`; one module per group under `builtin/`, as
`builtin/vars.rs`; `shell::report` for errors; system calls only in `sys.rs`; `Field::split` for `IFS`;
the `Rc<str>` source sharing of functions; a later-slice feature stays one `unsupported` arm.

Data structures and rules:

- `Builtin::is_special(self) -> bool`. XCU 2.8.1 errors of a special builtin end a non-interactive
  shell; errors of a regular builtin give status 1 or 2. Assignments before a regular builtin act as
  before an external command. Command search order is the same as S4: special, function, regular,
  `PATH`. A function with the name of a special builtin is a syntax error as in dash (psh-pqr).
- `.` and `eval` read their text into a new source (`Rc<str>`), parse and run it one command at a time
  with the loop in `script.rs` (one loop, not a copy). A syntax error in that text acts as XCU 2.8.1
  says. `return` stops a `.` file. `.` finds a name with no `/` in `PATH` only, as dash does.
- Startup variables: `PPID`, `PWD` (from the environment when it names the current folder, else
  `getcwd`), `OPTIND=1` and `IFS` as dash sets them.
- `cd`: `CDPATH`, `-L` and `-P`, `cd -`, `OLDPWD` and `PWD`, the logical path rules of the `cd` page.
- `read`: `-r`, `IFS` splitting through `Field::split`, backslash line continuation without `-r`. Read
  one byte at a time from descriptor 0, so the bytes after the line stay for the next command.
- `printf`: the formats and escapes that dash supports, with the same reuse of the format for extra
  arguments and the same errors. `echo` acts as dash's `echo` (backslash escapes, `-n`).
- `test` and `[`: the POSIX algorithm by the number of arguments, the file, string and integer
  operators, and `-a`, `-o`, `!`, `(` `)` as dash. File tests use `stat` and `access` through `sys.rs`.
- `getopts`: `OPTIND`, `OPTARG`, a leading `:` in the option string, the error messages of dash.
- `command`: `-p`, `-v`, `-V`; it removes the special properties and skips functions. `type` prints as
  `command -V`.
- `hash`: no cache. `hash name` searches `PATH` and reports a name it does not find. `hash -r` does
  nothing. If dash's output for `hash` with no operand differs, add the case to `skip.txt` with the
  reason.
- `umask` with `-S` and symbolic modes. `ulimit` with `-H`, `-S`, `-a` and the letters of the POSIX page
  that dash supports (the `resource` feature of `nix` is already on). `times` uses `getrusage`.

Not in this slice (keep `unsupported`): `trap`, `wait`, `kill`, `set -e`, `-x`, `-v`, `-n`,
`-o pipefail`, aliases and `unalias` (S5b); `jobs`, `fg`, `bg`, `fc` (M2); `local` (L-series).

## Tests (0024 style)

- Suite cases under `tests/posix/2.14` (special builtins) and a folder per builtin page (for example
  `tests/posix/cd`, `tests/posix/read`), recorded from dash with `make posix-record`, added to
  `tests/posix/must-pass.txt`. Cover each option of each builtin, their errors and statuses, the
  special-builtin error rules with and without `command`, `.` with `return` and a syntax error, nested
  `eval`, `read` with each `IFS` kind and a short last line, `getopts` with a bad option and a missing
  argument, `test` with 0 to 4 arguments and each operator.
- Suite cases must not use `/bin/*` paths, `getent` or the host's users and folders: the nix sandbox
  has none of them. Make files and folders in a scratch folder.
- Table tests in a module's `tests.rs` only for pure logic that a suite case can not show well (for
  example the `printf` format parser or the `cd` path rules).
- Fill the Proof cell in docs/v1-checklist.md for the builtins row (its trap and `set` parts stay for
  S5b).

## Constraints

- No new crate (a `nix` feature is fine). No change in `crates/psh-syntax`.
- Keep it lean: plain functions, no trait for one type, no layer that only forwards. A rough budget is
  1,100 new source lines; say why if you need more.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, the Makefile, `flake.nix`,
  `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal, as in S2.

## Done when:

- On branch `2h0.5`, once: `make check` and `nix build .#psh` pass, with zero missed mutants.
- The full `make posix`: give the own, smoosh and yash pass rates before (own 328/337, smoosh 53.2%,
  yash 9.9%) and after.
- Your report gives the source and test line counts before and after, each check you could not add, and
  any bd task you filed.
