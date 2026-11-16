# 0004: Structured data with the `|>` pipeline

Status: accepted, 2026-11-15

## Context

nushell-style tables and SQL are useful. But nushell changes `|` and command names, which breaks POSIX scripts.
The feature must be optional and must not change other parts of the shell.

## Decision

- `|` is always a POSIX byte pipe. No exceptions.
- `|>` starts a structured stage. After `|>`, a command name is found in the data commands first, then as usual.
  Thus `where`, `sort-by` and `select` never hide `/usr/bin/sort` or other `PATH` commands.
- Between two data stages, values move in memory.
- The output of the last data stage depends on its destination:
  - Terminal: a table.
  - File or `|`: JSON lines. `to csv`, `to tsv`, `to json` select a different format.
- Data commands work in script mode, so `psh -c 'open x.csv |> sql "..."'` works from any other shell.
- Lua sees the same values as `psh.data`.

Examples:

```sh
ps aux |> from ssv |> where cpu > 10 |> sort-by mem
open sales.csv |> sql "select region, sum(total) from it group by 1"
cat log.json |> from jsonl |> select ts level |> to csv | gzip > out.gz
```

Build:

- Part of v1 (0019). Cargo feature `data`, off by default.
- Nix packages `psh` (minimal) and `psh-full` (with `data`).
- SQL engine: SQLite through `rusqlite` with `bundled` (about 1 MB). Polars or DuckDB can come later as a plugin.

POSIX deviation:

- `a |> b` is valid POSIX now (pipe into an empty command that creates file `b`). `--posix` turns `|>` off and
  restores the POSIX meaning.

## Consequences

- The parser has a `|>` token only when the `data` feature is built and `--posix` is not set.
- Without the feature, `|>` gives a clear error: "structured pipelines need a psh built with `data`".
