# 0015: Lean audit

Date: 2026-11-20. Tree: `f058fcb` (`docs(brief): lean audit`).

Problem: find code and test scaffolding that can be removed without changing shell behavior or
reducing the checks of that behavior.

Done when: this report has a ranked table, small commit groups, evidence, and separate estimated
source and test savings.

## Scope and method

Read all Rust files under `crates/psh/src`, `crates/psh-syntax/src`, and both crates' test folders,
including each sibling `tests.rs`. Read the four top-level `tests/posix/*.sh` harness files, the
must-pass list, AGENTS.md, and decisions 0006, 0007 and 0024. The Rust inventory is 12,031 physical
lines (`rg --files crates -g '*.rs' | sort | xargs wc -l`). Suite case bodies were not reviewed.

Used file reads, `rg`, `wc`, and git history. No build, test, nix, cargo, commit, or source edit was
done. The initial git status was clean. `bd --readonly --sandbox ready` returned the ready list;
it also reported that its workspace gate was read-only. No issue changes were requested.

The estimates below are net physical lines removed, including blank lines and local scaffolding,
after replacement rows or expressions are added. They are estimates, not measured diffs. Unit test
files count as tests even when they are under `src`. Each saving is counted once. Consolidation
must keep the inputs, expected values, error assertions and isolation of the current tests.

Kinds follow the brief: 1 copied logic; 2 tests; 3 needless helper/type; 4 dead or unreachable;
5 mixed topics in a large file; 6 obvious allocation or loop waste.

## Ranked candidates

Paths are relative to the repository root. Line numbers refer to the audited tree.

| ID | File and line; evidence | Kind | Action | Source saved | Tests saved | Risk |
|---|---|---|---|---:|---:|---|
| T1 | `crates/psh/src/pattern/tests.rs:26,31,36,50,55,68,85,98,103,115`; ten functions only call `check`, whose loop is at line 18 | 2 | Make one matcher table and one test loop. Keep all pattern/text/result rows. Fold the `check` body into that test. | 0 | 32 | low |
| T2 | `crates/psh/src/dollar/tests.rs:4,10,30,43,55,65,71,80`; every assertion calls `decode(text)` and compares bytes; lines 24–26 and 90–92 repeat the same loop | 2 | Make one `(&str, &[u8])` table. Convert the individual assertions to rows and keep the NUL, invalid escape and Unicode cases. | 0 | 30 | low |
| T3 | `crates/psh-syntax/tests/syntax/errors.rs:24,70`; the same input and expected `show` result appear in the topic tables listed below | 2 | Keep one copy of each of the 25 identical rows. Prefer the topic table; remove only the extra row from the general error table or other duplicate location. | 0 | 25 | low |
| T4 | `crates/psh-syntax/tests/syntax/list.rs:186,193,201,207,215`; five bodies call `alias_calls` and assert the returned calls and/or hit span | 2 | Make one alias table through the existing helper at line 172. Use optional expected calls where the current test checks only the span. Keep the no-lookup test at line 222 separate. | 0 | 14 | low |
| T5 | `crates/psh/src/param/tests.rs:22,35,44,53`; four bodies build a default shell and use `run` at line 11 to check a parameter expansion | 2 | Make one table of nounset flag, name, modifier and expected result. Keep a fresh shell per row; keep every plain, length, trim and default-form case. | 0 | 12 | low |
| S1 | `crates/psh-syntax/src/parse/heredoc.rs:238`; one `body_escape()` call at line 222; `crates/psh-syntax/src/parse/word.rs:126` already reads the same two raw characters and builds the escape part | 1, 3 | Use `escape()` from the here-document reader and remove `body_escape`. Widen only its internal visibility as needed. Its caller already proves that a second byte exists and is `$`, backquote or backslash. | 10 | 0 | medium |
| T6 | `crates/psh-syntax/tests/corpus.rs:88,95,102`; three bodies allocate a file list, call `files_in`, then `check_all`; only root, extension filter and stride differ | 2 | Put those three inputs in one table and run the existing helpers for each row. Keep all corpora, strides, the nonempty check, and the `corpus` binary name. | 0 | 5 | low |
| S2 | `crates/psh/src/param.rs:69`; `rg` finds one call, at line 53, and the definition only | 3 | Inline the `sh.param(...).is_none_or(...)` predicate in the Alternative branch and remove the helper and its comment. Keep `push_present`: its three callers also append the value. | 5 | 0 | low |
| T7 | `crates/psh/tests/exec.rs:18`; `rg` finds one call to `path_with`, at line 26 | 3 | Move its three statements into `run_in_path` and remove the function wrapper. Keep the ordered directory list and inherited PATH. | 0 | 4 | low |
| S3 | `crates/psh/src/redir.rs:107`; `raw` only forwards `OwnedFd::as_raw_fd`; uses are at lines 74,75,92,143 | 3 | Use `as_raw_fd()` directly, including `AsRawFd::as_raw_fd` in the iterator, and remove the wrapper. Keep the syscall and ownership wrappers in `sys`. | 3 | 0 | low |
| S4 | `crates/psh/src/exec.rs:44,164,244` and `crates/psh/src/subst.rs:32`; all four `trap::in_child` callers start by clearing `sh.jobs` | 1 | Move the common clear into `crates/psh/src/builtin/trap.rs:85`, before it calls the child body. Remove the four caller copies. | 3 | 0 | medium |
| S6 | `crates/psh-syntax/src/parse/heredoc.rs:272`; `take_bodies` sorts the owned vector, then maps it into a second vector solely to drop the order field; the one `bodies.next()` site is at line 371 | 6 | Let the private `Bodies` iterator retain the sorted triples and discard the order field at consumption. Remove the second collect/allocation; retain the sort. | 1 | 0 | medium |
| S7 | `crates/psh/src/exec.rs:658`; PATH is copied before every uncached command search; the loop reads it and mutates only `sh.hash` on the return path | 6 | Borrow PATH through the search loop and remove `.to_vec()`. Keep the owned candidate copied into the command cache. | 0 | 0 | low |

