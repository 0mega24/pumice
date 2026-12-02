<p align="center">
  <img alt="pumice" src="docs/assets/banner.svg" width="360">
</p>

<p align="center">
  <b>A POSIX shell you can live in.</b><br>
  Runs your scripts unchanged. Speaks the bash and zsh you already type. Comes set up like fish.
</p>

<p align="center">
  <a href="docs/roadmap.md"><img alt="status: pre-alpha" src="https://img.shields.io/badge/status-pre--alpha-ca9561?style=flat-square&labelColor=141126"></a>
  <a href="#posix-conformance"><img alt="POSIX suites: 100%" src="https://img.shields.io/badge/POSIX%20suites-100%25-72bbdf?style=flat-square&labelColor=141126"></a>
  <a href="#license"><img alt="license: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-529cbe?style=flat-square&labelColor=141126"></a>
  <a href="flake.nix"><img alt="built with Nix" src="https://img.shields.io/badge/built%20with-Nix-68949d?style=flat-square&logo=nixos&logoColor=white&labelColor=141126"></a>
</p>

> [!NOTE]
> **pumice is pre-alpha.** `psh` runs POSIX scripts, and it is an interactive shell: a line editor with
> highlighting, autosuggestions, Tab completion, emacs and vi keys, a shared history and job control. It has a Lua
> config and plugins, runs your bash and zsh habits, and has a strict mode for agents and sandboxed profiles. Next:
> structured data with `|>` and SQL.

## Why pumice

Most shells make you pick. bash runs every script but feels like 1989. zsh is great once you've spent a
weekend on plugins. fish and nushell feel modern, but they don't run your `.sh` files. pumice wants all of
it in one binary.

|                                              | bash | zsh | fish | nushell | **pumice v1** |
|----------------------------------------------|:----:|:---:|:----:|:-------:|:-------------:|
| POSIX `sh` by default                        | <img src="docs/assets/yes.svg" alt="yes" width="18"> | <img src="docs/assets/no.svg" alt="no" width="18"> | <img src="docs/assets/no.svg" alt="no" width="18"> | <img src="docs/assets/no.svg" alt="no" width="18"> | <img src="docs/assets/yes.svg" alt="yes" width="18"> |
| bash syntax: `[[ ]]`, arrays, `${v//a/b}`    | <img src="docs/assets/yes.svg" alt="yes" width="18"> | <img src="docs/assets/yes.svg" alt="yes" width="18"> | <img src="docs/assets/no.svg" alt="no" width="18"> | <img src="docs/assets/no.svg" alt="no" width="18"> | <img src="docs/assets/yes.svg" alt="yes" width="18"> |
| zsh globs: `**/*.rs(.om[1,5])`               | <img src="docs/assets/no.svg" alt="no" width="18"> | <img src="docs/assets/yes.svg" alt="yes" width="18"> | <img src="docs/assets/no.svg" alt="no" width="18"> | <img src="docs/assets/no.svg" alt="no" width="18"> | <img src="docs/assets/yes.svg" alt="yes" width="18"> |
| Autosuggestions and highlighting, no plugins | <img src="docs/assets/no.svg" alt="no" width="18"> | <img src="docs/assets/no.svg" alt="no" width="18"> | <img src="docs/assets/yes.svg" alt="yes" width="18"> | <img src="docs/assets/yes.svg" alt="yes" width="18"> | <img src="docs/assets/yes.svg" alt="yes" width="18"> |
| Structured data and tables                   | <img src="docs/assets/no.svg" alt="no" width="18"> | <img src="docs/assets/no.svg" alt="no" width="18"> | <img src="docs/assets/no.svg" alt="no" width="18"> | <img src="docs/assets/yes.svg" alt="yes" width="18"> | <img src="docs/assets/yes.svg" alt="yes" width="18"> |
| SQL on CSV and JSON                          | <img src="docs/assets/no.svg" alt="no" width="18"> | <img src="docs/assets/no.svg" alt="no" width="18"> | <img src="docs/assets/no.svg" alt="no" width="18"> | <img src="docs/assets/yes.svg" alt="yes" width="18"> | <img src="docs/assets/yes.svg" alt="yes" width="18"> |
| Sandboxed profiles (Landlock, seccomp)       | <img src="docs/assets/no.svg" alt="no" width="18"> | <img src="docs/assets/no.svg" alt="no" width="18"> | <img src="docs/assets/no.svg" alt="no" width="18"> | <img src="docs/assets/no.svg" alt="no" width="18"> | <img src="docs/assets/yes.svg" alt="yes" width="18"> |
| Agent mode: JSON errors, timeouts, limits    | <img src="docs/assets/no.svg" alt="no" width="18"> | <img src="docs/assets/no.svg" alt="no" width="18"> | <img src="docs/assets/no.svg" alt="no" width="18"> | <img src="docs/assets/no.svg" alt="no" width="18"> | <img src="docs/assets/yes.svg" alt="yes" width="18"> |
| Config language                              | sh | sh | fish | nu | **Lua** |

