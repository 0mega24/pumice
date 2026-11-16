# pumice

pumice is a POSIX shell written in Rust, made to be a daily login shell. The binary is `psh`.

It runs POSIX scripts as dash does, adds the bash and zsh features that people use every day, and has its own
line editor with fish-style autosuggestions, highlighting and completions. You configure it in Lua. It also
has a strict mode for LLM agents and a locked-down mode for ssh forced commands and sandboxes.

> **Status: early development. Do not use it as your shell yet.**
> The design is complete ([spec/decisions/](spec/decisions/)). The code is at milestone M1, the POSIX core.
> The POSIX test harness works. The parser is being built. `psh` does not run commands yet.

## Why another shell

| You want | zsh / bash | fish / nushell | pumice |
|---|---|---|---|
| Run any POSIX script without change | yes | no | yes |
| Common bash and zsh syntax (`[[ ]]`, arrays, `**`, glob qualifiers) | partly | no | yes |
| Autosuggestions, highlighting, rich completions with no plugins | plugins | yes | yes |
| A real config language | shell script | own language | Lua |
| Structured data and SQL, without a change to `\|` | no | changes `\|` | yes, with `\|>` |
| A strict, machine-readable mode for agents | no | no | `--agent` |
| A restricted shell with Landlock, seccomp and namespaces | `rbash` | no | `--profile` |
| One static binary for any Linux distro | distro builds | distro builds | yes (musl) |

## What v1 has

All of this is planned for v1 ([0019](spec/decisions/0019-v1-definition-of-done.md)). Each feature has a
line and a proof test in the [v1 checklist](docs/v1-checklist.md).

- **POSIX first.** All of POSIX.1-2024 XCU chapter 2 and the chapter 3 builtins, measured by the yash and
  smoosh suites and our own tests. Then common bash (L2) and a set of zsh (L3) features. `--posix` turns
  the extensions off. See [0008](spec/decisions/0008-language-compatibility.md).
- **Own line editor.** emacs and vi keymaps, multi-line editing, the kitty keyboard protocol, OSC 133 and
  OSC 7, a transient prompt and async prompt segments. See [0009](spec/decisions/0009-line-editor-and-terminal.md).
- **Lua config.** Prompt, theme, keybinds, hooks, aliases, abbreviations and completion specs in
  `config.lua`. See [0010](spec/decisions/0010-lua-api.md).
- **Plugins as git repos of Lua.** A lock file, lazy loading, and no binaries from plugin downloads. See
  [0015](spec/decisions/0015-plugins.md). Built-in integrations for starship, zoxide, fzf, direnv and atuin
  ([0016](spec/decisions/0016-integrations.md)).
- **History** in JSON lines with metadata, shared between sessions. See [0011](spec/decisions/0011-history.md).
- **Structured pipelines.** `ps aux |> from ssv |> where cpu > 10` and SQL through SQLite. `|` always stays
  a byte pipe. This is an optional build feature. See [0004](spec/decisions/0004-structured-data-pipeline.md).
- **Agent mode.** `psh --agent` has strict defaults, JSON errors, a JSON trace, timeouts and output limits.
  See [0012](spec/decisions/0012-agent-mode.md).
- **Restricted profiles.** Root-owned policy files and allowlists, with Landlock, seccomp and namespace
  layers for each profile. See [0013](spec/decisions/0013-restricted-profiles.md).
- **Control socket.** `psh ctl` reloads config and sends events to running shells. See
  [0014](spec/decisions/0014-ipc-socket.md).
- **Fast start.** The first prompt in under 100 ms with your config, and a redraw in under 16 ms. See
  [0017](spec/decisions/0017-performance.md).

### Modes

One binary has four modes. The mode decides which files the shell reads
([0002](spec/decisions/0002-runtime-modes.md), [0003](spec/decisions/0003-startup-files.md)).

| Mode | Started by | Reads |
|---|---|---|
| Interactive | a terminal, or `-i` | `~/.profile` (login only), `config.lua`, `~/.pshrc` |
| Script | `-c`, a script file, or a pipe | `~/.pshrc` up to the interactive guard |
| Agent | `--agent` | nothing |
| Restricted | `--profile NAME`, `rpsh`, or a policy match | only `/etc/pumice/restricted*.toml`, owned by root |

`--pure` reads no startup file in any mode.

## Build

