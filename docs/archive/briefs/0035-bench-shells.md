# 0035: Bench against a configured zsh and fish

bd: psh-cvo.8

## Goal

The speed target is a real configured shell (the user, 2026-11-24): psh with its config must start
to its first prompt about as fast as zsh with a plugin-heavy `.zshrc` and fish with a usual config,
or faster. `make bench` shows the three; `make bench-check` fails when psh is slower than that zsh.

## Design

- `flake.nix`: a dev shell `devShells.bench` (the normal dev shell stays as it is) with what the
  bench needs: `hyperfine`, `zsh`, `fish`, `zsh-autosuggestions`, `zsh-syntax-highlighting`, `zoxide`,
  `fzf`. The user allowed bench-only packages in the flake. The Makefile targets `bench` and
  `bench-check` enter this shell instead of the default one (that Makefile edit is allowed).
- Reference configs in `bench/configs/`, with no private data:
  - `zshrc`: the interactive part of a usual heavy setup (the user's style): `compinit`,
    zsh-autosuggestions, zsh-syntax-highlighting, `zoxide init zsh`, the fzf key bindings, history
    options (`SHARE_HISTORY`, `HIST_IGNORE_DUPS`), a dozen aliases and functions;
  - `config.fish`: `zoxide init fish | source`, `fzf --fish | source`, the same aliases;
  - `config.lua` and `.pshrc` for psh: the same aliases and functions, history options, and what psh
    has of the rest now. Starship rows come with C7, for all three shells.
- Measure: start to the first drawn prompt, in a pseudo-terminal, for each shell (a small driver
  that starts the shell with a scratch `HOME` and `ZDOTDIR`/`XDG_CONFIG_HOME`, and stops the clock at a
  marker the prompt prints). Many runs, mean and sd. Only if a pty driver is not possible, use
  `shell -i -c exit` and say so in the table.
- `make bench` prints the table with the three shells; `bench/baseline.json` gains the psh value;
  `make bench-check` also fails when psh's mean is above the zsh mean (plus the noise rule of
  `bench.sh`).

## Your role: one worker on dev-02

One worker, in the `tdm` space `bench-shells` on dev-02, branch `bench-shells`. Start no other
agents. Commit and push the branch at each green step; never push `main`. `bd sync` (under zsh) at
start and end; append notes to psh-cvo.8 with `--append-notes` (never `--notes`); never close a task.
Write your report to `~/reports/build-bench-shells.md`, then stop. A question for the user goes in
this terminal. Other workers build on dev-02 at the same time: run the final bench when the load is
low (`uptime` under 8), and say the load in the report.

## Files to read

- AGENTS.md, spec/decisions/0017, `bench/bench.sh`, `bench/baseline.json`, the Makefile `bench`
  targets, `flake.nix` (dev shell), `crates/psh/tests/interactive.rs` (`start_to_the_first_prompt`)

## Constraints

- No Rust change unless the pty driver needs it; prefer a script.
- Scratch folders: remove them by a literal path (`rm -rf /home/omega24/tmp/x`), never by a variable.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, `.config/` or `.github/`.
- A check that fails twice: stop and ask the user in this terminal.

## Done when:

- `make bench` on dev-02 prints first-prompt rows for psh, zsh and fish with their configs, and
  `make bench-check` passes. The report gives the table and the load.
- `make quick` passes; `nix flake check` passes (the new dev shell builds). The branch is pushed.
