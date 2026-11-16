# 0019: Definition of done for v1

Status: accepted, 2026-11-15. Changed 2026-11-16: smoosh part of check 1.

## Decision

v1 is done when all four are true:

1. 100% pass on the POSIX test suite set (0008). For smoosh, 100% of the target list of 0020, and each
   triaged smoosh task is closed.
2. Each line in docs/v1-checklist.md has a passing test.
3. The compat corpus works: nvm.sh (with its bash completion), bash-completion, asdf, sdkman and the conda
   shell hook can be sourced and their main commands work. The corpus is a flake input with pinned versions.
4. The user's real `~/.zshrc`, ported to `.pshrc` and `config.lua`, works as the login shell for one week.
   Each problem found becomes a bd task and must be fixed.

All features in decisions 0002–0018 are in v1. Nothing is moved to a later version.
