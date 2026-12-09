# 0149: integrations for oh-my-posh and fnm (integration-prompt-env)

bd: psh-64x.6

## Goal

`psh.use("oh-my-posh")` gives the oh-my-posh prompt (left and right) with the status, the command time, the jobs and
the width, and a slow oh-my-posh never holds a key. `psh.use("fnm")` puts fnm's Node on `PATH` at load and switches
it on `cd` into a folder with `.node-version` or `.nvmrc`, as `fnm env --use-on-cd` does in other shells.

## Files to read

- AGENTS.md; `docs/research/completions-plan.md` (Worker rules); `docs/research/completions-corpus.md`.
- `crates/psh/integrations/starship.lua` (async prompt segments), `mise.lua` (env at load and on `cd`);
  `crates/psh/src/lua.rs` (`INTEGRATIONS`); `docs/book/src/config/lua.md` (Prompt, Hooks, `psh.use`).
- The upstream docs: `oh-my-posh print primary --help`, `oh-my-posh init bash --print`, `fnm env --help`. Run the
  real tools in a `nix shell nixpkgs#oh-my-posh nixpkgs#fnm` on the build VM; nothing is committed from it.

## Design

- `oh-my-posh.lua`: copy the shape of `starship.lua` (two copies are allowed; extract at the third). Left:
  `oh-my-posh print primary`, right: `oh-my-posh print right`, with the status, execution time in ms, jobs,
  terminal width and `--pwd`. Choose the `--shell` value that gives plain ANSI output (check the real tool and write
  the reason in a comment). A config file comes from `POSH_THEME` or the oh-my-posh default; psh adds no option.
- `fnm.lua`: at load run `fnm env --json` and set the variables it gives; put `$FNM_MULTISHELL_PATH/bin` first on
  `PATH` (the JSON has no `PATH`; check this with the real tool). On the `cd` hook, when `.node-version` or `.nvmrc`
  is in the new folder, run `fnm use --silent-if-unchanged` and show its error output. Copy the hooks of `mise.lua`.

## Tests

Red first. One new row in `INTEGRATION_ROWS`, "The prompt and env integrations", with fake `oh-my-posh` and `fnm`
programs on `PATH` that log their arguments and print fixed output. Pairs: the prompt shows the fake left output and
the log has the status and width; after `false` the status is 1; with fnm, `PATH` has the multishell `bin` first,
and `cd` into a folder with `.nvmrc` logs `use --silent-if-unchanged`. Add both names to
`integrations_do_nothing_without_their_program`.

Budget: about 150 net lines.

## Done when

- The red row failed because the integrations did not exist, and is green now.
- The gate of the Worker rules passes; the branch `integration-prompt-env` is pushed; the report is written.
