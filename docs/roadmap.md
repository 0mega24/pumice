# Roadmap

v1 is done when the four checks in spec/decisions/0019 pass. bd holds the live task list (`bd ready`).
Each milestone ends with its exit check, run by the orchestrator.

| Milestone | Scope | Decisions | Exit check |
|---|---|---|---|
| M1 POSIX core | `psh-syntax`: lossless lexer, parser, syntax tree. `psh`: expansions, executor, redirections, pipelines, POSIX builtins, `set` options, traps. | 0008, 0020, 0021, 0022, 0023 | 100% on own tests and on the yash cases without `-i` or `-m`; 100% of the smoosh target list (0020). |
| M2 Interactive base | First a basic prompt, job control and history (U2); then the full editor (M2 slices below). `psh-editor`: raw mode, rendering, keymaps, history file, highlighting, autosuggestions, terminal protocols. | 0009, 0011 | Checklist lines for M2 pass; 100% of the yash cases with `-i` or `-m` (0020); start and redraw budgets met (0017). |
| M3 Config and extension | Startup files and the guard, the Lua API, the transient prompt and async prompt segments (they need the Lua prompt API), completion specs, abbreviations, plugin manager and lock file, built-in integrations. | 0003, 0010, 0015, 0016 | Checklist lines for M3 pass; the interactive part of the user's `.zshrc` (prompt, title hooks, history options, integrations, completions, aliases, `## name:` function docs) ports to `config.lua` and `.pshrc`. |
| M4 Extensions | L2 bash and L3 zsh features, compat corpus. | 0008, 0019 | L2 suite pass, L3 tests pass, compat corpus works; the whole `.zshrc` ports, with its arrays, `[[ ]]`, `(( ))` and dir stack. |
| M5 Agent and restricted | `--agent` with JSON errors, trace and limits. Restricted profiles with all layers. Footgun guard: refuse deterministic destructive patterns (fork bomb, `rm -rf /`), with an override. | 0002, 0012, 0013 | Checklist lines for M5 pass, including a refusal test for each rule. |
| M6 IPC and data | Control socket and `psh --ctl`. `\|>` pipeline and SQL (feature `data`). | 0004, 0014 | Checklist lines for M6 pass; minimal build has no SQL crates. |
| M7 Packaging | `psh-full`, tarballs, AUR, deb, rpm, home-manager and NixOS modules, man page. Then the one-week login shell trial. | 0005, 0018, 0019 | All four checks in 0019 pass. |

## How we build

Diagonal slices. Each brief builds one part of a layer to its final quality (no stub that a later brief
throws away), and connects it end to end, so that `psh` can do more after each merge. A brief states its
expected `make posix` gain, and the report gives the measured gain.

## Usable points

| Point | What works | Where |
|---|---|---|
| U1 Runs scripts | `psh script.sh`, `psh -c`, scripts from a pipe, with POSIX results. | End of M1. |
| U2 Basic interactive shell | A prompt with emacs keys, history file, job control, `~/.pshrc`. No Lua, no highlighting yet. | First part of M2. |
| U3 Daily shell | Everything that the user's `.zshrc` needs. | End of M4; its interactive part at the end of M3. |

## M1 slices

| Slice | Scope | bd |
|---|---|---|
| S1 Executor core | `sys` module, `Shell` state, `Field` type (literal and quoted words), simple commands and `PATH` search, pipelines, `!`, `&&`, `\|\|`, `;`, `&`, subshells, groups, all redirections and here documents, `:`, `exit`, `exec`. | psh-2h0.4, brief 0003 |
| S2 Parameters | Variables, assignments, positional and special parameters, all `${..}` forms with the pattern matcher they need, field splitting, `set`, `shift`, `export`, `unset`, `readonly`. | psh-2h0.3 |
| S3 Substitutions | Command substitution, arithmetic (checked), tilde. | psh-2h0.8 |
| S4 Control flow | `if`, `while`, `until`, `for`, `case`, functions, `return`, `break`, `continue`, pattern matching, pathname expansion. | psh-2h0.9 |
| S5a Builtins | The other XCU chapter 3 builtins for scripts: `.`, `eval`, `cd`, `read`, `printf`, `test`, `getopts`, `command` and the rest; special and regular builtin rules. | psh-2h0.5, brief 0011 |
| S5b Signals and options | `trap`, `wait`, `kill`, `set` option effects, aliases (parser hook), exit status rules. | psh-2h0.19 |
| T smoosh triage | `smoosh-ref.txt`, triage of the tests that dash and yash both fail. | psh-2h0.10 |

