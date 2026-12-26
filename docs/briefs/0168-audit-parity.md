# 0168: parity with bash, zsh, fish and nushell (audit-parity)

## Goal

A ranked list of what a daily user of bash, zsh, fish or nushell misses or finds broken in psh, and what real scripts
fail. A report, no fixes.

## Part 1: interactive

Compare with the other shells, in a pty (`crates/psh/tests/interactive.rs` has the harness; or `tmux` on the VM):
line editor (emacs and vi keys, multi-line edit, undo, kill ring, word motion), history (search, per-directory,
dedup, timestamps), completion (files, commands, options from `--help`/man pages, git, ssh hosts, menus,
fuzzy), autosuggestions, syntax highlighting, abbreviations, right prompt, transient prompt, OSC 7/133/633, bracketed
paste, the kitty keyboard protocol, job control (`fg`, `bg`, `disown`, Ctrl-Z of a pipeline), `cd` history and
`pushd`, `zoxide`/`direnv`/`starship`/`fzf`/`atuin` hooks, terminal resize, a slow prompt (async git). Read
`docs/v1-checklist.md` and `docs/demo/mockups.py` first: those are the plan.

## Part 2: scripts

- `make posix`: the pass rate of each suite (yash, smoosh, own) and the top failure groups.
- Run real scripts with psh as `sh`/`bash` and compare against bash: `rustup-init.sh`, `install.sh` of Homebrew
  (dry), `nvm.sh`, `bash-completion`'s main script, `neofetch`, an Arch `makepkg` on a small PKGBUILD,
  `git`'s `t/` test library (a few tests), `autoconf` `configure` of a small project, `oh-my-zsh`'s `lib/*.zsh` in
  zsh mode. `make compat` covers nvm, asdf, sdkman, conda: extend the list in the report, do not change it.

## Constraints

- Read only: no commits. Scratch under `~/scratch/audit-parity/`. Downloaded scripts go in their own folder and are
  never run outside a capped scope (`systemd-run --user --scope -q -p AllowedCPUs=28-31 -p CPUQuota=400%`).
- Use `PSH_POSIX_SUITES=own make posix` while you work; the full run once.

## Report

`~/reports/audit-parity.md`: a table ranked by how many users it hits (feature, which shells have it, psh today,
size of the fix), the POSIX numbers, the script results, and each gap phrased as a bd issue title.

## Your role

One worker on dev-02, topic `audit-parity`. The rules for every worker: [`_worker.md`](_worker.md), except: no
commits, no gate.
