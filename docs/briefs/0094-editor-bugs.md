# 0094: editor bugs (Q2)

bd: psh-2vz, psh-3ju, psh-2fa

## Goal

Zero open beads before the daily-drive trial (the user's goal). Q2 closes the three editor beads. Users see each of them
in daily use.

## Beads

- **psh-2vz** (P2): the first line typed right after psh starts is sometimes not drawn. It was seen in vhs on dev-02: start
  with `env -u PS1 psh`, sleep 3 s, type `git checkout fe` and press Tab. The prompt shows `$ ` with the cursor at the end
  of the typed text, but the text and the menu are not drawn. The same keys as the second command draw correctly.
  Reproduce it in a pty row first (keys sent before and after the first prompt is drawn, with and without Tab). Look at
  what happens to keys that arrive while the shell starts (startup hooks, async segments, the first draw of the screen).
- **psh-3ju** (P2): the autosuggestion stays on the line after Enter and after Ctrl-C. `Session::accept`
  (`crates/psh-editor/src/lib.rs`) goes below the line without drawing it once more without the hint, also with a
  transient prompt. So the scrollback shows `pushd ../d` while `pushd` ran. The fix in the bead: draw the line with no hint
  before finish in accept, and for Interrupt.
- **psh-2fa** (P3): zsh HIST_REDUCE_BLANKS. Add the history option `psh.opt.hist_reduce_blanks` (default off, as zsh).
  When it is on, runs of blanks outside quotes collapse before the line is added to history. Copy how the other history
  options are read (0011). Fill the checklist line if one exists.

## Budget

About 120 source lines and 100 test lines, net.

## Files to read

AGENTS.md, docs/review.md, spec/decisions/0006, 0007, 0011; `crates/psh-editor/src/lib.rs`, `crates/psh/src/history.rs`,
`crates/psh/tests/interactive.rs` (the pty helpers in `tests/common/`).

## Your role: one worker on dev-01

One worker, in the `tdm` space `q2-editor` on dev-01, branch `q2-editor`. Start no other agents. Commit and push the branch at each
green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-q2-editor.md`, then stop. Ask questions for the user in this terminal, one at a time. Other workers run at the
same time on other branches (the gate lock makes the gates take turns).

## Method

For each bead, in this order: reproduce it, write one red row (a suite case in `tests/posix/` or `tests/posix/ext/` for script
behavior, or a row in the Rust table of the area), see it fail for the expected reason, write the least code that makes
it pass, then run the tests of the area. One commit per bead (`fix(<area>): ...`, with the bead id in the body). Compare
with bash 5.3 (and zsh for zsh features) in the dev shell before you decide what is right. If a bead is already fixed on
main, or the bead is wrong, prove it with a row and say so in the report: do not change code for it.

## Constraints

- Change POSIX behavior on purpose only with a decision record (AGENTS.md). If a fix needs one, or bash and POSIX
  disagree, stop and ask the user.
- No new crate, no flake input, no new feature flag. No `pub` beyond `pub(crate)`. Use `#[expect]` with a reason, never
  `#[allow]`. Search for an existing function before you write one (`rg`).
- Other workers run on other branches at the same time. Touch only the files that your beads need. Do not reformat or
  rename code outside them.
- Mutants: zero missed in the critical modules that the diff touches (`.cargo/mutants.toml`).
- Never print the environment or a secret. Never use `sudo`. Never use `pkill -f`. Put scratch folders in `mktemp -d` only.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- If you go over the budget, stop and ask the user with the numbers. The user accepts up to +20% for fixes that a review
  finds. If a check fails twice, stop and ask the user in this terminal.

## Done when

- Each bead has a red and a green row, or a proof that it needs no change.
- On the branch, once: `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"`
  and `nix build .#psh` pass, and the branch is pushed.
- `make posix`, `make l2`, `make l3` and `make compat` run once at the end. Counts are the same as base or higher, and
  the report gives both.
- The report gives, per bead: the cause, the red and green rows, and the commit. It also gives the net source and test
  lines.
