# 0127: tools/fish2lua, fish completions to psh Lua specs (psh-64x)

## Goal

A script `tools/fish2lua` (Python 3, standard library only) reads fish completion files (`*.fish`) and writes one psh
completion spec (`<command>.lua`) for each, in the format of `crates/psh/completions/*.lua`. The user runs it by hand
on the fish files of their machine. It is a separate tool: psh does not call it, and no converted file goes into this
repo (fish's completions are GPL-2.0; pumice is MIT/Apache).

Usage: `tools/fish2lua [-o OUTDIR] FILE.fish|DIR...` (default OUTDIR `~/.config/pumice/completions`). It prints one
line per file: the name, the number of flags and subcommands, and the number of lines it skipped.

## Files to read

- `crates/psh/src/complete.lua`: how a spec is used (`flags` with `short`, `old`, `long`, `desc`, `arg`, `files`;
  `args` as a list of `word` or `{ word, desc }` or a function; `files = false`; `subcommands` by name, each a spec).
- `crates/psh/completions/git.lua`, `make.lua`: the shape and style the output must have.
- Fish files to test with (read-only): `/nix/store/vky57s95n7hrqarlqdndp1h5m0mgdnw5-fish-4.7.1/share/fish/completions`
  (1055 files), for example `tar.fish`, `git.fish`, `rsync.fish`, `apt.fish`, `systemctl.fish`, `pacman.fish`.

## What to convert

| fish | spec |
|---|---|
| `complete -c CMD` (also `--command`); several `-c` | the file of CMD; a file can hold more than one command |
| `-s X` / `-l NAME` / `-o NAME` | `short` / `long` / `old` of one flag (one `complete` line is one flag) |
| `-d TEXT` / `--description` | `desc` |
| `-r` / `--require-parameter`, `-x` (= `-r -f`) | `arg = {}` (with `-a` words: `arg = { ... }`) |
| `-f` / `--no-files` on a line with no flag | `files = false` of that spec |
| `-a 'w1 w2'` with plain words (no `(`, no `$`) | `args` list; `w\tdesc` pairs give `{ w, desc }` |
| `-n '__fish_use_subcommand'` with `-a NAME` | a subcommand NAME (desc from `-d`) |
| `-n '__fish_seen_subcommand_from A B'` | the line belongs to subcommands A and B |
| `-n 'not __fish_seen_subcommand_from ...'` on a subcommand list | same as `__fish_use_subcommand` |

Everything else (a `-a '(function)'` or any other `-n` condition, `-w`/`--wraps`, function definitions, `set`, `if`,
loops) is skipped: count it, and write one `-- skipped: <first 60 bytes of the line>` comment at the top of the output
for each skipped line (at most 20, then `-- and N more`). `--wraps CMD` may become `wraps = "CMD"` (the spec field
exists).

Tokenize with `shlex` (`posix=True`, `comments=True`); fish's quoting is close to POSIX. Join lines that end in `\`.
A line that `shlex` cannot split is a skipped line, never a crash.

## Output style

- Header comment: `-- Converted by tools/fish2lua from <file name>. Edit freely.`
- Lua strings quoted safely (escape `\`, `"`, control bytes). Flags sorted by long, then short, name. Subcommands
  sorted by name. Four spaces, one flag per line, as in `make.lua`. A file with nothing converted writes no output.
- Valid Lua 5.4: the self-check below loads each output.

## Constraints

- Standard library only; no new dependency, no change to `flake.nix`, `Makefile` or CI. Run it with `python3`.
- One file `tools/fish2lua` (executable, `#!/usr/bin/env python3`), about 250 lines, plus `tools/fish2lua-test`
  (about 100 lines): a table of rows (fish text in, expected Lua out) run with `python3 tools/fish2lua-test`.
  No copied test bodies.
- Plain functions, explicit control flow; comments say why. Do not touch psh code.
- You cannot commit: leave the files in the worktree; the orchestrator commits.

## Done when

- `python3 tools/fish2lua-test` passes (rows for each line of the table above, a skipped line, a bad quote, a file
  with two commands, `\` joins).
- `tools/fish2lua -o /tmp/f2l <the 1055 files>` runs without a crash; the report gives how many files gave output,
  the total of flags and subcommands, and the 10 files with the most skipped lines.
- If `luac` or `lua` is on PATH (`command -v luac lua5.4 lua`), each output loads (`luac -p`); else say so.
- The report shows `tar.lua` and `git.lua` output heads (first 30 lines each) and net lines.