## Works today

The real `psh` from `main`, recorded in a terminal ([tape](docs/demo/works-today.tape)):

<p align="center">
  <img alt="psh running a loop with arithmetic, parameter expansions, a function, an EXIT trap, a script from a pipe and a set -u error" src="docs/demo/works-today.gif" width="100%">
</p>

And as your shell ([tape](docs/demo/interactive.tape)): an unknown command is marked as you type, history
suggests the rest, Tab completes, Ctrl-Z and `fg` move jobs, Ctrl-R searches.

<p align="center">
  <img alt="Interactive psh: a marked typo, a history suggestion taken with Right, Tab completion of a folder, Ctrl-Z, jobs, fg, Ctrl-C and a Ctrl-R search" src="docs/demo/interactive.gif" width="100%">
</p>

And configured ([tape](docs/demo/configured.tape)): a `config.lua` with starship, zoxide, an abbreviation
and a completion spec. Flags show with their descriptions, `z` jumps, `gco` expands, and the git spec that
ships in psh lists the branches.

<p align="center">
  <img alt="Configured psh: a completion menu of flags with descriptions, a zoxide jump under a starship prompt, the gco abbreviation and a menu of git branches" src="docs/demo/configured.gif" width="100%">
</p>

And your habits ([tape](docs/demo/habits.tape)): bash arrays and `[[ =~ ]]`, a zsh glob with qualifiers,
and the unmodified bash-completion 2.16 in the menu. nvm, asdf, sdkman and the conda hook load as they are.

<p align="center">
  <img alt="psh running a bash array with a [[ =~ ]] test, a zsh recursive glob with qualifiers, and bash-completion completing ls --col and cd" src="docs/demo/habits.gif" width="100%">
</p>

And locked down ([tape](docs/demo/locked-down.tape)): `--agent` reads no startup file, is strict and reports
errors as JSON, and an interactive shell refuses `rm -rf /`. A restricted profile, a root-owned TOML
allowlist, says what may run, read and connect, with Landlock, seccomp and namespaces underneath.

<p align="center">
  <img alt="psh in agent mode printing JSON errors and status 124 after a timeout, the guard refusing rm -rf /, and a restricted profile that runs cat but refuses ls, a pipeline, a command substitution, a read of /etc/passwd and a network connect" src="docs/demo/locked-down.gif" width="100%">
</p>

**`|` stays a pipe, `|>` gives you tables.** Data commands exist only after `|>`, so `sort` is still `/usr/bin/sort` and no
script breaks. `ps aux` becomes a table, SQLite runs on any table, a named table theme comes from `config.lua`, and
`psh --ctl` changes the running shell from outside ([tape](docs/demo/data.tape)):

