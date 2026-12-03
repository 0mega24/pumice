# 0055: row sources for `|>`: ls, ps, history, env

Status: accepted, 2026-12-02.

## Context

Only `open FILE` could start a data pipeline. In the trial the user wants tables from everyday commands:
`ls |> where size > 1000000 |> sort-by modified`. The user also keeps their own `ls` (a function that prints with
eza), and that must stay as it is at the prompt.

## Decision

- Four names start a pipeline when `|>` is the first join, as `open` does: `ls`, `ps`, `history`, `env`. Behind the
  `data` feature only.
- Columns:
  - `ls [-a] [PATH...]`: `name`, `type` (`file`, `dir`, `link`, `other`), `size` (bytes), `modified` (Unix seconds:
    the data layer has no date type), `mode` (`rwxr-xr-x`). Sorted by name. A file or link PATH gives its own row;
    a link is not followed.
  - `ps`: `pid`, `ppid`, `name`, `state`, `rss` (bytes), `cpu` (seconds), from `/proc`. Linux only.
  - `history`: `cmd`, `cwd`, `exit`, `when` (Unix seconds), `ms`, from the history file. Oldest first.
  - `env`: `name`, `value` of the exported variables, sorted by name.
  - A table shows a whole number in `modified` or `when` as an age (`now`, `N min ago`, `N h ago`, `N days ago`, else
    the UTC date); the value stays Unix seconds.
- Before `|>` the source name wins over a function and over an alias of the same name. Without `|>`, nothing
  changes. After `|>` (or after `|`), `ls` is the program as before.
- `command ls |> ...` keeps the old meaning (the bytes of the program): this is the way out. `|` stays a byte pipe
  (0004); only the meaning of a source name before `|>` changes.
- Restricted mode: `ls` reads only listed paths, as `open`; `history` has no file there, so no rows; `ps` and `env`
  are refused, because no profile lists what they read.

## Left out

`sys`, `du`, human sizes (a table formatter can do it), `ls -l` options, sources in the middle of a pipeline.

## Consequences

- An alias of a source name is skipped when the text after it has `|>` as its first operator. An operator inside a
  quoted word of that text ends the look early and keeps the alias.
- A Lua data command named like a source is shadowed at the start of a pipeline, not after `|>`.
