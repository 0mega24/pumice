# 0041: The crate toml, and how the restricted policy is read

Status: accepted, 2026-11-27. Adds the JSON error kind `restricted` to 0012. Adds details to 0002 and 0013.
Changed 2026-12-26: the key `paths.exec` (0042).

## Context

The policy of restricted mode is TOML (0013). A reader by hand would be a parser at a trust boundary to keep correct. 0013 also does
not say how the files are checked and ordered, or what `match` means.

## Decision: the crate

`psh` depends on `toml` 1.2.3 with `default-features = false` and the features `parse` and `std`. Code reads `toml::de::DeTable`,
with no serde derive. License: MIT for `winnow`, MIT or Apache-2.0 for the others.

New dependencies (lines of `src`, all of them, also those that are not compiled): `toml` 9,305, `toml_parser` 7,712, `winnow` 40,366,
`toml_datetime` 1,402, `serde_spanned` 382. `Cargo.lock` also names `indexmap`, `hashbrown`, `equivalent` and `toml_writer`, which these features do not
compile. `toml` forbids `unsafe`, and so does `toml_parser` without its feature `unsafe`, which
is off. `winnow` has `unsafe` code.

Result on the 1.0.0 file list of the official test suite (toml-test, as `boml` 2.0.1 ships it):

| Crate | New crates | Valid files read | Invalid files refused | Why not |
|---|---|---|---|---|
| `toml` (`parse`, `std`) | 5 | 208 of 208 | 496 of 509 | chosen |
| `toml-span` 0.7.2 | 2 | 189 of 208 | 499 of 509 | refuses each date and time, and some other valid files |
| `boml` 2.0.1 | 1 | 208 of 208 | 360 of 509 | accepts text that is not TOML |
| `toml_edit` | 7 | not run | not run | more crates for the same parser |
| `basic-toml`, `tomling` | 3 or more | not run | not run | need `serde` |

`toml` reads TOML 1.1: 9 of the 13 files that it does not refuse use 1.1 syntax, so such a policy is accepted. The other 4 are bad
numbers (`0x`, digits that are not ASCII), which the parser keeps as text. No key takes a number, so the policy refuses each one.

## Decision: mode

- Restricted mode is on with `--restricted`, with `--profile NAME`, or when the base name of `argv[0]`, without the leading `-` of a
  login shell, is `rpsh` or starts with `rpsh-`.
- It is decided once, from the command line, before a file of the user is read. No operation of the shell runs before that:
  `--ctl`, `--init-config` and `--update-completions` come after it, and restricted mode refuses them.
- A policy `match` that turns on restricted mode for a plain `psh` is later work. It needs a record.
- `set -o` lists `restricted` only in restricted mode, and `$-` has `r`. `set +r` and `set +o restricted` are errors of `set`, with
  status 1. No option starts restricted mode in a running shell.

## Decision: files

- `restricted.toml`, then the names in `restricted.d` that end in `.toml` (also hidden ones), in byte order.
- The folder `/etc/pumice`, the folder `restricted.d` and each file are opened with `O_NOFOLLOW` and checked on the open
  descriptor: a folder or a regular file, owner root, no write permission for group or others. A file is read from that descriptor.
  The names are listed and opened by path: only root can change a checked folder.
- `restricted.toml` or `restricted.d` can be missing, but at least one file must exist.
- All files are checked and parsed before a profile is selected. One error refuses the start: a failed check, a TOML error, an
  unknown key, a wrong value, or a profile name that two files define.

## Decision: schema and selection

- A key that a profile does not give has the strictest value: `interactive = false`, no command, `pipes = false`, no path, no
  variable, `landlock = "required"`, `seccomp = "default"`, `net = false`, `tmp = "private"`.
- A command needs `path`; without `args` its list is empty.
- `match` keys: `user` (a list of names; the name of the real user is one of them), `group` (a list of names; the user is in one of
  them, by the user database), `ssh` (`SSH_CONNECTION` is set), `tty` (standard input is a terminal), `ssh_command`
  (`SSH_ORIGINAL_COMMAND` is set). All keys that are given must hold, so `match = {}` holds always. A profile without `match` is
  selected only by name.
- Selection, first hit: `--profile NAME`, the name after `rpsh-`, the first profile whose `match` holds, in file order and then in
  the order of the text. A name that no file defines refuses the start.
- The rules read the environment as the shell got it, also with `--clean-env`.
- A profile that is not interactive needs `-c` or a script file, and refuses `-i`.

## Decision: refusal

- `psh: restricted: <reason>` on standard error; with `--json-errors` one line of kind `restricted` with the reason in `message`.
- Exit status 1: the command line is valid and the shell did not start. Status 2 stays for a wrong command line.
- The reason names the file (and the line) and the check. It has no text of the file, but it can name the selected
  profile and a listed path of it that is refused.

