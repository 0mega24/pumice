# 0119: `psh.use("ghostty")`: parity with Ghostty's shell integration (psh-68c.10)

## Goal

The user runs psh in Ghostty with `shell-integration = none` (Ghostty has no psh script). psh already writes the
prompt marks (OSC 133), the folder (OSC 7) and the title. Ghostty's zsh script adds three more features that the user
had in zsh (`shell-integration-features = cursor,sudo,title,ssh-env,ssh-terminfo,path`). Add them as a built-in
integration, as the others in `crates/psh/integrations/` (`zoxide.lua`, `fzf.lua`): the user turns it on with
`psh.use("ghostty")` in `config.lua`.

## Design

The integration does nothing unless the shell runs in Ghostty (`TERM_PROGRAM=ghostty`, or `GHOSTTY_RESOURCES_DIR` is
set, or `TERM=xterm-ghostty`). Then:

1. **cursor**: a bar cursor (`ESC [ 5 SP q`) at each prompt, and `ESC [ 0 SP q` (the terminal's default) before a
   command runs (the `prompt` and `pre_exec` hooks). In vi command mode a block (`ESC [ 1 SP q`): only if the editor
   already tells Lua about a mode change; if it does not, leave it out and say so in the report (no Rust change in this
   slice).
2. **sudo**: a `sudo` command (with `psh.command`, as `z` in `zoxide.lua`) that runs `command sudo
   --preserve-env=TERMINFO ARGS` when `TERMINFO` is set, and plain `command sudo ARGS` when an argument is `-e` or
   `--edit` (sudoedit) or when `TERMINFO` is not set. It must pass through the exit status, the terminal and signals
   as running sudo directly does.
3. **ssh**: an `ssh` command that adds `-o "SetEnv COLORTERM=truecolor" -o "SendEnv TERM_PROGRAM
   TERM_PROGRAM_VERSION"` and runs with `TERM=xterm-256color`, unless the host is known to have the `xterm-ghostty`
   terminfo: then `TERM=xterm-ghostty`. Known means `"$GHOSTTY_BIN_DIR/ghostty" +ssh-cache --host=user@host` exits 0
   (host and user from `ssh -G ARGS`). Installing the terminfo on a new host (Ghostty's `ssh-terminfo`: `infocmp -0 -x
   xterm-ghostty | ssh host tic ...` with a control socket) is optional: do it only if it fits the budget, and only
   with the same steps as Ghostty's script (`src/shell-integration/zsh/ghostty-integration` in Ghostty's repository,
   function `ssh`); else leave it out and say so.
4. **path**: if `GHOSTTY_BIN_DIR` is set and not on `PATH`, append it.
5. **Docs**: the `psh.use` names in `docs/book/src/config/lua.md` and the line about Ghostty in
   `docs/book/src/install.md` or `interactive.md` (Ghostty: `shell-integration = none` and `psh.use("ghostty")`).

Not in this slice: a Rust change, other terminals (kitty, WezTerm), Ghostty's `title` (psh has it), the user's config
(the orchestrator adds `psh.use("ghostty")` there).

Budget: about 120 lines of Lua; tests as rows.

## Tests (red first)

Add `ghostty` to the integration list test (`crates/psh/tests/interactive.rs`, the `names` array near line 2839) and
rows that show: with `TERM_PROGRAM=ghostty` the prompt has `ESC[5 q` and a command gets `ESC[0 q` before it runs;
without it, neither; `sudo` and `ssh` with a fake `sudo`/`ssh` script on `PATH` that prints its arguments and `TERM`
(no real sudo or network): `sudo ls` gives `--preserve-env=TERMINFO ls` with `TERMINFO` set, `sudo -e f` gives
`-e f`; `ssh host` gives the two `-o` options and `TERM=xterm-256color`.

## Your role: one worker on dev-01

One worker, in the `tdm` space `ghostty` on dev-01, branch `ghostty`. Start no other agents. Commit and push the branch
at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-ghostty.md`, then stop. Ask questions for the user in this terminal, one at a time. Git: a fix to an
earlier commit of the branch is `git commit --fixup=<sha>`; before you report, fold them with
`GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main` and push with `--force-with-lease`. Never merge main
into the branch. Make file edits with the Edit or Write tool, not shell heredocs. Quote paths in `rm`
(`rm -f -- "${d:?}"/x`) and put no command substitution in an `rm` line. Run long checks as
`cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line, never for a pattern that a clean run may not print.
Run tests that start psh in a pty through `~/.config/herdr-core/sigclear setsid -w`. Before you write a function,
search for one that does the job (`rg`), also in the other integrations.

## Constraints

- No Rust source change except the registration of the new integration (the table that lists `zoxide` and the
  others). No new crate, no flake input, no CI change.
- Never run a real `sudo` or `ssh` to another host in a test or a check.
- Do not edit AGENTS.md, docs/progress.md, docs/roadmap.md or `.github/`. Do not weaken, skip or delete a test; ask
  the user in this terminal before you change an existing one.
- Before you report: `make quick`, `cargo nextest run -p psh --test interactive`, `cargo clippy --workspace
  --all-targets -- -D warnings`, and `make mutants` once (zero missed in the critical modules).
- If you go over the budget, stop and ask the user with the numbers. If a check fails twice, stop and ask the user in
  this terminal.

## Done when

- Each new row was red before the change and is green after; the commands above pass; the branch is pushed.
- The report gives the Lua lines, the red and green output, and which of the five features are in and which are left
  out, with the reason.
