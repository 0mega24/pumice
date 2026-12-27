# Decision records

Written by `make decisions`. Do not edit.

| Record | Title | Status |
|---|---|---|
| [0001](0001-language-rust.md) | Implementation language is Rust | accepted, 2026-11-15 |
| [0002](0002-runtime-modes.md) | One binary, three runtime modes | accepted, 2026-11-15 |
| [0003](0003-startup-files.md) | Startup files and the interactive guard | accepted, 2026-11-15 |
| [0004](0004-structured-data-pipeline.md) | Structured data with the `\|>` pipeline | accepted, 2026-11-15 |
| [0005](0005-packaging.md) | Packaging with Nix, crane and static musl binaries | accepted, 2026-11-15 |
| [0006](0006-lint-and-test-quality.md) | Lints, formatting and test quality | accepted, 2026-11-15 |
| [0007](0007-comment-content.md) | What a comment may say | accepted, 2026-11-15 |
| [0008](0008-language-compatibility.md) | Language compatibility levels | accepted, 2026-11-15 |
| [0009](0009-line-editor-and-terminal.md) | Own line editor and terminal protocols | accepted, 2026-11-15 |
| [0010](0010-lua-api.md) | Lua API and completion specs | accepted, 2026-11-15 |
| [0011](0011-history.md) | History file | accepted, 2026-11-15 |
| [0012](0012-agent-mode.md) | Agent mode | accepted, 2026-11-15 |
| [0013](0013-restricted-profiles.md) | Restricted profiles | accepted, 2026-11-15 |
| [0014](0014-ipc-socket.md) | IPC control socket | accepted, 2026-11-15 |
| [0015](0015-plugins.md) | Plugins | accepted, 2026-11-15 |
| [0016](0016-integrations.md) | Built-in integrations | accepted, 2026-11-15 |
| [0017](0017-performance.md) | Performance budget | accepted, 2026-11-15 |
| [0018](0018-packaging-and-ci.md) | Packaging and CI | accepted, 2026-11-15 |
| [0019](0019-v1-definition-of-done.md) | Definition of done for v1 | accepted, 2026-11-15 |
| [0020](0020-posix-test-harness.md) | POSIX test harness | accepted, 2026-11-16 |
| [0021](0021-syntax-tree.md) | Syntax tree and parse errors | accepted, 2026-11-16 |
| [0022](0022-executor.md) | Executor and process model | accepted, 2026-11-16 |
| [0023](0023-expansion-words.md) | Expanded words and quote tracking | accepted, 2026-11-16 |
| [0024](0024-lean-lints-and-tests.md) | Lean lints, format and test style | accepted, 2026-11-18 |
| [0025](0025-ci-and-shared-cache.md) | GitHub CI, shared compile cache, two crates until M2 | accepted, 2026-11-18 |
| [0026](0026-aliases.md) | Aliases | accepted, 2026-11-20 |
| [0027](0027-builtins-without-path-search.md) | Built-ins without a PATH search | accepted, 2026-11-22 |
| [0028](0028-tests-need-a-reason.md) | Each test needs a reason; mutants only in critical modules | accepted, 2026-11-22 |
| [0029](0029-serde-json.md) | The crate serde_json | accepted, 2026-11-22 |
| [0030](0030-unicode-width.md) | The crate unicode-width | accepted, 2026-11-22 |
| [0031](0031-eval-syntax-error.md) | A syntax error in eval or dot text ends a non-interactive shell | accepted, 2026-11-23 |
| [0032](0032-mlua.md) | The crate mlua | accepted, 2026-11-24 |
| [0033](0033-plugin-lock-and-command.md) | The plugin lock file is JSON; the plugin manager is a built-in | accepted, 2026-11-24 |
| [0034](0034-brace-and-globstar.md) | Brace expansion and `**` are on by default | accepted, 2026-11-24 |
| [0035](0035-ampersand-redirect.md) | `&>`, `&>>` and `echo -e` are on by default | accepted, 2026-11-24 |
| [0036](0036-extglob.md) | Extended patterns are read in every mode but posix | accepted, 2026-11-24 |
| [0037](0037-bash-call-stack-and-shopt.md) | `;;&`, the call stack variables and the fixed names of `shopt` | accepted, 2026-11-24 |
| [0038](0038-unset-of-a-callers-local.md) | `unset` of a local of a caller | accepted, 2026-11-26 |
| [0039](0039-float-arithmetic.md) | Float numbers in arithmetic, as zsh has them | accepted, 2026-11-26 |
| [0040](0040-footgun-guard.md) | Footgun guard | accepted, 2026-11-27 |
| [0041](0041-policy-toml.md) | The crate toml, and how the restricted policy is read | accepted, 2026-11-27 |
| [0042](0042-landlock.md) | The crate landlock, and the file access of restricted mode | accepted, 2026-11-29 |
| [0043](0043-seccomp-namespaces.md) | The crate seccompiler, and the namespaces of restricted mode | accepted, 2026-11-30 |
| [0044](0044-ipc-wait.md) | Where the shell answers on its IPC socket | accepted, 2026-11-30 |
| [0045](0045-timings.md) | `timings`, where the time of a shell goes | accepted, 2026-11-30 |
| [0046](0046-async-hooks.md) | async hooks and a time limit for hooks | accepted, 2026-11-30 |
| [0047](0047-data-values.md) | The values of the `\|>` pipeline | accepted, 2026-12-01 |
| [0048](0048-data-commands.md) | The data commands | accepted, 2026-12-01 |
| [0049](0049-lean-prelude.md) | the embedded Lua of the start is bytecode | accepted, 2026-12-01 |
| [0050](0050-data-sql.md) | `sql` on the table of a data pipeline | accepted, 2026-12-01 |
| [0051](0051-data-lua.md) | Data commands written in Lua | accepted, 2026-12-01 |
| [0052](0052-table-themes.md) | Table options and cell styles (themes T2) | accepted, 2026-12-01 |
| [0053](0053-home-manager-input.md) | home-manager as a flake input for the module test | accepted, 2026-12-02 |
| [0054](0054-trial-syntax.md) | syntax from the trial: builtin, @ operators, ${+name}, always | accepted, 2026-12-02 |
| [0055](0055-row-sources.md) | row sources for `\|>`: ls, ps, history, env | accepted, 2026-12-02 |
| [0056](0056-restricted-unix-sockets.md) | UNIX sockets and signals in restricted mode | accepted, 2026-12-09 |
| [0057](0057-source-bytes.md) | source bytes: scripts that are not valid UTF-8 | accepted, 2026-12-09 |
| [0058](0058-agent-repl.md) | `psh --agent --repl`: try agent lines by hand | accepted, 2026-12-09 |
| [0059](0059-generated-completions.md) | completions generated from man pages and `--help` | accepted, 2026-12-09 |
| [0060](0060-login-profiles.md) | A login shell reads `/etc/profile`, and `-l` makes one | accepted, 2026-12-20 |
| [0061](0061-zle-u.md) | `zle -U` types text at the next prompt | accepted, 2026-12-21 |
| [0062](0062-recursion-depth.md) | recursion that does not end is an error | accepted, 2026-12-26 |
| [0063](0063-clean-ends.md) | a failed fork, no memory and a file over the limit | accepted, 2026-12-26 |
| [0064](0064-session-limits.md) | limits of processes, memory and file size for a session | accepted, 2026-12-26 |
| [0065](0065-session-mark.md) | the limit of processes ends the session | accepted, 2026-12-27 |
