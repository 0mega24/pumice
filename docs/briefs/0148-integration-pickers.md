# 0148: integrations for pickers (integration-pickers)

bd: psh-64x.5

## Goal

`psh.use` turns on mcfly, television, navi, yazi and broot. Their own init scripts are for zsh, bash or fish; these
integrations give the same user-visible result with the hooks, key bindings and commands of psh.

## Files to read

- AGENTS.md; `docs/research/completions-plan.md` (Worker rules); `docs/research/completions-corpus.md`.
- `crates/psh/integrations/atuin.lua` (history and Ctrl-R), `fzf.lua` (key bindings that change the line),
  `zoxide.lua` (`psh.command` that changes the folder); `crates/psh/src/lua.rs` (`INTEGRATIONS`, `compiled!`);
  `docs/book/src/config/lua.md` (sections Hooks, Editor and keys, `psh.use`).
- The upstream init script of each tool (for example `mcfly init bash`, `tv init zsh`, `navi widget bash`,
  `broot --print-shell-function bash`, the yazi docs "Shell wrapper"). Run the real tool in a `nix shell
  nixpkgs#<tool>` on the build VM if it is not there; nothing is committed from it.

## Design

- `mcfly`: at load set `MCFLY_SESSION_ID` (random) and `MCFLY_HISTORY` (a file that psh appends each command to, as
  the bash script does); after each command run `mcfly add --exit <status>` as the bash script does. Ctrl-R:
  `mcfly search -o <file> -- <line>`; the file says `mode run` or `mode display` and the command line; put the line
  in the buffer, and for `run` also run it. Copy the structure of `atuin.lua`.
- `television`: Ctrl-T runs `tv` for the word at the cursor and inserts the result (the smart-autocomplete mode of
  `tv init`); Ctrl-R runs the shell history channel of tv and puts the choice in the buffer. Copy `fzf.lua`. The
  last `psh.use` owns Ctrl-R, as for fzf and atuin.
- `navi`: Ctrl-G runs `navi --print` with the line as query and puts the result in the buffer.
- `yazi`: the command `y` runs `yazi --cwd-file=<tmp> <args>`; after it ends, `cd` to the folder in the file when it
  is not empty and not the current folder. Remove the temp file.
- `broot`: the command `br` runs `broot --outcmd <tmp> <args>`; the file holds shell code (a `cd`); run it with
  `psh.run`, then remove the file.

Each integration does nothing when its program is not on `PATH` (the loader does that already; check it).

## Tests

Red first. One new row in `INTEGRATION_ROWS`, "The picker integrations", with fake `mcfly`, `tv`, `navi`, `yazi`
and `broot` programs on `PATH` that log their arguments and print a fixed answer. One pair for each: Ctrl-R with
mcfly puts its line in the buffer; Ctrl-T with tv inserts its answer; Ctrl-G with navi; `y` then `pwd` shows the
folder of the cwd file; `br` then `pwd`. Add the names to the test `integrations_do_nothing_without_their_program`.

Budget: about 250 net lines.

## Done when

- The red row failed because the integrations did not exist, and is green now.
- The gate of the Worker rules passes; the branch `integration-pickers` is pushed; the report is written.
