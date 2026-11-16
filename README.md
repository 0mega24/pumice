# pumice

[![status: pre-alpha](https://img.shields.io/badge/status-pre--alpha-orange)](docs/roadmap.md)
[![license: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)
[![built with Nix](https://img.shields.io/badge/built%20with-Nix-5277C3?logo=nixos&logoColor=white)](flake.nix)

**A POSIX shell for every day.**

pumice (`psh`) runs your POSIX scripts unchanged, speaks the bash and zsh you already type, and gives you
fish-style autosuggestions, highlighting and completions out of the box. You configure it in Lua.

## Table of contents

- [Status](#status)
- [A first look](#a-first-look)
- [Installation](#installation)
- [Configuration](#configuration)
- [Philosophy](#philosophy)
- [Goals](#goals)
- [Documentation](#documentation)
- [Contributing](#contributing)
- [License](#license)

## Status

pumice is in early development. **It can not run commands yet**, so do not use it as your shell.

The design is complete and is written down as [decision records](spec/decisions/). The work is now at
milestone M1, the POSIX core: the POSIX test harness is done and the parser is close to done. The
[roadmap](docs/roadmap.md) shows the milestones, and the [v1 checklist](docs/v1-checklist.md) lists each
feature with the test that proves it.

## A first look

This is how v1 will look. None of it works yet.

Your POSIX scripts and your bash habits run as they are:

```sh
for f in *.log; do gzip "$f"; done        # POSIX
[[ $branch =~ ^feat/ ]] && echo feature   # bash
print -l **/*.rs(.om[1,5])                # zsh: the 5 newest Rust files
```

`|` is always a byte pipe. Structured data goes through `|>`, and SQL is built in:

```sh
ps aux |> from ssv |> where cpu > 10 |> sort-by mem
open sales.csv |> sql "select region, sum(total) from it group by 1"
```

Agents get a strict mode with machine-readable errors and limits:

```sh
psh --agent --json-errors --timeout 60 -c 'make test'
```

## Installation

There are no releases yet. Build from source with [Nix](https://nixos.org) (flakes on):

```sh
git clone https://github.com/0mega24/pumice
cd pumice
nix build                        # ./result/bin/psh
nix build .#psh-static-x86_64    # one static binary for any x86_64 Linux
nix build .#psh-static-aarch64   # one static binary for any aarch64 Linux
```

v1 adds release tarballs, AUR, deb and rpm packages, and home-manager and NixOS modules
([0018](spec/decisions/0018-packaging-and-ci.md)). Distro packages install the binary as `pumice` with a
`psh` link, because the Perl Shell also uses the name `psh`.

## Configuration

pumice reads three files ([0003](spec/decisions/0003-startup-files.md)):

| File | What goes in it |
|---|---|
| `~/.profile` | The POSIX login environment. |
| `~/.config/pumice/config.lua` | Prompt, theme, keybinds, hooks, completions and plugins. Interactive only. |
| `~/.pshrc` | `export`, `alias`, functions and `PATH`, like `.zshrc`. |

Put what scripts need at the top of `.pshrc`, then stop for non-interactive shells:

```sh
export PATH="$HOME/.local/bin:$PATH"
[[ $- == *i* ]] || return
alias ll='ls -l'
```

A small `config.lua` ([0010](spec/decisions/0010-lua-api.md)):

```lua
psh.use("starship")
psh.use("zoxide")
psh.editor { mode = "vi" }
psh.abbr("gco", "git checkout")
psh.hook("cd", function(dir) psh.run("ls") end)
```

## Philosophy

**POSIX first.** A valid POSIX script gives the same result in pumice as in dash. Bash and zsh features are
added on top and never change POSIX behavior. `--posix` turns them off. Conformance is measured, not
claimed: the yash and smoosh test suites plus our own tests for each section of POSIX XCU chapter 2
([0008](spec/decisions/0008-language-compatibility.md), [0020](spec/decisions/0020-posix-test-harness.md)).

**`|` stays a pipe.** nushell-style tables are useful, but they must not break scripts. Data commands live
behind `|>`, so `sort` is still `/usr/bin/sort` ([0004](spec/decisions/0004-structured-data-pipeline.md)).

**One binary, clear modes.** The mode decides what the shell reads and allows
([0002](spec/decisions/0002-runtime-modes.md)):

| Mode | Started by | What it does |
|---|---|---|
| Interactive | a terminal | Line editor, `config.lua`, plugins, job control. |
| Script | `-c`, a file, a pipe | POSIX defaults. Never reads `config.lua`. |
| Agent | `--agent` | No startup files, strict options, JSON errors and trace, timeouts and limits ([0012](spec/decisions/0012-agent-mode.md)). |
| Restricted | `--profile NAME` | Root-owned allowlists with Landlock, seccomp and namespaces ([0013](spec/decisions/0013-restricted-profiles.md)). |

**Batteries in, binaries out.** The line editor, autosuggestions, highlighting, history and completions are
built in. Plugins are git repos of Lua with a lock file, and pumice never runs a binary from a plugin
download ([0015](spec/decisions/0015-plugins.md)).

## Goals

- Pass 100% of the POSIX suite set, then run nvm, bash-completion, asdf, sdkman and conda unchanged
  ([0019](spec/decisions/0019-v1-definition-of-done.md)).
- The first prompt in under 100 ms with your config; a redraw in under 16 ms
  ([0017](spec/decisions/0017-performance.md)).
- Modern terminals: kitty keyboard protocol, OSC 133 and OSC 7, transient prompt, async prompt segments
  ([0009](spec/decisions/0009-line-editor-and-terminal.md)).
- Work with the tools you have: starship, zoxide, fzf, direnv and atuin
  ([0016](spec/decisions/0016-integrations.md)).
- Static musl binaries for x86_64 and aarch64 Linux.

## Documentation

| Document | Content |
|---|---|
| [docs/roadmap.md](docs/roadmap.md) | Milestones M1 to M7 and the exit check of each. |
| [docs/v1-checklist.md](docs/v1-checklist.md) | Every v1 feature and the test that proves it. |
| [spec/decisions/](spec/decisions/) | Decision records: what was decided and why (0001 to 0021). |
| [docs/progress.md](docs/progress.md) | A dated log of the work. |
| [docs/known-issues.md](docs/known-issues.md) | Open problems and gotchas. |
| [AGENTS.md](AGENTS.md) | Rules for this repo, for people and coding agents. |

## Contributing

Enter the dev shell and run the merge check. There is no CI; every check runs locally
([0018](spec/decisions/0018-packaging-and-ci.md)).

```sh
nix develop
make check     # format, comments, clippy, tests, unused crates, typos, licenses, mutation tests
make posix     # the POSIX suites against target/debug/psh
```

- Read [AGENTS.md](AGENTS.md) first. It lists the commands, the folder map and the contracts that must not
  break.
- Lints are strict and tests are checked with mutation testing, not coverage
  ([0006](spec/decisions/0006-lint-and-test-quality.md)). `make check` has a time budget; a slow check is
  a bug.
- A change to POSIX behavior, startup files, the restricted policy or the agent JSON needs a decision record
  first.
- Open tasks are tracked with [beads](https://github.com/steveyegge/beads): `bd ready`.

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
