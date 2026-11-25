# 0058: fixes for daily use

bd: psh-69w, psh-8me, psh-cz5.3.4, psh-2ge, psh-ofw

## Goal

Five small fixes that the user hits each day. One commit for each, red row first where a row can show it. No other change.

## Fixes

1. **Blank line after a full row** (psh-69w). `layout` in `crates/psh-editor/src/screen.rs`: a row that fills the width exactly and then a
   newline gives two rows. With 40 columns, PS1 of 40 `x` and a newline draws `\r\n\r\n`; 39 and 41 are right. It must draw one row break, in
   the prompt and in the line. The cursor rule ("a row that is full is followed by a row, which holds the cursor when it is at
   the end of the full row") stays. Check the right prompt, colors that cross the break, wide characters (2 columns) and tabs at the edge,
   the menu and the resize code that use the rows.
2. **starship custom modules** (psh-8me). `crates/psh/integrations/starship.lua` sets `STARSHIP_SHELL` to `psh`; starship runs its custom
   modules with that program, so they are empty when psh is not on PATH. Use `sh`: the output is the same otherwise. The case for it: a fake
   `starship` on PATH that prints `$STARSHIP_SHELL` (the tests of the integration have such a fake).
3. **setopt history names and `type -a`** (psh-cz5.3.4).
   - `APPEND_HISTORY`, `INC_APPEND_HISTORY`, `SHARE_HISTORY`: psh always does this (0011). `setopt` accepts them; `unsetopt` of one is
     an error that says so. `HIST_IGNORE_DUPS` and `HIST_IGNORE_SPACE` set `history.keep_dups` and `keep_spaced` (as `psh.opt`
     does, one source). `HIST_REDUCE_BLANKS`: psh-2fa, not here: accepted with no effect, and a line in docs/known-issues.md.
     Look at how `ZSH` in `builtin/zsh.rs` finds its options, and at how `setopt` alone lists them (`histignoredups` is listed when on).
     `nohistignoredups` inverts it, as the other names do. Off in posix mode as `setopt` is.
   - `type -a name...`: every definition, in the order alias, keyword, function, built-in, then each `PATH` folder with an executable
     (bash: `type -a`). Same texts as `type`. Extend `lookup`/`describe`; do not add a second search of PATH. In posix mode
     `type -a` stays an illegal option. Compare with bash for `sh`, `ls` as a function, `cd`, `if`, an alias and a missing name.
4. **No wait at a terminal without the kitty protocol** (psh-2ge). `query_kitty` in `crates/psh-editor/src/lib.rs` writes `CSI ? u` and waits 50 ms.
   Write `CSI ? u` and `CSI c` (device attributes, which every common terminal answers), read until the answer of `CSI c` (`CSI ? … c`), and
   use the kitty answer if it came before it. The 50 ms stays as the limit for a terminal that answers nothing. A key typed in the wait is not
   lost: it is the first key of the line. A device answer that comes later than the limit is not a key of the line: drop it. A `dumb`
   terminal is not asked, as now. Measure: `--pure` first prompt with a terminal that answers only `CSI c` (about 52 ms before).
5. **Limit of the compat cases** (psh-ofw). The user allowed this: in `crates/psh/tests/posix.rs` the 2 s limit of one case becomes 10 s for
   the cases of `tests/compat` only, and the message says the limit. Expected output does not change.

Budget: 120 source lines net, 80 Rust test lines net. Over it: stop and ask with the numbers from
`git diff --numstat origin/main -- crates`.

## Files to read

- AGENTS.md; docs/review.md; spec/decisions/0011, 0034
- `crates/psh-editor/src/screen.rs` (`layout` and its tests), `lib.rs` (`query_kitty`, `read_key`, `Signals`, `Raw`);
  `crates/psh/tests/interactive.rs` (`kitty_keys_decode_to_the_keys_of_the_tables`, the starship tests); `builtin/zsh.rs`, `builtin/search.rs`,
  `history.rs`, `lua.rs` (`set_option`); `crates/psh/tests/posix.rs`; `bench/first-prompt.py` (it answers `CSI c` already)

## Your role: one worker on dev-02

One worker, in the `tdm` space `fix-daily` on dev-02, branch `fix-daily`. Start no other agents. Commit and
push the branch at each green step; never push `main`. Do not run `bd sync` or write bd. Write your report to
`~/reports/build-fix-daily.md`, then stop. A question for the user goes in this terminal. No other worker runs. Do not
merge `main` unless the orchestrator asks. If `git commit` or `git push` is denied, say so in the report and leave the work staged.

## Constraints

- Copy the repo patterns and search (`rg`) before you add a helper. No helper for one caller. Keep the code small.
- No new crate, no flake input, no lock file change. `#[expect]` with a reason, never `#[allow]`.
- Valid POSIX scripts must not change: `make posix` stays yash-m1 4009/4009, smoosh target 153/153 and 5/5, own all.
- Existing test rows do not change, except the limit of fix 5. A row that must change: stop and ask.
- Never print the environment or a secret: no `env`, `printenv`, `export -p`, `declare -x` or `set` without a filter.
- Scratch folders: remove them by a literal path, never by a variable. Never use `pkill -f`: end your own processes by their pid.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when

- On branch `fix-daily`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and `nix build .#psh`
  pass; the branch is pushed. Wait for the lock only; no load gate, never plain `flock`.
- `make posix` and `make l3` once at the end, with counts before and after in the report.
- A recording (docs/review.md): `docs/evidence/fix-daily.tape` with the settings of `m4-extglob.tape`, then
  `docs/evidence/record.sh fix-daily`: a prompt whose first row fills the width exactly (before: an empty row), `type -a sh`, and
  `setopt SHARE_HISTORY HIST_IGNORE_DUPS; setopt`. Read the last part of the transcript and the last frame yourself.
- The report gives red and green per fix, the measured first prompt of fix 4 before and after, differences from bash, and net lines.