Estimated saving: **22 source lines + 122 test lines = 144 Rust lines**. S7 has no physical line
saving; it removes one allocation and PATH copy per uncached search. No speedup is claimed without
measurement. There is no estimated saving from deleting suite cases or public API.

### T3: exact duplicate row inventory

Each pair below uses `check(show, ...)`, so it checks the same tree, diagnostics and token
losslessness through `common::show` at `crates/psh-syntax/tests/syntax/common.rs:36`.
This is not a proposal to merge token, tree and span expectations for the same input.

| Other table | Identical inputs also in `syntax/errors.rs` | Rows saved |
|---|---|---:|
| `syntax/simple.rs:55–64` | `}`, `fi`, `done`, `esac`, `a\nfi` | 5 |
| `syntax/list.rs:40–50` | `;`, `a &&`, `a \|\|`, `a \|`, `!` | 5 |
| `syntax/compound.rs:72–129` | `{ a; ) }`, `if a; fi`, `if a`, `while a`, `for x`, `case x` | 6 |
| `syntax/redirect.rs:43–61` | `cat >`, `cat >\n`, `cat > &&`, `cat <<`, `( a ) b` | 5 |
| `syntax/function.rs:44` | `f()` | 1 |
| `syntax/substitution.rs:35–43` | `echo $(a`, `echo ` followed by a backquote and `a` | 2 |
| `syntax/parameter.rs:127` | `echo ${x` | 1 |
| Total | Keep one complete expected row for each input | 25 |

All paths in this inventory are under `crates/psh-syntax/tests/`. Recheck line numbers when preparing
the cleanup, since deleting earlier rows changes them.

## Commit groups, in execution order

These are proposed cleanup commits, not changes made by this audit. Use existing table helpers,
`Vec` rows and concrete tuples. No dependency, trait, generic test framework or new runtime option
is needed. Ask for the required test-removal approval before implementing T3; this audit does not
authorize changing or weakening a failing test.