## M2 slices

I1 to I3 give U2. Each slice tests through a pseudo-terminal (`crates/psh/tests/common/`), as the yash
`-i` and `-m` cases do.

| Slice | Scope | Proof |
|---|---|---|
| I1 Prompt | Interactive mode: a terminal on stdin or `-i`, `$-` has `i`, the signal and error rules of an interactive shell (XCU 2.8.1, 2.11). `psh-editor` crate: raw mode, restored on exit, on suspend and before each command; one-line edit (insert, delete, left, right, home, end), Ctrl-C, Ctrl-D; `PS1` and `PS2`; a command that is not complete (`psh-syntax`) continues on the next line. The pty test helper. | yash `-i` cases; own pty tests |
| I2 Job control | `-m`, process groups, the terminal foreground group, `jobs`, `fg`, `bg`, `%` job IDs, Ctrl-Z, `wait` and `kill` with jobs, job status messages. | yash `-m` cases, smoosh target-m2 |
| I3 History and startup | History file (0011): JSON lines, `flock`, shared between sessions, `ignore_dups`, `ignore_space`; up and down, Ctrl-R. `fc`. Startup files of 0003 without Lua: `~/.profile` for a login shell, `~/.pshrc` with its guard, `is-interactive`. | yash `fc` cases; own pty tests |
| I4 Editor | emacs and vi keymaps with named actions, kill and yank, word moves, multi-line edit, wide characters, resize (`SIGWINCH`), kitty keyboard protocol with fallback. | pty tests per keymap |
| I5 Highlight and suggest | Highlighting from the `psh-syntax` tokens, unknown commands marked; autosuggestions from history; file and command completion. | pty tests; redraw budget (0017) |
| I6 Terminal integration | OSC 133 and OSC 7, `psh history import zsh\|bash\|fish`, the event loop of 0009 (`poll` on the terminal and a signal pipe), `make bench` and `make bench-check` for the 0017 budgets. | pty tests; `make bench-check` |

## M3 slices

C1 comes first: every other slice uses its Lua state. Then C2 to C5 can run at the same time (four
workers), C6 after C3 to C5 (lazy load needs commands, completions and hooks), and C7 after C2 and C6.
The Lua API exists only in interactive mode (0003, 0010). The first prompt with a full `config.lua`
stays under the budget of 0017. Each slice tests through the pty helper, with a `config.lua` in a
scratch `XDG_CONFIG_HOME`.

| Slice | Scope | Proof | Needs |
|---|---|---|---|
| C1 Lua core | `mlua` (lua54, vendored; 0001). `config.lua` in the order of the 0003 table; script mode and `--pure` never load it. The `psh` table with `psh.api`; `psh.var`, `psh.env`, `psh.opt` (the history options of 0011), `psh.alias`, `psh.run`; the `lua '...'` builtin. Errors give file and line, and the shell goes on with defaults; `os.exit` ends the shell through the normal exit path. Static musl builds for x86_64 and aarch64. | pty tests; checklist lines for startup and Lua errors; `make bench-check` | - |
| C2 Prompt | `psh.prompt { left, right, transient }` with sync segments; `psh.theme` for the highlight colors; the transient prompt; `psh.spawn` (JSON lines, 0015) and async segments that redraw when the helper replies (0009). | pty tests; redraw budget | C1 |
| C3 Binds and hooks | `psh.bind` to a named action or a Lua function; `psh.editor { mode }`; `psh.hook` for `startup`, `prompt`, `pre_exec`, `post_exec`, `cd`, `history_add`, `exit`; a hook that fails 3 times in a row is turned off; `psh.history.search` and `add`. | pty tests | C1 |
| C4 Commands | `psh.command` (a builtin in Lua: argv, stdin, stdout, status); `psh.abbr` (expands at Space or Enter); self-documenting functions: `## name: text` lines are listed by one builtin. | pty tests; own suite cases for the listing | C1 |
| C5 Completion | `psh.complete` with the fish `complete` features (short, long and old-style flags, flag arguments, static, command and function argument lists, conditions, descriptions, no-files, `wraps`); the file fallback; a menu with descriptions; specs for common commands shipped as Lua files and loaded at first use. | pty tests; redraw budget | C1 |
| C6 Plugins | the `plugin add\|update\|remove\|list` built-in through `git`; `plugin.lua` manifest; `plugins.lock` (JSON, 0033); `psh.plugin` in `config.lua`; lazy load at the first use of a command, a completion or an event; no binary from a download ever runs (0015). | pty tests with local git repos | C3, C4, C5 |
| C7 Integrations | starship, zoxide, fzf, direnv, atuin as Lua plugins in the binary, turned on with `psh.use`; no error when the program is missing (0016). Then the M3 exit check: the interactive part of the user's `.zshrc` as a `config.lua` and `.pshrc` (its array and dir stack functions wait for M4). | pty tests with fake programs on `PATH` | C2, C3, C6 |

