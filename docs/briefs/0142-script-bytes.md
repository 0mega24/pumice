# 0142: run scripts that are not valid UTF-8 (script-bytes, psh-uyl.4, slice 1)

## Goal

psh refuses a script file that is not valid UTF-8 (`crates/psh/src/script.rs` about line 96, `.` in
`crates/psh/src/builtin.rs` about 457). dash runs it. Two real cases: Latin-1 bytes in a script must come back out
as the same bytes, and a makeself-style installer (`exit`, then a binary payload) must run. POSIX asks only that the
part that is parsed is text. Design: Opus, 2026-12-08.

Done when: `printf "echo 'abc\351'\n" > f; psh f | od -c` shows byte 351, and
`printf 'echo ok; exit\n\377\376payload' > g; psh g` prints `ok`, status 0.

## Design (chosen; do not redesign)

Lossless mapping. psh-syntax does not change (0009 holds).

- New topic module `crates/psh/src/bytes.rs`: byte `b` in 0x80..=0xFF that is not part of valid UTF-8 becomes the
  ONE char `U+10FF00 + b` (range `U+10FF80..=U+10FFFF`). A valid char that is already in that range is treated as
  invalid and each of its 4 bytes is mapped, so `decode(encode(x)) == x` for every input.
  - `encode(&[u8]) -> Cow<str>`: borrows when `from_utf8` succeeds and there is no `0xF4` byte.
  - `decode(&str) -> Cow<[u8]>`: borrows when there is no `0xF4`.
  - `byte(char) -> Option<u8>`.
- Move `shield`/`unshield` of `crates/psh/src/builtin/compgen.rs` (about 474-520) onto `bytes.rs` in its own commit
  (one rule; compgen's two-char form splits on `\<byte>`). compgen.sh suite line 55 must still pass.
- Encode where bytes become parser text, replacing `String::from_utf8` + its error branch: `script.rs` `run_file`,
  `sourced`, `read_line`; `builtin.rs` `dot`, `eval`; `main.rs` `-c`; `trap.rs` (now lossy, about 137/197); the
  alias value in `script.rs` (about 289, now lossy).
- Decode where source text becomes bytes: `expand.rs` `Literal`/`SingleQuoted`/`Escaped` (about 211-217), the
  `expand_tilde` run (185), `dollar::decode` (229: make it take `&[u8]`), `show_lines` for `set -v` (script.rs 538).
  Values (variables, command output) are never decoded.
- `run_as_script` (ENOEXEC, `exec.rs` about 1505) keeps "not text gives 126" in this slice.
- Out of scope: the editor, history, Lua (text comes in as `String`). Reading in blocks (huge payloads) is slice 2
  (a separate bead); here `fs::read` stays.
- Decision record `spec/decisions/0057-source-bytes.md` (0056 is taken by restricted-unix): the mapping, where it is
  applied and undone, psh-syntax unchanged, the limits (text that reaches the parser as a `String` without encode
  turns a real U+10FF80..FFFF into one byte; editor out of scope), slice 2. The same record adds `bytes.rs` to the
  critical list in `.cargo/mutants.toml`.
- `docs/known-issues.md`: delete the "not valid UTF-8 is rejected" entry. README: no change needed.

## Tests

- Red first: suite case `tests/posix/2.10/script-bytes.sh` (or `ext/` if dash differs) with raw Latin-1 bytes in a
  comment, in `echo 'abc<E9>' | od -An -tx1`, `"<E9>"`, `\<E9>`, `$'<E9>'`, a here-doc, `case <E9> in <E9>) echo
  m;; esac`, `${#v}` in the C locale; then `exit`, then about 200 bytes of `\377\376\0...` payload. Record the
  expected output from dash with `make posix-record`. Today it fails with status 2.
- Unit table in `bytes.rs` tests: ASCII, Latin-1, a real U+10FF80, a mix: round trip and the borrowed fast path.
- `crates/psh/tests/cli.rs` rows about 40-41 (stdin `echo \xff` gives status 2) test the old rejection. Change them
  to the new output, plus one `-c` row, ONLY when the brief says the user approved it (see the line below). If it
  does not, stop at that point and ask in this terminal.
- User approval for the cli.rs rows: PENDING.
- `make mutants` zero missed (bytes.rs is critical now).

Budget: about 200 lines in the diff, net source about 0.

## Your role: one worker on dev-02

One worker, in the `tdm` space `script-bytes` on dev-02, branch `script-bytes`. Start no other agents. Commit and
push the branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your
report to `~/reports/build-script-bytes.md`, then stop. Ask questions for the user in this terminal, one at a time.
Git: a fix to an earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main
into the branch. Make file edits with the Edit or Write tool, not shell heredocs. Run long checks as
`cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line. Run tests that start psh in a pty through
`~/.config/herdr-core/sigclear setsid -w`.


## Constraints

- No new crate, no flake input, no `.github/` change. Do not edit AGENTS.md, docs/progress.md or docs/roadmap.md.
- Lean rules of AGENTS.md: search before you write, table tests through the existing helpers, delete what your
  change makes dead, stay in the budget (over it: stop and say why).
- Comments say why, never history (0007; `make comments`).
- Before you report, on dev-02: `make check MUTANTS_JOBS=8 && nix build .#psh` (take turns: `flock -o
  /tmp/pumice-check.lock make check ...`). On dev-01: affected tests, clippy and `make mutants`; the orchestrator runs
  the full gate.

## Done when

- The red test failed for the expected reason and is green now; the branch is pushed; the report gives the red and
  green output, the gate result and net source and test lines.
