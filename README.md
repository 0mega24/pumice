# pumice

**A POSIX shell you can live in.** It runs your scripts unchanged, speaks the bash and zsh you already type, and comes set up
like fish. For people on Linux who want one shell for the prompt, for scripts and for agents. The program is called `psh`.

![Interactive psh: a marked typo, a history suggestion taken with Right, Tab completion of a folder, Ctrl-Z, jobs, fg, Ctrl-C and a Ctrl-R search](docs/demo/interactive.gif)

**Docs: [docs.omega24.dev/pumice](https://docs.omega24.dev/pumice/)**

## What it does

### Your scripts just run

A valid POSIX script gives the same result as in dash. Extensions never change that, and `--posix` turns them all off.
`make posix` measures it on every change:

| Suite | psh |
|---|---|
| [yash](https://github.com/magicant/yash) POSIX tests, no job control or `-i` | 4009/4009 (dash: about 96%) |
| yash POSIX tests with job control or `-i` | 7041/7041 |
| [smoosh](https://github.com/mgree/smoosh) tests that dash or yash pass | 158/158 |
| Own tests, by XCU section, recorded from dash | 609/609 |

![psh running a loop with arithmetic, parameter expansions, a function, an EXIT trap, a script from a pipe and a set -u error](docs/demo/works-today.gif)

### Your habits come along

bash arrays, `[[ ]]`, `${v//a/b}` and zsh globs with qualifiers work as you type them. The unmodified bash-completion 2.16
completes in the menu, and nvm, asdf, sdkman and the conda hook load as they are.

```sh
$ psh -c 'a=(one two three); [[ ${a[1]} == t* ]] && echo "${a[@]:1}"; v=banana; echo "${v//a/o}"'
two three
bonono
```

### Set up out of the box, in Lua when you want more

Syntax highlighting, history suggestions, Tab menus with descriptions, emacs and vi keys, job control and a history shared
between sessions need no plugin. Prompt, keys, hooks and plugins are Lua:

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

Plugins are git repos, pinned in a lock file. pumice never runs a binary from a plugin download.

### Data after `|>`

`|` stays a byte pipe, so `sort` is still `/usr/bin/sort` and no script breaks. After `|>` come tables, `where`, `select`, SQL on
any table, and data commands you write in Lua. A terminal shows a table; a pipe or a file gets JSON lines.

```sh
$ cat f.csv |> from csv |> sql "select sum(qty) total from it" | cat
{"total":10}
```

![psh with the data build: the ps rows through where and select into a table, sort still a plain pipe, a SQL group by on the same rows, psh --ctl setting a variable and reloading config.lua for a heavy-bordered table theme, and the table as markdown](docs/demo/data.gif)

### Safe for agents and servers

`--agent` reads no startup file, is strict, reports errors as JSON and has limits for time, output and memory. A restricted
profile is a root-owned list of what may run, read and connect, with Landlock, seccomp and namespaces underneath.

```sh
$ psh --agent -c 'false'
{"col":1,"command":"false","kind":"status","line":1,"message":"exit status 1","status":1,"type":"error"}
```

### Fast

On one machine, psh with starship, zoxide, fzf, five plugins and completion specs shows its first prompt after 10.6 ms, and zsh
with its usual extras after 119.2 ms. `make bench` measures it on yours.

## Install

pumice runs on Linux (x86_64, aarch64). To try it, with nothing changed on your system:

```sh
nix run github:0mega24/pumice#psh-full
```

Each [release](https://github.com/0mega24/pumice/releases) has a static tarball, deb and rpm:

```sh
sudo apt install ./pumice_*_amd64.deb     # Debian, Ubuntu
sudo dnf install ./pumice-*.x86_64.rpm    # Fedora
```

The packages install the program as `pumice` with a `psh` link, because the Perl Shell already uses `psh`.
[Install](https://docs.omega24.dev/pumice/install/) has the AUR recipes, the home-manager and NixOS modules, and how to make psh
your login shell.

## First use

```sh
psh --init-config    # writes a commented config.lua and ~/.pshrc, and never overwrites a file
psh
```

| File | What goes in it |
|---|---|
| `~/.profile` | Your POSIX login environment, unchanged |
| `~/.pshrc` | `export`, `alias`, functions and `PATH`, like `.zshrc` |
| `~/.config/pumice/config.lua` | Prompt, theme, keys, hooks, completions, plugins. Only for a prompt, never for a script |

## Status

v0.1.0 is the first release. Commands and the Lua API can still change; v1 comes after a one-week trial as a daily login shell.
psh runs the bash and zsh syntax that configs and scripts use most, not every option of those shells:
[what does not work](https://docs.omega24.dev/pumice/scripting/#what-does-not-work). The [roadmap](docs/roadmap.md) and the
[v1 checklist](docs/v1-checklist.md) say what is left.

## Docs

- [Getting started](https://docs.omega24.dev/pumice/getting-started/): the starter config, and which file does what
- [Features](https://docs.omega24.dev/pumice/features/): each one, most with a recording
- [Scripting](https://docs.omega24.dev/pumice/scripting/), [Data and SQL](https://docs.omega24.dev/pumice/data/) and the
  [Cookbook](https://docs.omega24.dev/pumice/cookbook/)
- [Agent mode](https://docs.omega24.dev/pumice/agent/) and
  [restricted profiles](https://docs.omega24.dev/pumice/restricted/)
- [The Lua API](https://docs.omega24.dev/pumice/config/lua/) and
  [the commands](https://docs.omega24.dev/pumice/reference/), also as `man psh`

## Build and contribute

```sh
git clone https://github.com/0mega24/pumice && cd pumice
cargo build --release -p psh --features data    # Rust 1.98 or newer; ./target/release/psh
```

pumice does not take pull requests; issues are welcome: [CONTRIBUTING.md](CONTRIBUTING.md). Report a vulnerability as
[SECURITY.md](SECURITY.md) says. In a fork, `nix develop` has the tools and `make check` is the merge gate;
[AGENTS.md](AGENTS.md) has the folder map and [spec/decisions](spec/decisions/) the reasons.

## License

MIT or Apache-2.0, at your option: [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE).