## M4 slices

B0 comes first: it gives every other slice its suite and the `--posix` switch. B1 is next: arrays and
`local` change the variable store, and most other slices use them. Then B2, B3, Z1 and Z2 can run at
the same time (four workers). B2 and B3 both change `psh-syntax`: the second one merges `main` before
its parser work. Z3 comes after Z2 (it adds options to the `setopt` table), K1 after B2, K2 after all
others, K3a and K3b last. L2 and L3 must not change the result of a valid POSIX script (0008). Brace expansion and `**`
do: they are on by default, and off with `--posix` or when psh runs as `sh` (0034, written in B0).
`--posix` turns off L2, L3 and `|>`. Each feature that `--posix`
turns off has a suite case for the off state.

| Slice | Scope | Proof | Needs |
|---|---|---|---|
| B0 Suites | The bash parts of the Oils spec tests as a pinned flake input (0008); a runner like `tests/posix/run.sh` with a target list (each file assigned to one slice) and a skip list; `tests/l3/` with own zsh cases, expected output recorded from zsh; `--posix`; 0034. | `make l2` and `make l3` print a pass rate per slice | |
| B1 Arrays and scope | Indexed and associative arrays (0-based): `a=(...)`, `a[i]=v`, `a+=(...)`, `${a[@]}`, `${a[*]}`, `${a[i]}`, `${#a[@]}`, `${!a[@]}`, `unset 'a[i]'`; `local`; the `declare` and `typeset` subset (`-a -A -i -r -x -g -p -f`); `source`. | B1 files of the L2 list | B0 |
| B2 Tests and arithmetic | `[[ ]]` (patterns, `=~` and `BASH_REMATCH`, `-v`, `<` and `>`, `&&`, `\|\|`, `!`); `(( ))`; `let`; `for (( ; ; ))`; `declare -i` assignment. | B2 files of the L2 list | B1 |
| B3 Expansions | Brace expansion; `${v//a/b}`, `${v/#a/b}`, `${v/%a/b}`; `${v:o:l}`; `${v^}`, `${v^^}`, `${v,,}`; `${!name}`; `<<<`; `<( )` and `>( )`; the `function` keyword. | B3 files of the L2 list | B1 |
| Z1 Globs | the `shopt` subset (`nullglob`, `dotglob`, `globstar`, `nocaseglob`); `**/`; glob qualifiers: file type (`.` `/` `@` `*`), `N`, sort (`on` `om` `oL`, `O...`), range (`[n]`, `[n,m]`). | L3 glob cases | B1 |
| Z2 Parameters and options | `setopt` and `unsetopt` on one option table with `set -o` and `shopt`; parameter flags (`j` `s` `f` `F` `U` `L` `k` `v` `@` `q` `Q`); `print` with `-r -n -l -P` (`-P` has its own prompt escapes: the prompt of C2 is Lua); AUTO_CD. | L3 cases | B1 |
| Z3 Dir stack | `pushd`, `popd`, `dirs` (`-v -c -l -p`); `cd -N` and `cd +N`; AUTO_PUSHD, PUSHD_IGNORE_DUPS, PUSHD_SILENT, PUSHD_MINUS, PUSHD_TO_HOME; `hash -d` and `~name`. | L3 cases; the dir stack file of the L2 list | Z2 |
| K1 Bash completion | `complete` and `compgen` (`-F -W -C -A`, the `-o` subset that bash-completion uses); `COMP_WORDS`, `COMP_CWORD`, `COMP_LINE`, `COMP_POINT`, `COMPREPLY`; the menu calls a bash completion function for a command that has no Lua spec. | pty tests with nvm's completion | B2 |
| K2 Compat corpus | nvm.sh, asdf, sdkman and the conda hook as pinned flake inputs (0019); each one loads, and its main commands run offline; `&>` and `==` in `test` (0035). Then the M4 exit check: the whole `.zshrc` (arrays, `[[ ]]`, `(( ))`, the dir stack functions) runs in psh with no workaround; the first prompt stays in the 0017 budget. | `make compat`; the bench | all others |
| K3a extglob | `shopt -s extglob` (0036): patterns in `[[ ]]`, `case`, globs, `${v#p}` and `compgen -X`. | L2 `extglob-match`, `extglob-files` and `builtin-completion` 036, 037 | K2 |
| K3b bash-completion | What bash-completion 2.16 needs more (`FUNCNAME`, `COMP_WORDBREAKS`); it loads unmodified and completes. | `make compat`, pty test | K3a |

