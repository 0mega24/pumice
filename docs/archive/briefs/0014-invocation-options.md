# 0014: Invocation options and the M1 yash rate

bd: psh-2h0.20, psh-2h0.27

## Goal

psh accepts every option letter and `-o` name that POSIX.1-2024 lists for `sh` and `set`, at
invocation and in `set`, and `make posix` prints the yash pass rate of the M1 part and of the M2 part
(decision 0020, "yash scope"). Now about 4,500 yash cases fail only because psh rejects `+i` and `+m`,
so the M1 rate is not known. After this brief it is, and the bd failure groups are updated from it.

```sh
psh +i +m -c 'echo $-'; psh -o errexit -o pipefail script.sh; psh +o monitor -s </dev/null
set -o ignoreeof; set -o | grep ignoreeof
```

## Your role: one worker on dev-02

You are one worker, in the `tdm` space `2h0.20` on dev-02. You start no other agents. Commit on branch
`2h0.20` and push it (`git push -u origin 2h0.20`) at each green step. Never push `main`. bd: `bd sync`
at start and end (run it under zsh, which loads the credentials). Write your report to
`~/reports/build-2h0.20.md`, then stop. A question for the user goes in this terminal.

## Files to read

- AGENTS.md (in particular "Lean rules"), docs/known-issues.md, spec/decisions/0006, 0020, 0024
- POSIX.1-2024 XCU `sh` (OPTIONS) and `set` (the `-o` names)
- `crates/psh/src/main.rs` (`parse_options`), `crates/psh/src/shell.rs` (`Options`, `NAMES`, `TABLE`,
  `LETTER_ORDER`), `crates/psh/src/builtin/vars.rs` (`set`), `tests/posix/run.sh`,
  `tests/posix/yash-one.sh`

## Plan (implement this; do not redesign it)

1. One option table (refactor first, no behavior change, existing tests green). Now an option is
   described in four places: `NAMES`, `TABLE`, `LETTER_ORDER` and the `flag` match, and `pipefail` is a
   special case twice. Make one `const` table with one row per option: name, letter (or none), and the
   order of `$-` and of the `set -o` listing if dash's orders differ. `set`, `set -o`, `set +o`, `$-`,
   `set_named` and invocation all read it. The `Options` fields stay plain `bool`s.
2. Add the rows that are missing from the POSIX list (for example `ignoreeof`, `nolog`, `vi`). An
   option that only acts in an interactive shell is stored and listed now; its effect is M2 work. Do not
   add options that POSIX does not list.
3. Invocation: `+i` and `+m` (and every letter that `set` takes) are accepted with `-` and `+`;
   `-o name` and `+o name` take the next argument, as in `set`. `-i` stays an error until M2.
4. Harness: `run.sh` prints two yash lines, `yash-m1` and `yash-m2`. A case is M2 when it runs the shell
   with `-i` or `-m`. Find the simplest rule that the `.trs` output allows (for example the flags in the
   case title), check it on the dash and yash runs, and give the case counts of both parts. The rule has
   one place in the harness.
5. Measure the full `make posix` with psh, dash and yash. Update the bd failure groups (psh-2h0.21 to
   .38) with the new M1 counts: close a task that now passes, file a task for a new group with 3 or more
   cases, put small groups in psh-2h0.38.

Not in this brief: interactive mode (`-i`) and job control (M2); the effects of interactive-only
options; fixes for the other failure groups.

## Tests (0024 style, Lean rules)

- Suite cases for invocation options and `set -o` names, recorded from dash with `make posix-record`
  (from yash, listed in `record-with-yash.txt`, where dash lacks the option). One case file per topic,
  many lines in it; not one file per option.
- A Rust test only if a suite case can not show it, as a table in `crates/psh/tests/cli.rs`.

## Constraints

- No new crate. Rough budget: 150 net new source lines. The table refactor should save lines; give the
  net count of the refactor and of the rest apart.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, `flake.nix`, `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when:

- On branch `2h0.20`, on dev-02, once: `make check MUTANTS_JOBS=8` and `nix build .#psh` pass. The branch
  is pushed.
- `make posix` prints `yash-m1` and `yash-m2` lines. The report gives both rates for psh, dash and yash,
  the net source and test lines (refactor and rest apart), and the updated bd groups sorted by case count.
