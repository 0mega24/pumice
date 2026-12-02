# 0011: History file

Status: accepted, 2026-11-15

## Context

History must have metadata and be shared between sessions. The minimal build has no SQL (0004). The user wants
atuin to be able to take over.

## Decision

- File: `$XDG_DATA_HOME/pumice/history`, mode 0600.
- Format: JSON lines, one entry per line: `{"t": <unix ms>, "cmd": "...", "cwd": "...", "exit": <n>,
  "dur_ms": <n>, "sid": "<session id>"}`. Multi-line commands are escaped, so one entry is one line.
- Write: append under `flock`. Each session remembers its file offset and reads new entries from other
  sessions at each prompt.
- Size: when the file has more than `history_size` entries, the shell writes a compact copy and renames it
  over the old file.
- Options: `history_size`, `ignore_dups`, `ignore_space` (a command that starts with a space is not saved), `hist_reduce_blanks` (off: blanks outside quotes collapse before the save).
- `history import zsh|bash|fish [file]` (a built-in; other forms are a usage error) reads old history files.
- atuin: the `history_add` hook can return `false` to stop the save. The atuin integration (0016) uses
  `pre_exec`, `post_exec` and its own Ctrl-R binding.

## Consequences

- JSON needs a crate (`serde_json`). It is added with its own record when the history is built.