Not in M4: `coproc`, `select`, zsh modules, `zle` widgets.

## M5 slices

One slice at a time, each about 250 source lines, in this order. A slice that adds a crate writes its decision record first, and the
user approves the crate. Each slice fills its Proof cell in docs/v1-checklist.md.

| Slice | Scope | Proof | Decision |
|---|---|---|---|
| 0 Flake | psh-9tm: the `plugin_git_rows` timeout in CI. | CI green three times | |
| A1 Agent core | `--agent`: no startup files and no plugins, `errexit`, `nounset`, `pipefail`; `--json-errors` (kinds `parse`, `exec`, `status`); `--clean-env` and `--env NAME`. | checklist: defaults, JSON errors; `--clean-env` | 0012 |
| A2 Trace | `--trace FILE` and `--trace-fd N`: one JSON line for each command. | checklist: trace | 0012 |
| A3a Timeouts and rlimits | `--timeout` and `--cmd-timeout` (`SIGTERM` to the process group, `SIGKILL` after 2 s, status 124, kind `timeout`); `--rlimit cpu=N,as=N,nofile=N`. | checklist: limits | 0012 |
| A3b Output cap | `--max-output BYTES` for each command: the output is cut, a marker line is added, kind `limit`. | checklist: limits | 0012 |
| G1 Footgun guard | Refuse deterministic destructive patterns (psh-0tq.3): fork bomb, `rm -r` of `/` and its forms, `chmod`/`chown -R` of `/`, writes to a block device, `rm -rf "$v"/` with `v` empty; an override. | a refusal test for each rule | 0040 (modes, override) |
| R1 Policy | `--restricted`; the policy files with the ownership checks; profile selection (`--profile`, `rpsh-NAME`, `match`, else refuse); `set +r` is an error. | checklist: ownership, selection order | 0002, 0013; 0041 (TOML crate) |
| R2a Forbidden constructs | Refuse functions, aliases, Lua, `exec`, `eval`, `source`, subshells, command substitution, redirections without listed paths, `cd` outside `paths.read`, changes to `PATH`, `ENV`, `SHELL`, `BASH_ENV`, `LD_*`, `IFS`, and `hash -p` (psh-z9v). | checklist: each forbidden action is refused | 0013 |
| R2b Allowlist, ssh, syslog | Commands by absolute path and argument patterns; `env` keep and set; `SSH_ORIGINAL_COMMAND` as plain words; a syslog line for each command (profile, user, argv). | checklist: forbidden actions, `SSH_ORIGINAL_COMMAND`, syslog | 0013 |
| R3a Landlock | File access only inside `paths`; `required` on a kernel without Landlock refuses to start. | checklist: layers (Landlock) | 0013; 0042 (`landlock` crate) |
| R3b seccomp and namespaces | The `default` deny list; `net = false` and `tmp = "private"` through user, network and mount namespaces. | checklist: layers | 0013; 0043 (seccomp crate) |
| X Close | The M5 exit check, the Rust line count, README. | all M5 lines | |

Not in M5: the IPC socket and `|>` (M6), packaging of the policy files (M7, 0018).

## M6 slices

One slice at a time, each about 250 source lines, in this order. The user approved the plan and its dependencies on 2026-11-30:
the `nix` feature `socket`, the `csv` crate (or an own small reader, decided in D1), `rusqlite` with `bundled`, and a CI job for
the `data` build. A slice that adds one writes its decision record first.

