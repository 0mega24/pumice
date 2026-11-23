# Roadmap

v1 is done when the four checks in spec/decisions/0019 pass. bd holds the live task list (`bd ready`).
Each milestone ends with its exit check, run by the orchestrator.

| Milestone | Scope | Decisions | Exit check |
|---|---|---|---|
| M1 POSIX core | `psh-syntax`: lossless lexer, parser, syntax tree. `psh`: expansions, executor, redirections, pipelines, POSIX builtins, `set` options, traps. | 0008, 0020, 0021, 0022, 0023 | 100% on own tests and on the yash cases without `-i` or `-m`; 100% of the smoosh target list (0020). |
| M2 Interactive base | First a basic prompt, job control and history (U2); then the full editor (M2 slices below). `psh-editor`: raw mode, rendering, keymaps, history file, highlighting, autosuggestions, terminal protocols. | 0009, 0011 | Checklist lines for M2 pass; 100% of the yash cases with `-i` or `-m` (0020); start and redraw budgets met (0017). |
| M3 Config and extension | Startup files and the guard, the Lua API, the transient prompt and async prompt segments (they need the Lua prompt API), completion specs, abbreviations, plugin manager and lock file, built-in integrations. | 0003, 0010, 0015, 0016 | Checklist lines for M3 pass; the user's `.zshrc` ports with no missing feature. |
| M4 Extensions | L2 bash and L3 zsh features, compat corpus. | 0008, 0019 | L2 suite pass, L3 tests pass, compat corpus works. |
| M5 Agent and restricted | `--agent` with JSON errors, trace and limits. Restricted profiles with all layers. Footgun guard: refuse deterministic destructive patterns (fork bomb, `rm -rf /`), with an override. | 0002, 0012, 0013 | Checklist lines for M5 pass, including a refusal test for each rule. |
| M6 IPC and data | Control socket and `psh ctl`. `\|>` pipeline and SQL (feature `data`). | 0004, 0014 | Checklist lines for M6 pass; minimal build has no SQL crates. |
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
| U3 Daily shell | Everything that the user's `.zshrc` needs. | End of M3. |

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

