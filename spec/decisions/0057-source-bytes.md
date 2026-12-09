# 0057: source bytes: scripts that are not valid UTF-8

Status: accepted, 2026-12-09.

## Context

`psh-syntax` takes `&str` and stays lossless (0009). psh refused any script, `-c` text, `.` file or `eval` text that
is not valid UTF-8. dash runs them: a Latin-1 script must print its bytes back, and a makeself-style installer
(`exit`, then a binary payload) must run.

## Decision

- `crates/psh/src/bytes.rs` maps a byte `b` in 0x80..=0xFF that is not part of valid UTF-8 to the one char
  `U+10FF00 + b` (a private-use plane 16 char, `U+10FF80..=U+10FFFF`). A valid char already in that range is treated
  as invalid: each of its 4 bytes is mapped. So `decode(encode(x)) == x` for every byte string.
- `encode` is applied where bytes become parser text: script files, standard input lines, `-c`, `.`, `eval`, `trap`
  actions, startup files and alias values.
- `decode` is applied where source text becomes bytes: literal, single-quoted and escaped word parts, the tilde run,
  `$'...'` text, and the `set -v` echo. Values (variables, command output) are never decoded.
- `psh-syntax` does not change.
- `compgen -W` uses the same mapping (it had its own copy).
- The run of a file that `exec` hands to psh after `ENOEXEC` still gives 126 for text that is not UTF-8.

## Limits

- Text that reaches the parser as a `String` without `encode` turns a real `U+10FF80..=U+10FFFF` into one byte. The
  line editor, history and Lua are out of scope: their text comes in as `String`.
- Script files are read whole. Reading in blocks for huge payloads is a later slice.
- `bytes.rs` is on the critical list of `.cargo/mutants.toml` (zero missed mutants).