| Slice | Scope | Proof | Decision |
|---|---|---|---|
| I1 Socket | Interactive shells listen on `$XDG_RUNTIME_DIR/pumice/<pid>.sock` (folder 0700, socket 0600); `SO_PEERCRED` refuses other uids; stale sockets go at start; `query`; `psh.opt.ipc = false`. No thread: the socket is a source of the prompt wait. | checklist: permissions and refusal | 0014; 0044 (wait points, `socket` feature) |
| I2 `psh --ctl` | The client (`psh --ctl [--pid N | --all] OP ...`, an option by the user's choice, so no script name clashes); `reload`, `set`, `event` apply at the next prompt, never during a command. | checklist: ctl | 0014 |
| S1-S3 Snappy | Between I2 and D1 (the user's order, bd epic psh-7ui): S1 a fresh bench baseline (psh-8ql) and a plugin-heavy bench config; S2 a startup and hook profile; S3 async hooks with a time limit. | bench-check; pty tests | 0017 |
| D1 `\|>` core (D1a JSON, D1b CSV) | Feature `data`; `\|>` in the parser only with the feature and without `--posix`; the minimal build's error; values in memory; `from json/jsonl/csv/ssv`, `to json/csv/tsv`; a table on a terminal, JSON lines to a pipe or file. | checklist: `\|>`, `--posix` | 0004; 0047 (value model, CSV) |
| D2 Data commands | `where`, `select`, `sort-by`, `first`, `last`, `get`, `length`, `open`. | checklist: data commands | 0004; 0048 (`where` syntax, `open`) |
| T1 Table | The table of the README mockup (`docs/demo/mockups.py` `table()`): rounded borders, `#` index, styled header and numbers, theme colors; `from ssv` as nushell's (`-m`, `-a`, `-n`, headers as they are); data command names highlighted. | checklist: `\|>` table | 0047 |
| L1-L2 Lean | Before D3 (the user's order, 2026-12-01): L1 the Lua prelude compiled or loaded lazily (psh-n98, 0049), L2 a lean pass on the data and hook code and a new bench baseline. | bench-check | 0049 |
| Q1 Tests | After L1 (the user's order, 2026-12-01; zero open beads before the trial): test reliability (psh-6vx, 03o, nwl, cmt, 96h, ijb, 5zi, rk2). Done, PR 90. | make check under load | |
| D3 SQL | `sql "..."` on the input table through `rusqlite` (`bundled`); CI builds and tests the `data` build; the minimal build has no SQL crate. | checklist: sql, minimal build | 0004; 0050 (`rusqlite`) |
| D4 Lua | `psh.data` sees the same values. | checklist line | 0004 |
| Themes | After D4: table themes and tooling (bd epic psh-pv2): `psh.table` options, styles per type, column formatters, a `table` command and `to md`, themes as plugins. | checklist lines | |
| Q2-Q6 Beads | After the themes, by area: Q2 editor, Q3 text and patterns, Q4 processes, Q5 restricted and agent, Q6 the rest. Each slice closes its beads and the beads it finds. | bd: no open bead but the trial | |
| X Close | The M6 exit check, the Rust line count, README, bench. | all M6 lines | |

Not in M6: the `psh-full` Nix package (M7), Polars or DuckDB.

## M7 slices

One slice at a time, each about 250 source lines. The user approved the plan on 2026-12-02: a man page in plain roff (no
generator), `nfpm` from nixpkgs in the dev shell (no flake input), no CI change (0018: upload by hand).

| Slice | Scope | Proof | Decision |
|---|---|---|---|
| P1 Full builds and man page | `psh-full` and static `-full` builds; `man/psh.1` installed by each package; a test that each option is in it. | checklist: `psh-full`, man page | 0018 |
| P2 Release | `make release`: tarballs, deb and rpm (`nfpm`, `pumice` with a `psh` symlink), AUR `pumice-bin` and `pumice`. | checklist: tarballs, AUR, deb, rpm | 0005, 0018 |
| P3 Nix modules | home-manager and NixOS `programs.pumice`; a NixOS VM test: psh as login shell and a restricted profile. | checklist: modules; psh-68c.2 | 0018 |
| X Close | The budgets of 0017, each M7 checklist row, README install part. Then the trial (psh-68c.3). | all M7 lines | 0019 |