You need [Nix](https://nixos.org) with flakes. The flake supplies the Rust toolchain and all tools.

```sh
nix build                          # native psh, in ./result/bin/psh
nix build .#psh-static-x86_64      # static musl binary for any x86_64 Linux
nix build .#psh-static-aarch64     # static musl binary for any aarch64 Linux
```

Distro packages install the binary as `pumice` with a `psh` symlink, because the Perl Shell also uses the
name `psh` ([0005](spec/decisions/0005-packaging.md)).

## Develop

```sh
nix develop          # enter the dev shell first; do not install tools globally
cargo build
make check           # the merge check: format, comments, clippy, tests, unused crates, typos, licenses, mutants
make posix           # POSIX suites against target/debug/psh
```

| Command | What it does |
|---|---|
| `make check` | Everything below a merge needs. There is no CI; this runs locally ([0018](spec/decisions/0018-packaging-and-ci.md)). |
| `make test` | Tests with cargo nextest. |
| `make mutants` | Mutation tests on the lines changed from `origin/main`. A merge needs zero missed mutants. |
| `make posix` | The yash, smoosh and own POSIX suites, with a pass rate for each. `PSH=path` tests another shell. |
| `make posix-record` | Records the expected output of our own POSIX tests from dash. |
| `nix flake check` | Nix build, clippy, format and tests. |

The full command list is in [AGENTS.md](AGENTS.md#build-and-test).

Quality rules ([0006](spec/decisions/0006-lint-and-test-quality.md), [0007](spec/decisions/0007-comment-content.md)):

- Clippy `pedantic` and many restriction lints are errors. Use `#[expect(..., reason = "...")]`, never
  `#[allow]`.
- No coverage target. Mutation testing shows whether a test can fail.
- Expected POSIX output comes from dash or yash, never from hand-written text.
- Comments say why. They do not give history, origin or process.

## Repository map

| Path | Content |
|---|---|
| [`crates/psh/`](crates/psh/) | The binary: modes, expansions, executor, builtins, Lua, jobs, policy. |
| [`crates/psh-syntax/`](crates/psh-syntax/) | Lossless lexer, parser and syntax tree ([0021](spec/decisions/0021-syntax-tree.md)). |
| [`crates/psh-editor/`](crates/psh-editor/) | Line editor and terminal protocols. |
| [`tests/posix/`](tests/posix/) | Own POSIX tests by XCU section, and the suite runner ([0020](spec/decisions/0020-posix-test-harness.md)). |
| [`spec/decisions/`](spec/decisions/) | Decision records: what was decided, and why. |
| [`docs/`](docs/) | Roadmap, checklist, progress log, known issues, worker briefs. |
| [`flake.nix`](flake.nix) | Dev shell, packages and checks. |

## Documents

Start here:

- [docs/roadmap.md](docs/roadmap.md): the milestones M1 to M7 and the exit check of each one.
- [docs/v1-checklist.md](docs/v1-checklist.md): each v1 feature and the test that proves it.
- [docs/progress.md](docs/progress.md): a dated log of the work, newest last.
- [docs/known-issues.md](docs/known-issues.md): open problems and gotchas.
- [AGENTS.md](AGENTS.md): the rules for this repo, for people and for coding agents.

Decision records:

| # | Subject | # | Subject |
|---|---|---|---|
| [0001](spec/decisions/0001-language-rust.md) | Rust, and the planned crates | [0012](spec/decisions/0012-agent-mode.md) | Agent mode |
| [0002](spec/decisions/0002-runtime-modes.md) | One binary, runtime modes | [0013](spec/decisions/0013-restricted-profiles.md) | Restricted profiles |
| [0003](spec/decisions/0003-startup-files.md) | Startup files and the guard | [0014](spec/decisions/0014-ipc-socket.md) | IPC control socket |
| [0004](spec/decisions/0004-structured-data-pipeline.md) | `\|>` pipelines and SQL | [0015](spec/decisions/0015-plugins.md) | Plugins |
| [0005](spec/decisions/0005-packaging.md) | Nix, crane, static musl | [0016](spec/decisions/0016-integrations.md) | Built-in integrations |
| [0006](spec/decisions/0006-lint-and-test-quality.md) | Lints and test quality | [0017](spec/decisions/0017-performance.md) | Performance budget |
| [0007](spec/decisions/0007-comment-content.md) | What a comment may say | [0018](spec/decisions/0018-packaging-and-ci.md) | Packaging and CI |
| [0008](spec/decisions/0008-language-compatibility.md) | POSIX, bash and zsh levels | [0019](spec/decisions/0019-v1-definition-of-done.md) | Definition of done for v1 |
| [0009](spec/decisions/0009-line-editor-and-terminal.md) | Line editor and terminal | [0020](spec/decisions/0020-posix-test-harness.md) | POSIX test harness |
| [0010](spec/decisions/0010-lua-api.md) | Lua API and completions | [0021](spec/decisions/0021-syntax-tree.md) | Syntax tree and parse errors |
| [0011](spec/decisions/0011-history.md) | History file | | |

A change to a contract (POSIX behavior, startup order, the restricted policy, the agent JSON schemas, a new
dependency) needs a new decision record first. The list is in [AGENTS.md](AGENTS.md#rules-for-this-repo).

## How the work is done

Tasks are tracked with [beads](https://github.com/steveyegge/beads) (`bd ready` lists open work). An
orchestrator session writes a brief for each task in [docs/briefs/](docs/briefs/). Worker agents do the
brief in their own git worktree and write a report. The orchestrator runs the checks again before a merge.
[docs/model-routing.md](docs/model-routing.md) logs each job.

## License

MIT or Apache-2.0, at your option. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