## Decision: rules

How the shell enforces `commands`, `pipes`, `env` and `SSH_ORIGINAL_COMMAND`, and what it logs.

Programs:

- A line permits a program when the file that the command search finds (or the name, when it has a `/`) and the listed `path` are,
  with links resolved, the same file, and the command word and `path` have the same base name. Without the name, one line for a
  program of a multi-call file (coreutils on NixOS, busybox) would permit each program of that file. So a link with another name is
  not permitted. The shell runs the resolved file, so the file that is checked is the one that runs.
- Pattern N of `args` matches argument N (XCU 2.13, no extended groups, whatever the options of the shell are; `[*]` is a plain
  `*`). A last pattern that is exactly `*` matches zero or more arguments; else the counts are equal. No `args`: no argument.
  Lines are choices: one that holds permits the command. The refusal does not show the patterns.
- A built-in that no rule refuses needs no line. `command` and `unguarded` start a program only after the same check; `exec` and
  `fc` are refused, and so is `compgen -C`.
- With `pipes = false` a pipeline of two or more commands is refused before any part starts.

Descriptors: before the policy is read, the shell closes each descriptor above 2 (`close_range`, Linux 5.11 for its close-on-exec
flag), in each way to start and with each layer off too. One that the launcher passes on purpose is closed too: the profile decides,
not the launcher. The shell has no descriptor of its own yet, so there is no list of exceptions. A close that fails refuses the
start. So a script can not be a `/dev/fd/N` of the launcher, and `--trace-fd` takes only a standard stream.

A descriptor that appears later is judged by its origin. A module of the user database can keep one open, also when a script looks
up `~user`. So a script names (`<&N`, `N<file`, `mapfile -u N`) only 0, 1, 2 and the numbers that its own redirections opened, and can
take a number that is free. Each other number is `bad fd number`, and is close-on-exec before a program starts. A list of the
descriptors that are open at some point would miss the later ones. The shell keeps its own (the log socket, the terminal, the pipe
for signals) at 100 and above, so the numbers below are free. This limits names and inheritance only: with `/proc` in `paths.read`,
a program sees the descriptors of the shell in `/proc/PID/fd` and can open some of them.

Environment: after the selection, the shell and its process keep only the variables of `env.keep`, from the environment as the
shell got it (`--clean-env` and `--env` change nothing), and then get the pairs of `env.set`. The environment is made again from
these, so an entry with no `=` or with a name that starts with `=` is not left. The memory that `/proc/PID/environ` shows is cleared,
and no other value is copied into the shell (`SSH_ORIGINAL_COMMAND` only when it is the command). A protected name (0013) in `env.keep`
is not kept: only `env.set` sets it. This environment is fixed: each program gets exactly it, whatever the shell assigns later, and
restricted mode refuses an assignment before a program or `command`, `export`, `declare -x` (also `typeset` and `local`) and
`allexport` (`-a` of the command line stays off).

`SSH_ORIGINAL_COMMAND`: in restricted mode with no `-c` and no script file, a shell that has it runs it and reads no standard input.
Without `-i` it is not interactive. The text must be one simple command of words that are unquoted, in `'..'` or `".."`, or escaped
with `\`. Refused: a comment, a line continuation, `$` (also `$'..'`), a backquote, an unquoted `~`, `*`, `?`, `[` or `{`, an
assignment, a redirection, an operator, a newline (also in quotes) and a reserved word. The refusal has status 1.

Log:

- One datagram to `/dev/log` for each built-in and program, before it runs: `<86>psh: profile=<name> user=<real user>
  allowed=<yes|no> argv=<words>` (`authpriv.info`). The words are joined with spaces, bytes that are not printable ASCII are
  escaped, and `argv` is cut at 1024 bytes. A refused pipeline and a refused `SSH_ORIGINAL_COMMAND` have one line, with their text.
  A declaration with array operands has one line, with each such operand as the source has it.
- `allowed` is the check of the command: a built-in that is refused, `commands`, a refused redirection or assignment of the
  command, and the footgun guard. A refusal while a built-in runs (a folder of `cd`, a variable, an export, an action of `trap`)
  comes after a line with `yes`. A command that a refused expansion stops has no line.
- The log is a record, not a layer: when `/dev/log` is missing or the send fails, the command runs. A send waits at most one second.
- In a debug build with the test root, the socket is `<root>/log`.

## Decision: tests

Only a build with `debug_assertions` reads `PSH_TEST_POLICY_ROOT`: it replaces `/etc/pumice`, and the owner of the files must then be
the real user. A release build has no such code. A test that runs in the release build shows it.

## Consequences

- A debug build must not be installed as a login shell or as a forced command.
- The policy code is a critical module (0028).
- The layers limit a permitted program: Landlock its files (0042), seccomp and the namespaces its system calls, the network and
  `/tmp` (0043).
