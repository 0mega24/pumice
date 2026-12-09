# Completions and integrations corpus: research

Date: 2026-12-09. Goal: find the CLI tools and shell integrations that Linux users use, and choose the completion
specs and integrations that psh ships.

## Sources and limits

- Arch Linux pkgstats (share of systems that report the package): <https://pkgstats.archlinux.de/api/packages/NAME>.
  It measures the install base, not daily use.
- Lists: modern-unix (<https://github.com/ibraheemdev/modern-unix>, 28 tools), awesome-shell
  (<https://github.com/alebcay/awesome-shell>), awesome-cli-apps (<https://github.com/agarrharr/awesome-cli-apps>).
- 18 popular dotfiles repos (list below). A tool counts when the README, the file list or the package list names it.
- GitHub stars of each integration, from its repo page (rounded, December 2026).
- Reddit (r/unixporn, r/commandline, r/linux, r/archlinux): the fetches were refused, so this file has no Reddit
  counts. The dotfiles repos are the popular ones on GitHub, not a sample of r/unixporn posts.

## CLI tools, ranked

pkgstats: percent of Arch systems. Dots: count in the 18 dotfiles repos. Lists: MU = modern-unix, AS = awesome-shell.

| Rank | Tool | Category | pkgstats | Dots | Lists |
|---|---|---|---|---|---|
| 1 | pacman | packages | 99.99 | | |
| 2 | curl | network | 99.98 | | |
| 3 | gpg | security | 99.96 | | |
| 4 | systemctl, journalctl (systemd) | system | 99.92 | | |
| 5 | ssh | network | 99.05 | | |
| 6 | git | vcs | 95.17 | 7 | |
| 7 | make | build | 94.35 | | |
| 8 | ffmpeg | media | 92.64 | | |
| 9 | rsync | files | 87.46 | | |
| 10 | bluetoothctl (bluez) | hardware | 80.93 | | |
| 11 | rg (ripgrep) | search | 79.79 | 2 | MU, AS |
| 12 | nmcli (NetworkManager) | network | 79.40 | | |
| 13 | jq | data | 77.08 | | MU, AS |
| 14 | htop | monitor | 69.10 | 2 | AS |
| 15 | npm | node | 62.67 | | |
| 16 | pip | python | 61.80 | | |
| 17 | go | language | 58.81 | | |
| 18 | fzf | finder | 58.07 | 2 | MU, AS |
| 19 | flatpak | packages | 57.74 | | |
| 20 | yt-dlp | media | 56.32 | | |
| 21 | fd | files | 50.94 | 2 | MU, AS |
| 22 | tmux | terminal | 47.02 | 5 | AS |
| 23 | bat | files | 46.81 | 5 | MU, AS |
| 24 | yay | packages | 46.49 | | |
| 25 | btop | monitor | 46.25 | 2 | |
| 26 | docker | containers | 45.71 | 1 | |
| 27 | nvim | editor | 43.86 | 6 | |
| 28 | uv | python | 34.85 | 1 | |
| 29 | eza | files | 34.67 | 2 | MU |
| 30 | paru | packages | 31.93 | 2 | |
| 31 | rustup | rust | 27.84 | | |
| 32 | gh | vcs | 24.81 | | |
| 33 | pnpm | node | 22.21 | | |
| 34 | yarn | node | 20.78 | | |
| 35 | podman | containers | 19.56 | | |
| 36 | pass | security | 12.48 | | |
| 37 | just | build | 8.74 | | |
| 38 | kubectl | kubernetes | 8.14 | 0 (k9s 1) | |
| 39 | zellij | terminal | 7.66 | 2 | |
| 40 | helm | kubernetes | 4.66 | | |
| 41 | terraform | cloud | 4.04 | | |
| 42 | aws, gcloud | cloud | 3.13, 2.39 | | |

## Shell integrations, ranked by category

Stars from GitHub. "psh" says what psh has now.

| Integration | Category | Stars | Dots | Hooks it needs | psh |
|---|---|---|---|---|---|
| starship | prompt | 61.3k | 6 | prompt, command time | `psh.use` |
| powerlevel10k | prompt | 55.4k | | zsh only (zle) | not portable |
| oh-my-posh | prompt | 23.9k | | prompt, command time | none |
| spaceship, pure | prompt | 20.6k, 14.5k | | zsh only | not portable |
| atuin | history | 33.0k | 1 | pre/post exec, Ctrl-R | `psh.use` |
| mcfly | history | 7.8k | | pre/post exec, Ctrl-R | none |
| hstr, hishtory | history | 4.5k, 3.1k | | Ctrl-R | none |
| zoxide | jump | 41.1k | 2 | cd | `psh.use` |
| autojump, fasd, z.lua | jump | 17.0k, 5.9k, 3.1k | | cd | none (zoxide replaces them) |
| nvm | env | 96.3k | 0 | none (`nvm.sh` runs unmodified) | compat corpus |
| fzf | finder | 85.0k | 2 | Ctrl-T, Ctrl-R, Alt-C | `psh.use` |
| pyenv, rbenv | env | 45.2k, 16.8k | 0 | shims; `eval "$(pyenv init -)"` | not checked |
| mise | env | 36.9k | 4 | cd, prompt | `psh.use` |
| fnm | env | 27.6k | | cd | none |
| asdf, sdkman, conda | env | 25.6k, 6.9k, n/a | 1, 0, 0 | none (scripts run unmodified) | compat corpus |
| direnv | env | 15.6k | 1 | prompt | `psh.use` |
| skim, television | finder | 7.0k, 6.5k | | keys | none |
| yazi | files | 44.0k | | `cd` on exit (wrapper) | none |
| navi | cheats | 17.9k | | a key | none |
| thefuck, pay-respects | fix | 98.2k (no release since 2024), 0.8k | 0 | last command | none |
| Ghostty | terminal | 65.1k | 3 | OSC 133, OSC 7, cursor, ssh terminfo | `psh.use` |
| kitty, WezTerm, foot | terminal | 36.1k, 29.9k, 2.4k | 4, 3, 1 | OSC 133, OSC 7 | psh writes OSC 133 and OSC 7 itself |
| VS Code terminal | terminal | 195.6k | | OSC 633 (OSC 133 also works) | OSC 133 itself |
| zsh-autosuggestions, zsh-syntax-highlighting | editor | 36.3k, 23.1k | | zle | built into psh |
| carapace | completion | 2.0k | | completion | `psh.use` |
| pkgfile, nix-index | not found | n/a | | not-found handler | `psh.use('command-not-found')` |

## How a shipped spec and bash-completion interact

The code path: `assist.rs` `arguments` calls `lua::complete` first. `complete.lua` looks for a spec in this order: the
user's `psh.complete`, a plugin spec, the shipped spec (`SPECS` in `lua.rs`). Only when it finds no spec does
`compgen::menu` run the `complete` specs of bash, and with them the lazy loader of bash-completion (`complete -D`).

- A shipped spec always hides a bash-completion file for the same command, also a better one.
- psh does not load bash-completion by itself. A user who does not source it in `config.lua` gets only the shipped
  specs and file names.
- Coverage of bash-completion 2.16 (core files): ssh, make, man, kill, pkill, ip, rsync, curl, tar, tmux, gpg, jq,
  sudo, wget, htop. Fallback files (run the tool's own generator): docker, kubectl, helm, gh, npm, pnpm, cargo,
  rustup, just, uv, rg, nmcli, terraform. Tools that ship their own file: systemctl and journalctl (systemd), pacman,
  paru, yay, apt, dnf, flatpak, podman, pass, nix, git, zoxide, bat, eza, fd.
- No bash file anywhere: go, bluetoothctl, ffmpeg, nvim, zellij (only a static generator), sv (runit).

Rule for a shipped spec: it gives values that come from the system (units, packages, containers, scripts, hosts) with
descriptions, or it is for a tool with no bash file. A spec with flags only, for a tool that has a bash file, is not
shipped.

Two tool families give dynamic values with descriptions through the tool itself:

- cobra (`<cmd> __complete <words> <current>`): kubectl, helm, gh, docker, podman, hugo, minikube, kind, rclone,
  flux, golangci-lint. Output: `word<TAB>description` lines, then `:<directive>` (4: no files).
- nix (`NIX_GET_COMPLETIONS=<n> nix <words>`): the first line is `normal` or `filenames`, then `word<TAB>description`.

One bridge spec for each family gives the same values as the bash file, with descriptions, for all of its tools.

## Dotfiles repos examined

<https://github.com/end-4/dots-hyprland>, <https://github.com/JaKooLit/Hyprland-Dots>,
<https://github.com/mylinuxforwork/dotfiles>, <https://github.com/prasanthrangan/hyprdots>,
<https://github.com/M-ezami/dotfiles>, <https://github.com/mathiasbynens/dotfiles>,
<https://github.com/holman/dotfiles>, <https://github.com/thoughtbot/dotfiles>, <https://github.com/rxyhn/yoru>,
<https://github.com/JarrettAzar/dotfiles>, <https://github.com/davidosomething/dotfiles>,
<https://github.com/btkostner/dotfiles>, <https://github.com/fhemberger/dotfiles>,
<https://github.com/starbops/dotfiles>, <https://github.com/fluxxfield/dotfiles>, <https://github.com/theopn/dotfiles>,
<https://github.com/mjschwenne/dotfiles>, <https://github.com/nmasur/dotfiles>. Three (mylinuxforwork, prasanthrangan,
M-ezami) name almost no CLI tools.

Shell integration docs: <https://junegunn.github.io/fzf/shell-integration>, <https://direnv.net/docs/hook>,
<https://starship.rs/>, <https://sw.kovidgoyal.net/kitty/shell-integration/>,
<https://wezterm.org/shell-integration.html>, <https://ghostty.org/docs/features/shell-integration>,
<https://code.visualstudio.com/docs/terminal/shell-integration>.
