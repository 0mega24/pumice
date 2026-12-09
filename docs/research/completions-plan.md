# Completions and integrations corpus: plan

Research and ranking: `docs/research/completions-corpus.md`. It also records how a shipped spec and bash-completion
interact (a shipped spec always hides a bash file) and the rule that a shipped spec must earn its place.

## Batches

Six batches, one topic each, one brief and one worker each, one PR each. Budget: about 250 net lines each (source,
tests and docs).

| Brief | Topic | Content | Why it earns its place | Depends on |
|---|---|---|---|---|
| 0144 | bridges | `cobra.lua` for kubectl, helm, gh, docker, podman; `nix.lua`. Engine: a spec chunk gets its command name; an `args` function can stop file names | The tool's own dynamic values (pods, PRs, containers, flake outputs) with descriptions, through its own protocol. Same values as the bash file, plus descriptions, for six tools from two files | none |
| 0145 | system | systemctl, journalctl, sv (runit), nmcli, bluetoothctl | Units, services, connections and devices with descriptions; sv and bluetoothctl have no bash file | none |
| 0146 | packages | pacman, paru, yay, apt, flatpak | Installed and repo packages, installed apps | none |
| 0147 | project runners | npm, pnpm, yarn, bun (one file), just, go, rustup | Scripts of `package.json`, recipes, toolchains and targets; go has no bash file | 0144 (command name in the chunk) |
| 0148 | pickers | `psh.use`: mcfly, television, navi, yazi, broot | Key bindings and cd-on-exit wrappers that need hooks psh has; their init scripts are for zsh, bash or fish | none |
| 0149 | prompt and env | `psh.use`: oh-my-posh, fnm | Second prompt engine after starship; fnm switches Node on `cd` | none |

Order: 0144, 0145, 0146, 0148 and 0149 start at once (5 workers). 0147 starts when 0144 is merged. Only one PR is in
CI at a time; the next one opens after the one before is green. All batches add entries to `SPECS` or
`INTEGRATIONS` in `crates/psh/src/lua.rs` and to the same book lines: the array length lines conflict. The
sub-orchestrator rebases and solves those conflicts before each PR.

## Not planned, and why

- Flags only, with a bash file that covers them: rg, fd, bat, eza, curl, rsync, tar, jq, yt-dlp, uv, cargo subcommands
  past the current spec.
- tmux, man, kill, pkill, gpg, ssh-agent: bash-completion core gives dynamic values; a shipped spec only adds the
  risk of hiding it.
- ffmpeg: no bash file, but the values are codecs and filters from slow probes; low value per line.
- dnf: its own bash file is dynamic and good; `dnf repoquery` is slow.
- zellij, pass: small gain (sessions, password names) for the line cost; candidates for a later batch.
- pyenv, rbenv, conda, nvm, asdf, sdkman: their init scripts are shell code that psh runs. nvm, asdf, sdkman and conda
  are in the compat corpus. pyenv and rbenv are not checked; a compat case needs them in the dev shell (ask first).
- powerlevel10k, pure, spaceship, zsh-autosuggestions, zsh-syntax-highlighting: zsh only, or built into psh.
- kitty, WezTerm, foot, VS Code: psh writes OSC 133 and OSC 7 itself. VS Code's OSC 633 is a candidate for later.
- thefuck: no release since 2024. pay-respects: 0.8k stars.

## Tests

One row for each batch in the existing table (`COMPLETION_ROWS` or `INTEGRATION_ROWS` in
`crates/psh/tests/interactive.rs`), with one `(keys, screen)` pair for each spec file or integration. Fake programs
on `PATH` print fixed output, as the rows of starship, zoxide and carapace do. No real tool runs in a test.

## bd

One task for each batch under the epic psh-64x (psh-64x.1 to .6, in brief order). They close before the trial.

## Worker rules (every brief points here)

One worker, Claude Haiku, in the `tdm` space `<topic>` on the build VM, branch `<topic>`. Start no other agents.

- Never ask questions. A blocker goes in the report under "Blocked", then stop.
- Commit at each green step and push the branch (`git push -u origin <topic>`). Never push `main`.
- A fix to an earlier commit of the branch is `git commit --fixup=<sha>`. Before the report:
  `GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash origin/main`, then `git push --force-with-lease`.
  Never merge main into the branch.
- Commit messages: `type(scope): subject`, lowercase. Each commit ends with the line
  that the start prompt gives (a `Claude-Session:` line). No other trailer.
- Do not run `bd sync` and do not write to bd.
- Make file edits with the Edit or Write tool, not shell heredocs.
- Run long checks as `cmd > log 2>&1; echo "done rc=$?" >> log` and wait for that line. Run tests that start psh
  in a pty through the `sigclear setsid -w` wrapper that the start prompt names.
- No new crate, no flake input, no `.github/` change, no lock file change. Do not edit AGENTS.md,
  docs/progress.md or docs/roadmap.md.
- Lean rules of AGENTS.md: search before you write (`rg`), table tests through the existing helpers, delete what
  your change makes dead, stay in the budget (over it: write why in the report and stop).
- Comments say why, never history (decision 0007; `make comments`). Docs in ASD-STE100 style.
- No private names in committed text: no host names, home paths or session links (only the trailer above).
- A spec reads files as text and runs only the tool it completes, with fixed arguments and no shell text from the
  line the user types (quote every word with the `quote` pattern of `zoxide.lua`, or pass an argv table).
- A slow tool must not hang Tab: every program a spec runs gets arguments that keep it local and fast (no network,
  no refresh of a package database).
- Update the book: the list of shipped specs in `docs/book/src/interactive.md` and, for integrations, the names
  in `docs/book/src/config/lua.md` (`psh.use`). Add the names to the Proof cell of the M3 row of
  `docs/v1-checklist.md` ("Completion specs ..." or "Integrations ...").
- Red first: write the test row, run it, see it fail because the spec or integration does not exist yet.
- Before the report, on the build VM: `flock -o /tmp/pumice-check.lock make check MUTANTS_JOBS=8 && nix build .#psh`.
  A check that fails twice: stop and report.
- Report: `~/reports/build-<topic>.md` with the red and green test output, the gate command and result, net source,
  test and docs lines (`git diff --stat origin/main`), and "Blocked" if any. Then stop.
