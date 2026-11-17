<h1 align="center">pumice</h1>

<p align="center">
  <b>A POSIX shell you can live in.</b><br>
  Runs your scripts unchanged. Speaks the bash and zsh you already type. Comes set up like fish.
</p>

<p align="center">
  <a href="docs/roadmap.md"><img alt="status: pre-alpha" src="https://img.shields.io/badge/status-pre--alpha-orange"></a>
  <a href="#license"><img alt="license: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue"></a>
  <a href="flake.nix"><img alt="built with Nix" src="https://img.shields.io/badge/built%20with-Nix-5277C3?logo=nixos&logoColor=white"></a>
</p>

> [!NOTE]
> **pumice is pre-alpha.** It runs simple scripts today: commands, pipelines, `&&` and `||`, subshells,
> groups, redirections and here documents. Variables, `if` and `for`, and most builtins come next, so it is
> not ready to be your shell yet. [Works today](#works-today) shows what runs now. The rest of this page is
> the v1 plan.

## Why pumice

Most shells make you pick. bash runs every script but feels like 1989. zsh is great once you've spent a
weekend on plugins. fish and nushell feel modern, but they don't run your `.sh` files. pumice wants all of
it in one binary:

|                                                   | bash | zsh | fish | nushell | **pumice** |
|---------------------------------------------------|:----:|:---:|:----:|:-------:|:----------:|
| Runs POSIX `sh` scripts unchanged                 |  ✓   |  ~¹ |  ✗   |   ✗     |   **✓**    |
| bash syntax: `[[ ]]`, arrays, `${v//a/b}`         |  ✓   |  ✓  |  ✗   |   ✗     |   **✓**    |
| zsh globs: `**/*.rs(.om[1,5])`                    |  ✗   |  ✓  |  ✗   |   ✗     |   **✓**    |
| Autosuggestions and highlighting, no plugins      |  ✗   |  ✗  |  ✓   |   ✓     |   **✓**    |
| Structured data and tables                        |  ✗   |  ✗  |  ✗   |   ✓     | **✓** `\|>` |
| SQL on CSV and JSON                               |  ✗   |  ✗  |  ✗   |   ✓     |   **✓**    |
| Config language                                   | sh   | sh  | fish |  nu     |  **Lua**   |
| Sandboxed profiles (Landlock, seccomp)            |  ✗   |  ✗  |  ✗   |   ✗     |   **✓**    |
| Agent mode: JSON errors, timeouts, limits         |  ✗   |  ✗  |  ✗   |   ✗     |   **✓**    |

<sub>¹ with `emulate sh`. pumice column: v1 plan.</sub>

## Works today

Real output from the current `main`:

```console
$ psh -c 'sort < names.txt | tr a-z A-Z > upper.txt && cat upper.txt'
A
B
C
$ psh -c 'grep -q zebra names.txt || echo "no zebra here"'
no zebra here
$ psh -c '{ echo out; echo err >&2; } 2>&1 | wc -l'
2
$ printf 'cat <<EOF\nhello from a here document\nEOF\n' | psh
hello from a here document
$ psh -c 'nosuchcmd'; echo $?
psh: line 1: nosuchcmd: not found
127
```

## Where it's going

This is the v1 plan. The examples show the output v1 will give.

**Your scripts and habits just work.** POSIX first, with bash and zsh on top:

```sh
for f in *.log; do gzip "$f"; done            # POSIX

branch=feat/lexer
[[ $branch =~ ^feat/ ]] && echo "feature branch"
# => feature branch

print -l **/*.rs(.om[1,3])                    # zsh: the 3 newest Rust files
# => crates/psh/src/exec.rs
# => crates/psh/src/sys.rs
# => crates/psh-syntax/src/word.rs
```

**`|` stays a pipe. `|>` gives you tables.** Data commands only exist after `|>`, so `sort` is still
`/usr/bin/sort` and no script breaks:

```sh
ps aux |> from ssv |> where cpu > 10 |> select pid command cpu |> sort-by cpu
# => ╭─────┬───────┬──────────┬──────╮
# => │   # │  pid  │ command  │ cpu  │
# => ├─────┼───────┼──────────┼──────┤
# => │   0 │  4121 │ cargo    │ 12.4 │
# => │   1 │  3310 │ firefox  │ 31.0 │
# => ╰─────┴───────┴──────────┴──────╯
```

**SQL is built in.** SQLite runs on any table, and it works from any other shell too:

```sh
psh -c 'open sales.csv |> sql "select region, sum(total) as total from it group by 1 order by 2 desc"'
# => ╭───┬────────┬─────────╮
# => │ # │ region │  total  │
# => ├───┼────────┼─────────┤
# => │ 0 │ EU     │ 48210.5 │
# => │ 1 │ US     │ 39004.0 │
# => ╰───┴────────┴─────────╯
```

Send the output to a file or a pipe and you get JSON lines instead: `... |> to csv | gzip > out.csv.gz`.

**A strict mode for agents and CI.** `--agent` skips every startup file, turns on `errexit`, `nounset` and
`pipefail`, and reports in JSON:

```sh
psh --agent --json-errors --timeout 60 -c 'cat missing.txt'
# stderr => {"type": "error", "kind": "status", "line": 1, "col": 1, "command": "cat missing.txt", "status": 1, "message": "..."}
```

**Locked-down shells for ssh and guests.** Restricted profiles are root-owned TOML files with an allowlist
and kernel sandboxing:

```toml
[profile.backup]
match = { user = ["backup"], ssh = true }
commands = [{ path = "/usr/bin/rsync", args = ["--server", "*"] }]
paths = { read = ["/srv/data"], write = [] }
layers = { landlock = "required", seccomp = "default", net = false }
```

## Status

| Milestone | What it brings | State |
|---|---|---|
| M1 POSIX core | Runs scripts | **parser and executor core done** (works today) · variables next |
| M2 Interactive base | A prompt, line editor, history, job control | planned |
| M3 Config and extension | Lua config, completions, plugins | planned |
| M4 Extensions | bash and zsh features | planned |
| M5 Agent and restricted | `--agent`, sandboxed profiles | planned |
| M6 IPC and data | `psh ctl`, `\|>` and SQL | planned |
| M7 Packaging | Releases, distro packages, man page | planned |

POSIX conformance today (`make posix`): own tests **35.9%**, smoosh **12.4%**, yash suite **2.3%**. These
numbers go up with every merge. The [roadmap](docs/roadmap.md) has the details, and the
[v1 checklist](docs/v1-checklist.md) lists every feature with the test that proves it.

## Install

There are no releases yet. Build it to try what works today.

**Nix** (flakes):

```sh
nix build github:0mega24/pumice              # ./result/bin/psh
nix build github:0mega24/pumice#psh-static-x86_64    # one static binary for any x86_64 Linux
```

**Cargo** (Rust 1.85 or newer):

```sh
git clone https://github.com/0mega24/pumice && cd pumice
cargo build --release                        # ./target/release/psh
```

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
  `--posix` turns them all off. Conformance is measured against the yash and smoosh suites, not claimed.
- **Batteries in, binaries out.** The editor, suggestions, highlighting and completions are built in.
  Plugins are plain Lua in git repos with a lock file. pumice never runs a binary from a plugin download.
- **Fast.** The first prompt in under 100 ms with your config, and a redraw in under 16 ms.
- **One static binary** for x86_64 and aarch64 Linux.

## Learn more

- [Design decisions](spec/decisions/): what was decided and why, one short file each.
- [Roadmap](docs/roadmap.md) and [v1 checklist](docs/v1-checklist.md).
- [Progress log](docs/progress.md) and [known issues](docs/known-issues.md).

## Contributing

```sh
nix develop
make check     # format, lints, tests, mutation tests: the merge check
make posix     # the POSIX suites against target/debug/psh
```

Read [AGENTS.md](AGENTS.md) first: it has the commands, the folder map and the rules that must not break.
Lints are strict, and tests are checked by mutation testing, not coverage. Open tasks: `bd ready`
([beads](https://github.com/steveyegge/beads)).

## License

MIT or Apache-2.0, at your option. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
