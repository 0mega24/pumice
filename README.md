<p align="center">
  <img alt="pumice" src="docs/assets/banner.svg" width="360">
</p>

<p align="center">
  <b>A POSIX shell you can live in.</b><br>
  Runs your scripts unchanged. Speaks the bash and zsh you already type. Comes set up like fish.
</p>

<p align="center">
  <a href="docs/roadmap.md"><img alt="status: pre-alpha" src="https://img.shields.io/badge/status-pre--alpha-ca9561?style=flat-square&labelColor=141126"></a>
  <a href="#posix-conformance"><img alt="own POSIX tests: 35.9%" src="https://img.shields.io/badge/own%20POSIX%20tests-35.9%25-72bbdf?style=flat-square&labelColor=141126"></a>
  <a href="#license"><img alt="license: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-529cbe?style=flat-square&labelColor=141126"></a>
  <a href="flake.nix"><img alt="built with Nix" src="https://img.shields.io/badge/built%20with-Nix-68949d?style=flat-square&logo=nixos&logoColor=white&labelColor=141126"></a>
</p>

<p align="center">
  <a href="#why-pumice">Why pumice</a>
  &nbsp;&nbsp;|&nbsp;&nbsp;
  <a href="#works-today">Works today</a>
  &nbsp;&nbsp;|&nbsp;&nbsp;
  <a href="#where-its-going">Where it's going</a>
  &nbsp;&nbsp;|&nbsp;&nbsp;
  <a href="#install">Install</a>
  &nbsp;&nbsp;|&nbsp;&nbsp;
  <a href="#configure">Configure</a>
  &nbsp;&nbsp;|&nbsp;&nbsp;
  <a href="#contributing">Contributing</a>
</p>

> [!NOTE]
> **pumice is pre-alpha.** It runs simple scripts today: commands, pipelines, `&&` and `||`, subshells,
> groups, redirections and here documents. Variables, `if` and `for`, and most builtins come next, so it is
> not ready to be your shell yet.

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

The real `psh` from the current `main`, recorded in a terminal ([tape](docs/demo/works-today.tape)):

<p align="center">
  <img alt="psh running a pipeline with redirections, an OR list, a group, a here document and a missing command" src="docs/demo/works-today.gif" width="100%">
</p>

## Where it's going

The images in this section are mockups of the v1 output, rendered from
[docs/demo/mockups.py](docs/demo/mockups.py). psh does not print them yet.

### Comes set up like fish

Highlighting, autosuggestions from your history, and completions with descriptions are built in. There is
nothing to install and no plugin to configure.

<p align="center">
  <img alt="Mockup: a highlighted command line with a dim autosuggestion and a completion menu for git" src="docs/demo/mockup-interactive.png" width="100%">
</p>

### Your scripts and habits just work

POSIX first, with the bash and zsh syntax you already type on top.

<p align="center">
  <img alt="Mockup: a POSIX for loop, a bash [[ =~ ]] test and a zsh glob qualifier" src="docs/demo/mockup-habits.png" width="100%">
</p>

### `|` stays a pipe, `|>` gives you tables

Data commands only exist after `|>`, so `sort` is still `/usr/bin/sort` and no script breaks.

<p align="center">
  <img alt="Mockup: ps output parsed into a table, filtered by cpu" src="docs/demo/mockup-tables.png" width="100%">
</p>

### SQL is built in

SQLite runs on any table. Send the result to a file or a pipe and you get JSON lines or CSV instead:
`... |> to csv | gzip > out.csv.gz`.

<p align="center">
  <img alt="Mockup: a SQL group-by over a CSV file shown as a table" src="docs/demo/mockup-sql.png" width="100%">
</p>

### A strict mode for agents and CI

`--agent` skips every startup file, turns on `errexit`, `nounset` and `pipefail`, and reports errors as
JSON with the line, column and command.

<p align="center">
  <img alt="Mockup: psh --agent printing a JSON error for a failed cat" src="docs/demo/mockup-agent.png" width="100%">
</p>

### Locked-down shells for ssh and guests

Restricted profiles are root-owned TOML files: an allowlist of commands and paths, with Landlock and
seccomp underneath.

<p align="center">
  <img alt="Mockup: a restricted profile that allows only rsync --server on /srv/data" src="docs/demo/mockup-restricted.png" width="100%">
</p>

## Status

| Milestone | What it brings | State |
|---|---|---|
| M1 POSIX core | Runs scripts | ![in progress](https://img.shields.io/badge/in%20progress-parser%20and%20executor%20done-ca9561?style=flat-square&labelColor=141126) |
| M2 Interactive base | A prompt, line editor, history, job control | ![planned](https://img.shields.io/badge/planned-5589b1?style=flat-square) |
| M3 Config and extension | Lua config, completions, plugins | ![planned](https://img.shields.io/badge/planned-5589b1?style=flat-square) |
| M4 Extensions | bash and zsh features | ![planned](https://img.shields.io/badge/planned-5589b1?style=flat-square) |
| M5 Agent and restricted | `--agent`, sandboxed profiles | ![planned](https://img.shields.io/badge/planned-5589b1?style=flat-square) |
| M6 IPC and data | `psh ctl`, `\|>` and SQL | ![planned](https://img.shields.io/badge/planned-5589b1?style=flat-square) |
| M7 Packaging | Releases, distro packages, man page | ![planned](https://img.shields.io/badge/planned-5589b1?style=flat-square) |

### POSIX conformance

Measured with `make posix` on every merge, not claimed:

| Suite | Pass rate |
|---|---|
| Own tests, by XCU section | ![35.9%](https://img.shields.io/badge/35.9%25-72bbdf?style=flat-square) |
| smoosh | ![12.4%](https://img.shields.io/badge/12.4%25-87b3bc?style=flat-square) |
| yash | ![2.3%](https://img.shields.io/badge/2.3%25-929992?style=flat-square) |

The [roadmap](docs/roadmap.md) has the plan, and the [v1 checklist](docs/v1-checklist.md) lists every
feature with the test that proves it.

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
psh.editor { mode = "vi" }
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
make check     # format, lints, tests, mutation tests: the merge check
make posix     # the POSIX suites against target/debug/psh
```

Read [AGENTS.md](AGENTS.md) first: it has the commands, the folder map and the rules that must not break.
Lints are strict, and tests are checked by mutation testing, not coverage. Open tasks: `bd ready`
([beads](https://github.com/steveyegge/beads)). Background reading:
[design decisions](spec/decisions/), [roadmap](docs/roadmap.md), [progress log](docs/progress.md) and
[known issues](docs/known-issues.md).

## License

MIT or Apache-2.0, at your option. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
