# 0041: The crate toml, and how the restricted policy is read

Status: accepted, 2026-11-27. Adds the JSON error kind `restricted` to 0012. Adds details to 0002 and 0013.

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
- It is decided once, from the command line, before a file of the user is read.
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
- A profile that is not interactive needs `-c` or a script file, and refuses `-i`. `SSH_ORIGINAL_COMMAND` alone is refused too, until
  the shell runs it: else the shell would read commands from standard input.

## Decision: refusal

- `psh: restricted: <reason>` on standard error; with `--json-errors` one line of kind `restricted` with the reason in `message`.
- Exit status 1: the command line is valid and the shell did not start. Status 2 stays for a wrong command line.
- The reason names the file (and the line) and the check. It has no text of the file, but it can name the selected profile.

## Decision: tests

Only a build with `debug_assertions` reads `PSH_TEST_POLICY_ROOT`: it replaces `/etc/pumice`, and the owner of the files must then be
the real user. A release build has no such code. A test that runs in the release build shows it.

## Consequences

- A debug build must not be installed as a login shell or as a forced command.
- The policy code is a critical module (0028).
- Until the profile is enforced, restricted mode does not limit the user.
