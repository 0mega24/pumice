# 0022: Executor and process model

Status: accepted, 2026-11-16

## Context

The executor runs the tree of 0021. It needs a process model, a way to run builtins and subshells, and a
hook for alias substitution (0021, Consequences). 0006 permits `unsafe` only in one `sys` module. The
workspace has no runtime dependency yet; a crate needs a decision record. The executor must also serve job
control (M2), agent limits (M5) and restricted layers (M5) later, so the process model must not block them.

## Options

System call layer:

| Option | Unsafe in psh | Covers fork, exec, signals, process groups, terminal | Notes |
|---|---|---|---|
| `std::process::Command` only | Little | No: no fork without exec, so no subshell, no compound command in a pipeline | Not enough alone. |
| `libc` with own wrappers in `sys` | All of it | Yes | No extra crate API; more unsafe code and more mutants. |
| `rustix` | Little | No: fork and execve are only in its unstable `runtime` part; no sigaction | Needs `libc` as well. |
| `nix` (features `process`, `signal`, `fs`, `term`, `resource`) | Only `fork`, `sigaction` and `pre_exec`-like calls | Yes | One crate on top of `libc`; MIT; builds for static musl. API changes between minor versions. |

Subshells and command substitution:

| Option | POSIX fidelity | Speed |
|---|---|---|
| Fork; the child runs the subtree with its copy of the shell state | Exact: cwd, umask, fds, traps and rlimits are separate for free | One fork for each `( )` and `$( )` |
| In-process copy of the state ("virtual subshell", as in ksh93) | Hard: cwd, umask, fds and rlimits are process-wide and must be saved and restored by hand | No fork |

Pipelines:

| Option | `echo x \| read v; echo "$v"` | Matches recorded output (dash) |
|---|---|---|
| Fork each command of a multi-command pipeline | prints an empty line | Yes |
| Run the last command in the current shell (zsh, ksh, bash `lastpipe`) | prints `x` | No |

Builtins with redirections:

| Option | Notes |
|---|---|
| Save the target fds (dup to fd 10 or higher, close-on-exec), apply, run, restore | dash and yash do this; builtins write to real fds 0, 1, 2. |
| Builtins write to a Rust `Write` handle; redirections change only the handle | No fd work, but `exec 3>file`, `command`, `eval` and `.` need the real fds anyway. |

Alias substitution (XCU 2.3.1):

| Option | Notes |
|---|---|
| The parser takes an alias lookup and substitutes in command-name position | Correct for aliases that expand to reserved words or to part of a command. The executor passes its alias table to `parse_next` for each complete command. |
| The executor reparses when a command name is an alias | Fails for `alias begin='{'` and for trailing-blank alias chains. |
| Text replacement before the parse | Loses spans and parser context. |

## Decision

- System calls through `nix`, with the features above. All of `nix` is used from `crates/psh/src/sys.rs` and
  nowhere else. Each `unsafe` call has a local `#[expect(unsafe_code, reason = "...")]` and `// SAFETY:`.
- External commands: `fork`, then in the child: reset signal dispositions, apply redirections, `execve`.
  `sys` has one `spawn` entry, so `posix_spawn` can replace it later for plain commands without a change in
  the executor.
- Subshells, command substitution, background lists and each command of a multi-command pipeline run in a
  forked child that continues to interpret the subtree with a copy of the state. No virtual subshells.
- Builtins and functions run in the shell process. Redirections on them use save and restore of real fds.
  Saved fds are 10 or higher and close-on-exec.
- Pipelines fork every command in POSIX behavior. A `lastpipe` option can come in L2 or L3 with its own
  record.
- Control flow is a Rust value: execution returns a status or a `Flow` (`Exit`, `Return`, `Break(n)`,
  `Continue(n)`). Special builtin errors (XCU 2.8.1) become `Exit` in a non-interactive shell. No panics,
  no unwinding.
- State is one `Shell` struct passed as `&mut`: variables, functions, aliases, options, traps, positional
  parameters, last status, command hash table.
- Aliases: `psh_syntax::parse_next` gets an alias lookup argument. `parse` (highlighter) passes an empty
  table. Nodes that come from alias text get the span of the alias word.
- Script input: read the whole file or `-c` string, then `parse_next` one complete command at a time and
  run it, so an alias or a syntax error on line N does not affect lines before N.

## Consequences

- `nix` is the first runtime crate. `cargo deny` and the static musl builds must accept it.
- A fork for each `$( )` is slower than ksh93; 0017 budgets apply to interactive start, not to scripts.
- `echo x | read v` behaves as in dash and bash, not as in zsh. The user's zsh habit can need a change.
- `psh-syntax` gets a new parameter on `parse_next`; its tests pass an empty table.