| Order | Commit scope | Items | Estimated source / test saving | Check to preserve |
|---|---|---|---|---|
| 1 | `test(pattern): fold matcher cases into one table` | T1 | 0 / 32 | All existing matcher rows and failure input labels |
| 2 | `test(dollar): fold decoder cases into one table` | T2 | 0 / 30 | Every input and exact byte output, including NUL |
| 3 | `test(syntax): remove identical error rows` | T3 | 0 / 25 | One full `show` assertion for every listed input |
| 4 | `test(syntax): table alias lookup cases` | T4 | 0 / 14 | Lookup order, command-name flags, raw spans, stop invariant |
| 5 | `test(param): table nounset cases` | T5 | 0 / 12 | Fresh shell and all modifier/name combinations |
| 6 | `test(corpus): table corpus roots and strides` | T6 | 0 / 5 | Three corpora and unchanged prefix sampling |
| 7 | `test(exec): fold path setup into its caller` | T7 | 0 / 4 | PATH order and inherited suffix |
| 8 | `refactor(syntax): reuse raw escape reader` | S1 | 10 / 0 | Here-document escapes, token coverage and spans |
| 9 | `refactor(param): inline one-use missing predicate` | S2 | 5 / 0 | Null versus unset and positional-list handling |
| 10 | `refactor(redir): use descriptor accessor directly` | S3 | 3 / 0 | Saved descriptors and descriptor limits |
| 11 | `refactor(trap): reset jobs at child entry` | S4 | 3 / 0 | Async, pipeline, subshell and substitution job isolation |
| 12 | `refactor(syntax): consume sorted bodies without recollecting` | S6 | 1 / 0 | Nested here-document operator order |
| 13 | `refactor(exec): borrow path during command search` | S7 | 0 / 0 | Cached search, fallback executable and empty PATH entry |

For the implementation briefs, use affected tests and the existing lint/mutant gates on dev-02.
The corpus consolidation must retain its current mutant exclusion by binary name:
`.cargo/mutants.toml` excludes `binary(corpus)` because of its cost; this audit proposes no new
exclusion. Do not infer permission to remove unit tests just because the whole corpus passes.

## Candidates that need more evidence

These are not counted in the total.

- **Possible suite overlap, kind 2, medium risk:** `crates/psh/tests/exec.rs:59` has a
  `parameter_forms` table with ordinary length/default/assignment/alternative/trim script checks.
  `tests/posix/must-pass.txt:144–168` lists cases for those same families. History places the Rust
  table in `168738f` (S2 parameter expansion), after the earlier test diet. Compare exact inputs
  and assertions before deleting rows. Keep the rows that check exact diagnostic text; the suite
  harness checks only whether stderr is nonempty. Saving: unquantified pending that comparison.
- **Possible suite overlap, kind 2, medium risk:** `crates/psh/tests/redirect.rs:17–35` mixes exact
  error messages and descriptor overflow with ordinary heredoc, target expansion and special
  builtin error status checks. The must-pass list contains `2.7/heredoc`, `2.7/quoted-target`,
  `2.7/missing-input` and `2.7/special-error*`. Match cases first. The descriptor-above-9 tests,
  descriptor limits, mode test and large heredoc test have distinct reasons to stay. Saving:
  unquantified.
- **Shared scratch lifecycle, kinds 1 and 2, medium risk:**
  `crates/psh/src/glob/tests.rs:10–36` and `crates/psh/src/sys/tests.rs:18–29` repeat temporary
  directory creation/removal from `crates/psh/tests/common/mod.rs:13–38`. The glob helper also
  restores directory permissions. They are unit tests in a different test crate from the
  integration helpers; importing that whole module also imports `CARGO_BIN_EXE_psh`. Do not copy
  it or add a shared module for this alone. Savings need a concrete arrangement that keeps the
  permission cleanup and does not add more scaffolding than it removes.

## Fences and retained code

No confidently dead function or obsolete unsupported-feature branch was found by static reading.
`unsupported` has one runtime caller, `builtin/jobs.rs:150`, for `%job` operands to `kill`; job
control is still absent. The ready list includes job-control work. That branch must stay.

