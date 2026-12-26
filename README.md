<p align="center">
  <img alt="pumice" src="docs/assets/banner.svg" width="360">
</p>

<p align="center">
  <b>A POSIX shell you can live in.</b><br>
  Runs your scripts unchanged. Speaks the bash and zsh you already type. Comes set up like fish.
</p>

<p align="center">
  <a href="docs/roadmap.md"><img alt="status: pre-alpha" src="https://img.shields.io/badge/status-pre--alpha-ca9561?style=flat-square&labelColor=141126"></a>
  <a href="#your-scripts-just-run"><img alt="POSIX suites: 100%" src="https://img.shields.io/badge/POSIX%20suites-100%25-72bbdf?style=flat-square&labelColor=141126"></a>
  <a href="#license"><img alt="license: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-529cbe?style=flat-square&labelColor=141126"></a>
  <a href="flake.nix"><img alt="built with Nix" src="https://img.shields.io/badge/built%20with-Nix-68949d?style=flat-square&logo=nixos&logoColor=white&labelColor=141126"></a>
</p>

<p align="center">
  <img alt="Interactive psh: a marked typo, a history suggestion taken with Right, Tab completion of a folder, Ctrl-Z, jobs, fg, Ctrl-C and a Ctrl-R search" src="docs/demo/interactive.gif" width="100%">
</p>

## Highlights

### Your scripts just run

A valid POSIX script gives the same result as in dash. Extensions never change that, and `--posix` turns them all off.

```sh
$ psh -c 'x=foobar; echo "${x#foo} ${x%bar} $((6*7))"'
bar foo 42
```

Measured with `make posix` on every change, not claimed:

| Suite | psh |
|---|---|
| [yash](https://github.com/magicant/yash) POSIX tests, no job control or `-i` | 4009/4009 (dash: about 96%) |
| yash POSIX tests with job control or `-i` | 7041/7041 |
| [smoosh](https://github.com/mgree/smoosh) tests that dash or yash pass | 158/158 |
| Own tests, by XCU section, recorded from dash | 609/609 |

<p align="center">
  <img alt="psh running a loop with arithmetic, parameter expansions, a function, an EXIT trap, a script from a pipe and a set -u error" src="docs/demo/works-today.gif" width="100%">
</p>

### Your habits come along

bash arrays, `[[ ]]`, `${v//a/b}` and zsh globs with qualifiers work as you type them. The unmodified bash-completion 2.16
completes in the menu, and nvm, asdf, sdkman and the conda hook load as they are.

```sh
$ psh -c 'a=(one two three); [[ ${a[1]} == t* ]] && echo "${a[@]:1}"; v=banana; echo "${v//a/o}"'
two three
bonono
```

```sh
ls **/*.rs(.om[1,5])     # the five newest regular files
```

<p align="center">
  <img alt="psh running a bash array with a [[ =~ ]] test, a zsh recursive glob with qualifiers, and bash-completion completing ls --col and cd" src="docs/demo/habits.gif" width="100%">
</p>

### Set up out of the box

Syntax highlighting, history autosuggestions, Tab menus with descriptions, emacs and vi keys, job control and a history
shared between sessions. No plugin to install. Completions: native specs for git, cargo, make and ssh, and the
unmodified bash-completion and carapace for the rest (native specs to fish's level come after v0.1.0).

<p align="center">
  <img alt="Configured psh: a completion menu of flags with descriptions, a zoxide jump under a starship prompt, the gco abbreviation and a menu of git branches" src="docs/demo/configured.gif" width="100%">
</p>

### Config in Lua

```lua
-- ~/.config/pumice/config.lua
psh.use("starship")
psh.use("zoxide")
psh.editor { mode = "vi" }
psh.abbr("gco", "git checkout")
psh.hook("cd", function(dir) psh.run("ls") end)
psh.plugin("github.com/owner/repo", { tag = "v1.2" })
psh.table.theme("dusk", { border = "heavy" })
psh.table { theme = "dusk" }
```

Plugins are plain Lua in git repos, pinned in a lock file. pumice never runs a binary from a plugin download, and plugins
load only in the interactive shell.

### Data when you want it

`|` stays a byte pipe, so `sort` is still `/usr/bin/sort` and no script breaks. Data commands exist only after `|>`:
tables, `where`, `select`, `sql` (SQLite on any table), `to md`, and data commands you write in Lua. This needs the `-full`
build.

```sh
$ cat f.csv |> from csv |> to md
| name  | qty |
|-------|----:|
| apple |   3 |
| pear  |   5 |
| fig   |   2 |
$ cat f.csv |> from csv |> sql "select sum(qty) total from it" | cat
{"total":10}
```

In a terminal the result is a table (see the recording below); into a pipe or a file it is JSON lines. `psh --ctl` changes the running shell from outside.

<p align="center">
  <img alt="psh with the data build: the ps rows through where and select into a table, sort still a plain pipe, a SQL group by on the same rows, psh --ctl setting a variable and reloading config.lua for a heavy-bordered table theme, and the table as markdown" src="docs/demo/data.gif" width="100%">
</p>

### Safe for agents and servers

`--agent` reads no startup file, is strict, and reports errors as JSON. It has `--timeout`, `--cmd-timeout`,
`--max-output` and `--rlimit`.

```sh
$ psh --agent -c 'false'
{"col":1,"command":"false","kind":"status","line":1,"message":"exit status 1","status":1,"type":"error"}
$ psh --agent --timeout 1 -c 'sleep 5'; echo $?
{"col":0,"command":"","kind":"timeout","line":0,"message":"timeout","status":124,"type":"error"}
124
```

A restricted profile is a root-owned TOML allowlist of what may run, read and connect, with Landlock, seccomp and
namespaces underneath. User files, Lua and plugins never change it.

<p align="center">
  <img alt="psh in agent mode printing JSON errors and status 124 after a timeout, the guard refusing rm -rf /, and a restricted profile that runs cat but refuses ls, a pipeline, a command substitution, a read of /etc/passwd and a network connect" src="docs/demo/locked-down.gif" width="100%">
</p>

### Fast

The first prompt with a plugin-heavy config (starship, zoxide, fzf, five plugins, 30 abbreviations, 20 completions) takes
about 4 ms for psh and about 124 ms for zsh. `make bench` measures it against dash, bash, zsh and fish, and
`make bench-check` fails the build on a regression.

## Install

There is no release yet. Build it to try it.

pumice runs on Linux only (x86_64, aarch64).

**Nix** (flakes):

```sh
nix run github:0mega24/pumice#psh-full               # with |> and SQL
nix build github:0mega24/pumice                      # ./result/bin/psh, without data
nix build github:0mega24/pumice#psh-static-x86_64    # static, any x86_64 Linux
```

**home-manager** and **NixOS** (`pumice.homeManagerModules.default`, `pumice.nixosModules.default`):

```nix
programs.pumice = {
  enable = true;
  configLua = ''psh.editor { mode = "vi" }'';
  pshrc = "alias ll='ls -l'";
  plugins.mine = ./plugins/mine;       # home-manager: a folder with a plugin.lua
};
```

```nix
programs.pumice = {                    # NixOS: psh in /etc/shells, root-owned profiles
  enable = true;
  restricted.profiles.backup = {
    match.user = [ "backup" ];
    commands = [ { path = "/run/current-system/sw/bin/rsync"; args = [ "*" ]; } ];
  };
};
users.users.me.shell = config.programs.pumice.package;
```

**Cargo** (Rust 1.98 or newer):

```sh
git clone https://github.com/0mega24/pumice && cd pumice
cargo build --release -p psh --features data    # ./target/release/psh
```

With the first release: tarballs, the AUR (`pumice-bin` and `pumice`), deb and rpm (`make release` builds them).
Distro packages install the binary as `pumice` with a `psh` link, because the Perl Shell already uses `psh`.

To make it your login shell, add its path to `/etc/shells`, then run `chsh -s /path/to/psh`.

## Quick start

pumice reads three files, and scripts never read your interactive config:

| File | What goes in it |
|---|---|
| `~/.profile` | Your POSIX login environment. Unchanged. A login shell reads `/etc/profile` before it. |
| `~/.pshrc` | `export`, `alias`, functions and `PATH`, like `.zshrc`. |
| `~/.config/pumice/config.lua` | Prompt, theme, keys, hooks, completions, plugins. Interactive only. |

No config yet? `psh --init-config` writes a commented starter `config.lua` and `~/.pshrc`, and never overwrites a file.
More examples (integrations, a restricted profile, a plugin) are in `share/pumice/examples/` of the package.

## Documentation

The docs are at [docs.omega24.dev/pumice](https://docs.omega24.dev/pumice/):
[getting started](https://docs.omega24.dev/pumice/getting-started/),
[every feature in a recording](https://docs.omega24.dev/pumice/features/),
[the Lua API](https://docs.omega24.dev/pumice/config/lua/) and
[the commands](https://docs.omega24.dev/pumice/reference/). They are the Markdown files in `docs/`, in the order of
`docs/site.json`.

Also: `man psh`, the [design decisions](spec/decisions/), the [roadmap](docs/roadmap.md) and the
[v1 checklist](docs/v1-checklist.md), which lists every feature with the test that proves it.

## Status

| Milestone | What it brings | State |
|---|---|---|
| M1 POSIX core | Runs scripts | done |
| M2 Interactive base | A prompt, line editor, history, job control | done |
| M3 Config and extension | Lua config, completions, plugins | done |
| M4 Extensions | bash and zsh features | done |
| M5 Agent and restricted | `--agent`, sandboxed profiles | done |
| M6 IPC and data | `psh --ctl`, `\|>` and SQL | done |
| M7 Packaging | Releases, distro packages, man page | in progress |

v1 comes after a one-week daily-driver trial.

## Contributing

pumice does not take pull requests; issues are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md), and
[SECURITY.md](SECURITY.md) to report a vulnerability. To build and test a fork:

```sh
nix develop
make check     # format, lints, tests, mutation tests: the merge gate
```

[AGENTS.md](AGENTS.md) has the commands, the folder map and the rules that must not break. See also the
[progress log](docs/progress.md) and [known issues](docs/known-issues.md).

## License

MIT or Apache-2.0, at your option. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
