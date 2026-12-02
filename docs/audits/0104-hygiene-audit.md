# Audit 0104

- Dead code: 2 possible candidates, 0 proved dead.
- Comments: 120 findings.
- Tests: 4 findings.
- Copies: 1 finding.
- Public readiness: 116 files with matches. README: 4 notes.

Read-only source and history review. Whole-repo searches included tests, Lua, docs and build files. The source pass used visibility, references and local history. Compiler liveness across features and targets, runtime coverage, rendered recordings and past text disclosures were not checked. No build or test ran. The lines column estimates affected or removable lines, except in section 5, where it counts matching physical lines once per file.

## 1. Dead or possibly unused code

The source search found no `dead_code` or `unreachable_code` suppression in `crates/*/src`. The test helper suppressions cover shared helpers compiled separately by each integration test. `parse_word_list` has a production caller in `builtin/compgen.rs:550`.

File:line | Kind | Evidence | Risk | Lines
--- | --- | --- | --- | ---:
crates/psh-syntax/src/tree.rs:359 | possibly unused metadata | Whole-repo `rg -w` for `delimiter_span`, `delimiter`, `quoted`, `strip_tabs` and `body_span` traces the exported fields to construction in parse/heredoc.rs:106 and :390 and reads in tests/syntax/common.rs:245–250 and heredoc.rs:88. The shell uses `doc.body` at crates/psh/src/redir.rs:55. `git log -S 'pub <field>:'` gives 81bc529 for all five. The parser still needs the corresponding pending metadata to parse the body. | medium: Coordinate changes to parser test fixtures and the exported tree. | 11+
crates/psh-syntax/src/tree.rs:296 | possibly unused field | Whole-repo `rg -w name_span` finds the function field written in parse/compound.rs:343 and read in tests/syntax/common.rs:185. The reference at crates/psh/src/exec.rs:651 uses `ForClause.name_span`. The parser also uses the local span to build the function's full span at parse/compound.rs:340. `git log -S name_span` puts 22e1e44, 1079f55 and a695663 first. | medium: The syntax fixture and exported tree depend on the field. | 3

0 additional findings.

## 2. Comments

