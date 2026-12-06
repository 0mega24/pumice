# 0105: comment cleanup (hygiene H1)

## Goal

The repo will be public. The audit (docs/audits/0104-hygiene-audit.md, sections 2 and 4) found about 110 code comments
that cite decision numbers, which spec/decisions/0007 forbids, and about ten more that are stale, repeat the declaration,
or break the definition-block rule of AGENTS.md. `make comments` does not catch decision numbers, so they come back.
Clean them, stop them coming back, and merge one copied rule. No behavior change.

## Design

Read spec/decisions/0007, the "Writing" rules in AGENTS.md (definition blocks: all members commented or none, a blank
line around each commented member), the audit sections 2 and 4, and the `comments` target in the Makefile.

1. **Check first (red).** Extend `make comments` so that a comment that cites a decision record fails: a four-digit
   decision number (`0001` to `0099`, as written in comments: `(0047)`, `0047:`, `see 0012`, `decision 0047`,
   `spec/decisions/`), in all `COMMENT_FILES`. File modes and other octal numbers (`0600`, `0700`, `0177`, `0o644`) must
   not match: list what the pattern matches before and after, and give in the report the matches that are not decision
   numbers (must be zero). Run it: it fails on the current tree. Commit it with the cleanup (a red commit does not pass
   `make check`), or as the last commit.
2. **Decision numbers.** For each match: keep the reason the comment gives, drop the number. If the comment is only the
   number or only says "as the decision says", delete it, or write the real reason in one line if the code needs one.
   Never move rationale into code: it stays in the decision record.
3. **The other comment findings** of audit section 2: stale ones (make them true), the ones that repeat the declaration
   (delete), process or host words (`later slices`, `dev-02` in the Makefile and `bench/bench.sh`), and the definition
   blocks that mix commented and uncommented members or lack the blank lines (`shell.rs` `Options` and `Var`,
   `main.rs`, `data.rs` `Stage`). Fix each definition block as a whole: all members commented or none.
4. **One copy (audit section 4).** The "is a name" character rule (letter or `_` first, then alphanumeric or `_`) is in
   `psh-syntax` lexer.rs and parse/param.rs and in psh shell.rs and arith.rs. Make it one pair of functions in
   `psh-syntax` (it is the lower crate) and call them from the four places. Byte or char input: keep each caller's type;
   do not convert. Its own commit (`refactor(...)`), apart from the comment commits.

Commits: one per idea: the check, the decision numbers (one commit, or one per crate), the other comments, the copy.
Never mix a comment change with a code change in one commit.

Not in H1: the test overlaps of audit section 3 (the user skipped them), the possibly unused tree fields of section 1
(the tree stays lossless, 0009), docs and README text (later slices), anything in `docs/` or `spec/`.

Budget: Rust source net zero or lower. No test change, except the existing tests that call the moved functions.

## Your role: one worker on dev-02

One worker, in the `tdm` space `comment-cleanup` on dev-02, branch `comment-cleanup`. Start no other agents. Commit and
push the branch at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-comment-cleanup.md`, then stop. Ask questions for the user in this terminal, one at a time. Git: a fix
to an earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main into
the branch. Scratch cleanup: quote paths (`rm -f -- "${d:?}"/x`), so no permission prompt stops you.

## Constraints

- No behavior change. No new crate, no flake input, no feature flag. No `pub` beyond `pub(crate)`, except what
  `psh-syntax` must export to `psh` (copy how it exports its other items).
- Do not edit AGENTS.md, docs/, spec/, `.config/` or `.github/`. The Makefile: only the `comments` target and the
  `dev-02` comment.
- Never print the environment or a secret. Never use `sudo`. Never use `pkill -f`. Scratch folders through `mktemp -d`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when

- `make comments` fails on `main` and passes on the branch; the report gives the pattern and shows zero false matches.
- On the branch, once: `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"`
  and `nix build .#psh` pass, and the branch is pushed.
- The report gives the number of comments changed and deleted, the net Rust source lines, and each commit.
