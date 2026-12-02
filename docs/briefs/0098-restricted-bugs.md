# 0098: restricted and agent bugs (Q5)

bd: psh-vtu, psh-ald, psh-ici, psh-9jb

## Goal

Zero open beads before the daily-drive trial (the user's goal). Q5 closes the beads about restricted mode, agent output
and Lua loading. Restricted mode is a security boundary: each fix needs a row that shows the refusal.

## Beads

- **psh-vtu** (P2): restricted `cd` writes `allowed=yes` to the log before it refuses a folder outside the profile, and no
  `allowed=no` entry follows. PR 86 fixed the same order for `open`: copy that fix. Row: the log after a refused `cd` has
  one `allowed=no` entry and no `allowed=yes`.
- **psh-ald** (P3): a listed path that the user can change chooses what the landlock rule opens. Example: the profile
  lists `/home/u/proj`, and the user replaces `proj` with a symlink to `/etc` before psh starts. The user chose: refuse
  symlinks. At start, each listed path is walked one part at a time (`openat` with `O_NOFOLLOW`, or the existing helper
  if there is one). A part that is a symlink is refused with a clear policy error, so psh does not start in restricted
  mode. Exception: a symlink that root owns, in a folder that root owns and that no one else can write, is followed, so
  `/bin` and `/lib` (symlinks to `/usr` on Artix and Arch) still work. Write the rule in 0013 (a new section, the same
  record). Rows: a user symlink in the path is refused; a root-owned system link (`/bin` if it is a link on the test
  host, else skip that row with a reason) works; a plain folder works.
- **psh-ici** (P3): with `-i` and JSON errors (`--json-errors` or the option that turns them on), Lua diagnostics and hook
  errors stay plain text (`lua.rs` report, and `io.stderr:write`). A newline in a Lua error makes two lines. Route the
  Lua reports through the JSON error writer when it is on, with the newline inside the JSON string. `io.stderr:write`
  from user code stays as the user wrote it (it is the user's output, not a diagnostic). Say so in the report. The JSON
  schema of 0012 must not change: use the existing fields.
- **psh-9jb** (P3): Lua `load()` in config and plugins accepts binary chunks, and a bad chunk can crash psh. Make user
  `load`, `loadfile` and `dofile` text-only (mode `"t"`). The embedded bytecode of 0049 stays: it loads through the
  Rust side, not through user `load`. Row: `load(string.dump(function() end))` in config gives an error, and psh does
  not crash.

## Budget

About 200 source lines and 160 test lines, net.

## Files to read

AGENTS.md, docs/review.md, spec/decisions/0002, 0006, 0007, 0012, 0013, 0049; `crates/psh/src/policy.rs` and `policy/`,
`crates/psh/src/lua.rs`, `crates/psh/src/prelude.lua`, `crates/psh/tests/restricted.rs`, PR 86 (the `open` log order).

## Your role: one worker on dev-02

One worker, in the `tdm` space `q5-restricted` on dev-02, branch `q5-restricted`. Start no other agents. Commit and push the branch at each
green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-q5-restricted.md`, then stop. Ask questions for the user in this terminal, one at a time. Other workers run at the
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