File:line | Kind | Evidence | Risk | Lines
--- | --- | --- | --- | ---:
crates/psh/src/shell.rs:105 | stale comment | `rg -n last_bg crates/psh/src` finds writes from a process substitution at subst.rs:216 and an asynchronous list at exec.rs:110. Shell.rs:773 reads it for `$!`. The field comment names asynchronous lists alone. | low: Include the other writer in the invariant. | 1
crates/psh/src/shell.rs:792 | definition layout | `rg -n 'pub\(crate\) .*: bool, *//'` finds 36 member comments on consecutive lines. AGENTS.md requires blank lines around them. Several comments also cite decision numbers. | low: Move flag mappings to type documentation or space the comments. | 36 affected
crates/psh/src/shell.rs:280 | mixed definition block | `rg -A9 'struct Var'` shows `integer` and `lua` documented with three undocumented members. | low: The two constraints fit in the type comment. | 5 affected
crates/psh/src/main.rs:74 | repeats declaration | `rg -n 'The operands, after the options\|The limits of' crates/psh/src/main.rs` identifies comments above `operands` and `rlimits`; the adjacent fields repeat both names. | low: Fold any useful constraint into the type comment and keep member coverage uniform. | 2
crates/psh/src/shell.rs:789 | stale process comment | `rg -n 'later slices\|pub\(crate\) struct Options'` finds a promise about future slices on the main option type. The option registry starts at shell.rs:855 and the comment names no inert option. | low: Drop the promise and keep the XCU reference. | 1
crates/psh/src/data.rs:61 | repeats declaration | `rg -A8 'struct Stage'` shows the comment "No command follows" on `last`. The adjacent input and output comments carry wiring details. | low: Move the wiring constraints to the type comment if removing the member comments. | 1
crates/psh/src/exec.rs:1102 | repeats declaration | `rg -A2 'Writes the trace lines to' crates/psh/src/exec.rs` shows the comment immediately above the trace setter. | low: The signature already identifies the file and operation. | 1
.cargo/mutants.toml:4 | project-process reference | `rg -n 'spec/decisions' .cargo/mutants.toml` finds the decision citation on the critical-module allowlist. | low: Keep the reason for the allowlist. | 1
Makefile:118 | host-specific process | `rg -n dev-02 Makefile` finds a machine name in the default mutation-job budget comment. | low: Keep any reason for the default job count. | 1
crates/psh/src/data.rs:906 | decision reference | `rg -n` finds 0047 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 6 affected
crates/psh/src/data.rs:1303 | decision reference | `rg -n` finds 0047, 0052 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 4 affected
crates/psh/src/assist.rs:76 | decision reference | `rg -n` finds 0010 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 3 affected
crates/psh/src/builtin/limits.rs:121 | decision reference | `rg -n` finds 0012 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 2 affected
crates/psh/src/builtin/plugin.rs:1 | decision reference | `rg -n` finds 0015 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 2 affected
crates/psh/src/builtin/printf.rs:136 | decision reference | `rg -n` finds 0035 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 2 affected
crates/psh/src/builtin/shopt.rs:1 | decision reference | `rg -n` finds 0008, 0037 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 2 affected
crates/psh/src/builtin/test.rs:1 | decision reference | `rg -n` finds 0008 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 2 affected
crates/psh/src/builtin/timings.rs:1 | decision reference | `rg -n` finds 0045 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 2 affected
crates/psh/src/data.rs:318 | decision reference | `rg -n` finds 0052 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 2 affected
crates/psh/src/data.rs:400 | decision reference | `rg -n` finds 0051 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 2 affected
crates/psh/src/exec.rs:37 | decision reference | `rg -n` finds 0012 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 2 affected
crates/psh/src/exec.rs:49 | decision reference | `rg -n` finds 0012 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 2 affected
crates/psh/src/exec.rs:934 | decision reference | `rg -n` finds 0038 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 2 affected
crates/psh/src/arith.rs:117 | decision reference | `rg -n` finds 0039 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 1 affected
crates/psh/src/array.rs:1 | decision reference | `rg -n` finds 0008 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 1 affected
crates/psh/src/array.rs:18 | decision reference | `rg -n` finds 0034 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 1 affected
crates/psh/src/brace.rs:1 | decision reference | `rg -n` finds 0008, 0034 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 1 affected
crates/psh/src/builtin/compgen.rs:1 | decision reference | `rg -n` finds 0008 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 1 affected
crates/psh/src/builtin/declare.rs:1 | decision reference | `rg -n` finds 0008 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 1 affected
crates/psh/src/builtin/history.rs:1 | decision reference | `rg -n` finds 0011 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 1 affected
crates/psh/src/builtin/test.rs:150 | decision reference | `rg -n` finds 0035 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 1 affected
crates/psh/src/builtin/vars.rs:265 | decision reference | `rg -n` finds 0038 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 1 affected
crates/psh/src/builtin.rs:480 | decision reference | `rg -n` finds 0010 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 1 affected
crates/psh/src/data.rs:501 | decision reference | `rg -n` finds 0048 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 1 affected
crates/psh/src/data.rs:576 | decision reference | `rg -n` finds 0050 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 1 affected
crates/psh/src/data.rs:1136 | decision reference | `rg -n` finds 0052 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 1 affected
crates/psh/src/data.rs:1177 | decision reference | `rg -n` finds 0052 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 1 affected
crates/psh/src/exec.rs:41 | decision reference | `rg -n` finds 0012 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 1 affected
crates/psh/src/exec.rs:1271 | decision reference | `rg -n` finds 0012 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 1 affected
crates/psh/src/expand.rs:12 | decision reference | `rg -n` finds 0023 in this comment block. | low: Keep any constraint or external standard cited alongside it. | 1 affected

80 additional findings.

## 3. Tests