<p align="center">
  <img alt="psh with the data build: ps aux piped through from ssv, where, select and first into a table, sort still a plain pipe, a SQL group by on the same table, psh --ctl setting a variable and reloading config.lua for a heavy-bordered table theme, and the table as markdown" src="docs/demo/data.gif" width="100%">
</p>

## Status

| Milestone | What it brings | State |
|---|---|---|
| M1 POSIX core | Runs scripts | done |
| M2 Interactive base | A prompt, line editor, history, job control | done |
| M3 Config and extension | Lua config, completions, plugins | done |
| M4 Extensions | bash and zsh features | done |
| M5 Agent and restricted | `--agent`, sandboxed profiles | done |
| M6 IPC and data | `psh --ctl`, `\|>` and SQL | done |
| M7 Packaging | Releases, distro packages, man page | next |

### POSIX conformance

Measured with `make posix` on every change, not claimed:

| Suite | psh |
|---|---|
| [yash](https://github.com/magicant/yash) POSIX tests, no job control or `-i` | 4009/4009 (dash: about 96%) |
| yash POSIX tests with job control or `-i` | 7041/7041 |
| [smoosh](https://github.com/mgree/smoosh) tests that dash or yash pass | 158/158 |
| Own tests, by XCU section, recorded from dash | 593/593 |

The [roadmap](docs/roadmap.md) has the plan, and the
[v1 checklist](docs/v1-checklist.md) lists every feature with the test that proves it.

## Install

There are no releases yet. Build it to try what works today.

<details open>
<summary><b>Nix</b> (flakes)</summary>

```sh
nix build github:0mega24/pumice                     # ./result/bin/psh
nix build github:0mega24/pumice#psh-static-x86_64   # static, any x86_64 Linux
```

</details>

<details>
<summary><b>Cargo</b> (Rust 1.85 or newer)</summary>

```sh
git clone https://github.com/0mega24/pumice && cd pumice
cargo build --release                        # ./target/release/psh
```

</details>

Coming with v1: release tarballs, AUR, deb and rpm packages, and home-manager and NixOS modules. Distro
packages install the binary as `pumice` with a `psh` link, because the Perl Shell already uses `psh`.

## Configure

pumice reads three files, and scripts never read your interactive config:

| File | What goes in it |
|---|---|
| `~/.profile` | Your POSIX login environment. Unchanged. |
| `~/.pshrc` | `export`, `alias`, functions and `PATH`, like `.zshrc`. |
| `~/.config/pumice/config.lua` | Prompt, theme, keys, hooks, completions, plugins. Interactive only. |

```lua
-- ~/.config/pumice/config.lua
psh.use("starship")
psh.use("zoxide")
psh.editor("vi")
psh.abbr("gco", "git checkout")
psh.hook("cd", function(dir) psh.run("ls") end)
```

## Principles

- **POSIX first.** A valid POSIX script gives the same result as in dash. Extensions never change that, and
  `--posix` turns them all off.
- **Batteries in, binaries out.** The editor, suggestions, highlighting and completions are built in.
  Plugins are plain Lua in git repos with a lock file. pumice never runs a binary from a plugin download.
- **Fast.** The first prompt in under 100 ms with your config, and a redraw in under 16 ms.
- **One static binary** for x86_64 and aarch64 Linux.

## Contributing

```sh
nix develop
make check     # format, lints, tests, mutation tests: the merge gate
make posix     # the POSIX suites against target/debug/psh
```

Read [AGENTS.md](AGENTS.md) first: it has the commands, the folder map and the rules that must not break.
Lints are strict. Each test has a reason, and the critical modules are checked by mutation testing. Open tasks: `bd ready`
([beads](https://github.com/steveyegge/beads)). Background reading:
[design decisions](spec/decisions/), [roadmap](docs/roadmap.md), [progress log](docs/progress.md) and
[known issues](docs/known-issues.md).

## License

MIT or Apache-2.0, at your option. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
