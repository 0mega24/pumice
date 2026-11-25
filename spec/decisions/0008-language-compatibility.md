# 0008: Language compatibility levels

Status: accepted, 2026-11-15. Changed 2026-11-16: `$'..'` and `;&` are L1 (POSIX.1-2024).

## Context

pumice must replace zsh as a login shell and must run real-world scripts. Full POSIX comes first, then
common bash, then a set of zsh features.

## Decision

Three levels, built in this order:

| Level | Scope | Reference for expected output |
|---|---|---|
| L1 POSIX | POSIX.1-2024 XCU chapter 2 (Shell Command Language) and the shell builtins of XCU chapter 3. | dash and yash. If they differ, the POSIX text decides. The test names the section. |
| L2 bash | `[[ ]]`, `=~`, `(( ))`, `let`, indexed and associative arrays, `local`, `declare`/`typeset` (subset), brace expansion, process substitution, here strings, `${v//a/b}`, `${v:o:l}`, `${v^^}`, `function` keyword, `source`, `pipefail`, `shopt` (subset). | bash. |
| L3 zsh | `**` recursive glob, glob qualifiers (`*(.)`, `*(/)`, `*(om[1])`), parameter flags (`${(s:,:)v}`, `${(j:-:)a}`, `${(U)v}`), `AUTO_CD`, the dir stack (`AUTO_PUSHD`, `PUSHD_SILENT`, `PUSHD_IGNORE_DUPS`, `PUSHD_MINUS`, `cd -N`, `dirs -v`), named dirs (`hash -d`), `print -P` prompt escapes, `setopt` for these options. | zsh. |

Rules:

- An L2 or L3 feature must not change the result of a valid POSIX script. The exceptions are `|>` (0004)
  and, on by default, brace expansion and `**` (0034), `&>` and `echo -e` (0035).
- L1 includes the POSIX.1-2024 additions to chapter 2, for example `$'..'` (2.2.4) and the `;&` case
  terminator (2.9.4.3). dash does not have them, so their expected output comes from yash.
- `--posix` (also `set -o posix`, and psh run as `sh`) turns off L2, L3 and `|>`.
- Arrays are 0-based, as in bash. zsh array options (`KSH_ARRAYS` and others) are not supported.

Test suites:

- "100% POSIX" means all tests pass in this set: the yash POSIX tests, the smoosh tests, and our own tests for
  each section of XCU chapter 2.
- L2: the bash parts of the Oils spec tests.
- L3: our own tests.
- External suites are flake inputs. They are not copied into the repo, because their licenses differ (yash is
  GPL-2.0).

## Consequences

- The Open Group test suite (VSC-PCTS) is not freely available. "100% POSIX" is defined by the set above.
- Each L2 and L3 feature has a line in docs/v1-checklist.md.