Section 3 uses the existing suite only as evidence of overlapping coverage. The corpus guard at `crates/psh-syntax/tests/corpus.rs:66` prevents a vacuous run. The substantive assertions follow at :82.

File:line | Kind | Evidence | Risk | Lines
--- | --- | --- | --- | ---:
crates/psh/src/data/tests.rs:6 | duplicate conversion cases | `rg -n '007\|NaN\|0x10\|1e3' crates/psh/{src/data/tests.rs,tests/data.rs}` pairs the unit inputs at :9, :13, :15, :21, :25, :27, :31 and :37 with the CSV record and exact JSON output at crates/psh/tests/data.rs:84–85. Both also check an integer above i64, but the unit case at :40 checks the immediate boundary. | low: Remove overlapping rows only if the distinct numeric boundaries and malformed inputs still have proof. | 8
crates/psh-syntax/tests/syntax/heredoc.rs:80 | duplicate span case and bespoke body | `rg -n 'EOF\|empty_body_span' crates/psh-syntax/tests/syntax/heredoc.rs` pairs :81–88 with :65. Both check that an empty body's span contains only the terminator. The standalone test uses an unquoted delimiter and asserts numeric offsets, while the row uses a quoted delimiter and checks the slice. | low: Preserve the unquoted case through a row if both parser paths are needed. | 8
crates/psh/src/builtin/dirstack/tests.rs:38 | overlapping private helper case | `rg -n 'pushdignoredups\|push_dir' crates/psh/src/builtin/dirstack tests/l3/dirs` pairs :43–44 with the revisit and printed order at tests/l3/dirs/options.sh:2–6. | low: Preserve the separate out-of-range `entry` assertion if thinning the private test. | 2
crates/psh/src/builtin/dirstack/tests.rs:15 | overlapping private helper rows | `rg -n 'entry_index\|pushdminus\|cd [+\-][0-9]' crates/psh/src/builtin/dirstack tests/l3/dirs` pairs the sign and bounds classes at :17–29 with tests/l3/dirs/cd-entry.sh:6–19, which asserts the resulting stack and an out-of-range failure. | medium: The overflow, literal operands and explicit zero and tilde cases have narrower coverage in the suite. | 4–6

0 additional findings.

## 4. Copies

File:line | Kind | Evidence | Risk | Lines
--- | --- | --- | --- | ---:
crates/psh-syntax/src/parse/lexer.rs:83 | repeated ASCII identifier rule | `rg -n 'is_name\|is_ascii_alphabetic\|is_ascii_alphanumeric' crates/psh-syntax/src/parse/{lexer,param}.rs crates/psh/src/{shell,arith}.rs` locates the same letter-or-underscore start and alphanumeric-or-underscore continuation in lexer.rs:83–86, parse/param.rs:21–23, shell.rs:382–384 and arith.rs:238 and :330. The lexer also repeats the continuation predicate at :394. | medium: Share the character rule only. Byte input, cooked text and arithmetic token boundaries have different contracts. | 3–6

## 5. Public readiness of docs and repo text

Whole-content candidates are `docs/briefs/` (137 files scanned, 433 matching lines), `docs/model-routing.md` and `docs/progress.md`. Briefs with zero keyword hits still belong to the internal work record. The text inventory searched Git-indexed files and the supplied brief for private hosts, local paths, private address patterns, private tooling, model names and currency patterns. Generic loopback examples, version numbers and product `flock` usage were excluded. Counts are keyword-based.