One unreachable input class remains visible in `redir.rs:267`: `open_target` includes duplication
operators, while its sole caller at line 215 passes only file-open operators. Removing those
variants from the match requires another exhaustive fallback or a narrower type. There is no
clear net deletion, so it is not a ranked cleanup. Do not remove the enum variants or their
user-visible behavior.

The two reserved-word arrays at `psh-syntax/src/parse/lexer.rs:60` and
`psh/src/builtin/search.rs:12` repeat the same 16-word rule. Sharing them requires a syntax-crate
API addition. Likewise, the byte and string `is_name` validators cross that crate boundary.
No API or extra abstraction is proposed just to save these few lines.

`shell.rs:265,290,306` repeats option names and mappings, but the sets differ: `hashall` can be
set by name and is absent from the printed table; several printed names are always off, and
`pipefail` has no letter. A naive merge changes behavior. Keep these mappings until a smaller
replacement can preserve all three sets and both output orders.

`exec.rs:235–270` repeats `redir::with_saved` for six compound-command variants. The subshell
variant applies redirections in its child, while the other variants save and restore in the
parent. A common wrapper must preserve that boundary and loop-depth handling. No simple net
saving is established here; do not wrap every variant in a parent redirection save.

`sys.rs:255,280` has two wait loops for different contracts: external-command waits retry EINTR
and propagate OS errors, while builtin waits expose interruption and map non-child results.
Do not merge them through the narrower `Waited` type and lose error information.

The script and builtin `read_line` functions both read one byte at a time. This keeps unread
standard input available to the next command; the builtin also handles escapes and field origins.
Buffering or merging these readers is not an obvious safe deletion.

`dollar::decode` and `builtin::printf::escape` share simple escape names but differ in control,
Unicode, unknown-escape and octal-prefix behavior. A common decoder needs policy code. Keep them.

`arith.rs:253` checks alphanumeric text before `i64::from_str_radix`. This looks redundant but
rejects a second sign after `variable` has removed the first sign: for example, a variable with
value `++1` must not become a valid constant `+1`. Keep that guard.

Every reviewed Rust test has a result assertion or delegates to a helper with assertions. There
are conditional early returns for an absent `script` utility, root permissions and missing block
devices. These are test-environment limits, not proof that the tests add nothing. The CPU-time
test asserts elapsed CPU use, although its 100 ms busy loop is a separate test-cost concern.

The `.init_array` entry in `sys.rs:69` is not dead despite having no ordinary Rust caller. It reads
SIGPIPE disposition before the runtime changes it. The comment and linker registration explain
the fence. No possibly unused item is being promoted to a dead-code deletion.

### Files near or above 400 lines

| File | Lines | Topics and disposition |
|---|---:|---|
| `crates/psh/src/exec.rs` | 681 | List/pipeline execution; compound flow; simple commands/assignments; external command preparation/search. A future topic split could separate compound flow and external command lookup. It saves no code and adds module declarations/imports, so it is outside this deletion list. |
| `crates/psh/src/sys.rs` | 602 | Signals/wait; descriptors/process execution; file tests; limits/time. The single module enforces the unsafe/syscall boundary. A split would need to preserve that boundary and offers no line saving. |
| `crates/psh-syntax/src/parse/lexer.rs` | 414 | Cursor/token operations; word lookahead/alias lookup; diagnostics/depth. It is close to the threshold and uses one parser state; keep together. |
| `crates/psh/src/shell.rs` | 412 | Shell state/variables; options; flow/diagnostics. Options are the clearest separate topic, but moving them alone adds scaffolding. Keep together for this cleanup. |
| `crates/psh-syntax/src/parse/heredoc.rs` | 407 | Body reading followed by tree attachment from line 310. Both implement one here-document lifecycle; S1 and S6 reduce the file without a split. |

## Completion check

Check: `test -s docs/audits/0015-lean-audit.md && git diff --check && git status --short`.
Expected scope: only `docs/audits/0015-lean-audit.md`. No compile or behavior verification is part
of this read-only audit. Source delta: 0. Test delta: 0.