File:line | Kind | Evidence | Risk | Lines
--- | --- | --- | --- | ---:
.github/workflows/ci.yml:23 | runner routing | nixmox self-hosted runner labels | high: The labels control where jobs run. | 4
.github/pull_request_template.md:12 | host and gate path | dev VM and absolute flock gate path | high: The template can copy the local path into PR bodies. | 2
.github/actionlint.yaml:1 | runner routing | self-hosted runner label declaration and config reference | medium: Match the workflow labels if changed. | 3
docs/model-routing.md:5 | whole-file internal record | model assignments, review routing and worker outcomes | medium: Preserve any local references if moving the record. | 161
docs/progress.md:19 | whole-file internal record | private hosts and agent reviews in the dated project log | medium: Keep user-facing milestone history accessible if moving the record. | 54
bench/configs/config-heavy.lua:187 | author tool setup | Tandem-specific benchmark fixture commands | medium: A fixture change can alter the baseline. | 9
docs/known-issues.md:14 | author host setup | herdr execution notes, VM workarounds and Tandem | medium: Keep the reproducible test and shell gotchas. | 5
docs/review.md:9 | host-specific procedure | dev VM check and recording instructions | low: Describe the required environment using portable terms. | 2
AGENTS.md:93 | host-specific instructions | dev VM and Tandem setup | low: Keep the repo rules and command contracts. | 3
Makefile:118 | host-specific comment | dev VM parallelism comment | low: Only a comment. | 1
bench/bench.sh:11 | host-specific comment | origin of baseline on a dev VM | low: Keep the measurement prerequisites. | 1
docs/audits/0015-lean-audit.md:97 | host-specific note | dev VM gate direction | low: The finding remains valid without the host. | 1
spec/decisions/0049-lean-prelude.md:7 | host-specific provenance | dev VM named in measurement context | low: Keep the machine class and measurement method if needed. | 2
docs/briefs/0073-mutants-timeout.md:7 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 10
docs/briefs/0012-signals-and-options.md:17 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 9
docs/briefs/0021-m1-close.md:8 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 7
docs/briefs/0081-bench-baseline.md:16 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 7
docs/briefs/0002-syntax.md:15 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 6
docs/briefs/0018-m1-finish.md:8 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 6
docs/briefs/0019-thin-tests.md:8 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 6
docs/briefs/0031-harness-leak.md:9 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 6
docs/briefs/0045-c7-port.md:8 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 6
docs/briefs/0056-m4-compat.md:9 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 6
docs/briefs/0057-m4-extglob.md:35 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 6
docs/briefs/0061-m4-perf.md:10 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 6
docs/briefs/0076-restricted-landlock.md:58 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 6
docs/briefs/0003-common.md:45 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 5
docs/briefs/0020-thin-parser-tests.md:11 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 5
docs/briefs/0032-eval-syntax-error.md:23 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 5
docs/briefs/0033-vi-rest.md:22 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 5
docs/briefs/0034-c1-lua-core.md:44 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 5
docs/briefs/0035-bench-shells.md:32 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 5
docs/briefs/0036-c2-prompt.md:48 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 5
docs/briefs/0037-c3-binds-hooks.md:50 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 5
docs/briefs/0038-c4-commands.md:43 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 5
docs/briefs/0039-c5-completion.md:52 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 5
docs/briefs/0040-menu-fish.md:56 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 5
docs/briefs/0041-c6-plugins.md:61 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 5
docs/briefs/0042-c6-spawn.md:46 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 5
docs/briefs/0053-m4-dirstack.md:61 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 5
docs/briefs/0054-posix-paren.md:46 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 5
docs/briefs/0055-m4-complete.md:66 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 5
docs/briefs/0059-m4-bashvars.md:50 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 5
docs/briefs/0060-m4-bashcomp.md:41 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 5
docs/briefs/0062-lastpipe.md:22 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 5
docs/briefs/0064-bash-gaps.md:36 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 5
docs/briefs/0077-restricted-seccomp-namespaces.md:64 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 5
docs/briefs/0002-common.md:12 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0022-i1-prompt.md:11 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0023-i2-job-control.md:11 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0024-i3-history-startup.md:11 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0025-i4a-editor.md:12 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0026-i4b-vi-kitty.md:12 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0027-i5-highlight-suggest.md:11 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0028-i6-terminal.md:13 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0029-m2-signals.md:31 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0030-m2-last-cases.md:37 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0043-c7-integrations.md:59 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0044-c7-compat.md:60 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0046-port-fixes.md:45 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0047-m4-suites.md:70 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0048-m4-arrays.md:71 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0049-m4-tests-arith.md:53 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0050-m4-expansions.md:54 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0051-m4-globs.md:52 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0052-m4-options.md:54 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0058-fix-daily.md:46 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0063-floats.md:40 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0065-zsh-follow-ups.md:47 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0066-agent-core.md:55 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0067-agent-trace.md:49 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0068-agent-timeouts.md:55 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0069-agent-output-cap.md:46 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0070-footgun-guard.md:65 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0071-restricted-policy.md:64 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0074-restricted-forbidden.md:64 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0075-restricted-allowlist.md:68 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0079-ipc-socket.md:53 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0080-ipc-ctl.md:53 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0082-timings.md:51 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0083-async-hooks.md:58 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0084-snappy-close.md:37 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0085-data-core.md:67 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0086-data-csv.md:64 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0087-data-commands.md:68 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0088-data-table.md:74 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0089-lean-prelude.md:49 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0090-test-reliability.md:57 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0091-lean-pass.md:45 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0092-data-sql.md:78 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0093-data-lua.md:77 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0094-editor-bugs.md:12 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0099-last-beads.md:29 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 4
docs/briefs/0002.report.md:30 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 3
docs/briefs/0003-executor-core.md:13 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 3
docs/briefs/0013-m1-exit-triage.md:15 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 3
docs/briefs/0014-invocation-options.md:17 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 3
docs/briefs/0016-lean-cleanup.md:10 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 3
docs/briefs/0072-pure-script.md:25 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 3
docs/briefs/0095-text-bugs.md:42 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 3
docs/briefs/0096-process-bugs.md:42 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 3
docs/briefs/0097-table-themes.md:56 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 3
docs/briefs/0098-restricted-bugs.md:42 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 3
docs/briefs/0100-table-tools.md:59 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 3
docs/briefs/0101-table-named.md:65 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 3
docs/briefs/0102-m6-close.md:31 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 3
docs/briefs/0103-full-man.md:38 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 3
docs/briefs/0008-parameters.md:19 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 2
docs/briefs/0009-substitutions.md:21 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 2
docs/briefs/0010-control-flow.md:20 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 2
docs/briefs/0011-builtins.md:23 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 2
docs/briefs/0017-m1-yash-groups.md:7 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 2
docs/briefs/0078-m5-demo.md:25 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 2
docs/briefs/0001.report.md:14 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 1
docs/briefs/0015-lean-audit.md:9 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 1
docs/briefs/0104-hygiene-audit.md:27 | private brief | Text search matched private tooling, infrastructure or model references. | medium: Keep checklist and PR proof links intact if relocating briefs. | 1

## 6. README

File:line | Kind | Evidence | Risk | Lines
--- | --- | --- | --- | ---:
README.md:20 | stale status | `rg -n 'structured data\|M6 IPC and data' README.md` pairs "Next" at :20–21 with the data recording at :79–84 and the completed M6 entry at :96. | low: Update the short status at the top. | 2
README.md:113 | install and demo gap | `rg -n 'nix build\|cargo build\|data build\|psh-full' README.md flake.nix` shows six recordings before install instructions. The data recording at README.md:79 uses a build variant absent from the install examples. | low: Put a runnable data-build command near the demo and make Install reachable from the top. | 4
README.md:7 | broad compatibility claims | `rg -n 'unchanged\|100%\|same result\|your config\|Measured with' README.md` finds general compatibility and timing claims at :7 and :161–165. The demo shows selected shell features and :99–108 lists bounded suites. The performance claims have no adjacent reproducible benchmark. | medium: Scope the public wording to the demonstrated cases and link the timing method. | 4
README.md:159 | repeated scope | `rg -n 'autosuggestions\|suggestions\|highlighting\|POSIX\|static' README.md` shows feature inventory in the opening note, the comparison table, demos and Principles. | low: Keep the principles that explain decisions, with less repetition of the capabilities. | 4
