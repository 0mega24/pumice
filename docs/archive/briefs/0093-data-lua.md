# 0093: data commands written in Lua (M6 D4)

bd: psh-fz2.2 (epic psh-fz2), psh-jc9

## Goal

`psh.data` (0004, 0010): Lua sees the values of a data pipeline. The user chose the scope: data commands written in Lua.

```lua
-- config.lua
psh.data.command("top", function(rows, args)
  local n = tonumber(args[1]) or 5
  table.sort(rows, function(a, b) return (a.size or 0) > (b.size or 0) end)
  return { table.unpack(rows, 1, n) }
end)
```

```sh
open files.json |> top 3 |> select name size
```

Before you write code, write decision record `spec/decisions/0051-data-lua.md` and commit it alone (`docs(spec)`). It
records the API and the rules below, and why.

Second part, in its own commit: psh-jc9. `to csv` and `to tsv` write DEL, C1 and C0 controls raw when standard output is a
terminal. Escape them on a terminal as the table and terminal JSON do since PR 87 (`shown` and the terminal JSON helper in
`data.rs`), and leave the bytes unchanged for a pipe or a file.

## Design (the decisions for 0051)

1. **API.** `psh.data.command(name, fn)`, in the `data` build only. In the minimal build, `psh.data` is `nil`. It can be
   called at startup like `psh.command`. While config runs, follow the same staged path (`host.staged`) so a failing
   config leaves no half state. A name of a built-in data command (`from`, `where`, `sql` and the others) is an error.
2. **Where it runs.** Only in interactive mode, because Lua runs only there (0003). After `|>`, a command whose first word
   is the name of a Lua data command is a data stage, the same as a built-in one: `data::is_command` must also look up
   the names that Lua registered (put them on `Shell` next to `sh.commands`, through `host.call`, as `psh.command`
   does). In script mode and `--agent` there are no such names, so the word runs as a normal command.
3. **Call.** `fn(rows, args)`. `rows` is the input value converted with the existing `helper::from_json` (a table is an
   array of records, JSON `null` is `nil`). `args` is the list of operand strings. With no input (the stage is first),
   `rows` is an empty table.
4. **Result.** The return value is converted with the existing `helper::to_json`. `nil` means no rows (an empty list).
   A Lua error or a value that cannot be JSON (a function, deep nesting) is the error of a data command (0047):
   `<name>: <message>`, status 1, no values to the next stage.
5. **Column order.** A Lua table has no key order. In each output record, the keys that the input columns have come
   first, in the input order. Other keys come after them, sorted by name. So `rows` that come back with only changed
   values show the same columns as before.
6. **Highlight.** A Lua data command name after `|>` is highlighted as a data command (`assist.rs`).
7. **Checklist.** Fill the Proof cell of the D4 line (`psh.data`) in `docs/v1-checklist.md`.

Not in D4 (YAGNI): `psh.data.from` and `psh.data.to` (the user did not choose them), a time limit for the function,
streaming, data commands from plugins other than through config.

## Red first

The interactive test rows (`crates/psh/tests/interactive.rs`, the table and helpers it has, data build) or the data tests,
whichever already runs a pty with config and the `data` feature. Write the rows, see them fail, then write the code:

- The `top` example above: rows in, sorted rows out, `select` after it.
- Column order: a function that changes a value keeps the input columns. A new key comes after them.
- `nil` result gives no rows. A Lua error gives `name: ...`, status 1, and the next stage gets nothing.
- The name of a built-in data command is refused at `psh.data.command`.
- Script mode: `psh -c '... |> top'` does not find `top` as a data command.
- psh-jc9: `to csv` of a value with `\x1b` and `\x7f` on a terminal shows escapes. The same to a pipe keeps the bytes.

## Budget

About 150 source lines and 120 test lines, net. If you go over, stop and ask the user with the numbers. The user accepts up
to +20% for fixes that a review finds.

## Files to read

- AGENTS.md, docs/review.md, spec/decisions/0003, 0004, 0006, 0007, 0010, 0047, 0048.
- `crates/psh/src/prelude.lua` (`psh.command`, `host.staged`), `crates/psh/src/lua.rs` (`command`, the `"command"`
  call), `crates/psh/src/helper.rs` (`to_json`, `from_json`), `crates/psh/src/data.rs` (`is_command`, `run`, `query`,
  `shown`), `crates/psh/src/builtin.rs` (the data stage dispatch), `crates/psh/src/assist.rs` (`is_data_command`).

## Your role: one worker on dev-02

One worker, in the `tdm` space `data-lua` on dev-02, branch `data-lua`. Start no other agents. Commit and push the branch
at each green step. Never push `main`. Do not run `bd sync` and do not write to bd. Write your report to
`~/reports/build-data-lua.md`, then stop. Ask questions for the user in this terminal, one at a time. No other worker runs.

## Constraints

- No new crate, no new crate feature, no flake input. No `pub` beyond `pub(crate)`. Use `#[expect]` with a reason, never
  `#[allow]`. Reuse `helper::from_json` and `helper::to_json`. Do not write a second conversion.
- Script mode never reads `config.lua` (0003). `--agent` reads no startup file (0012). Restricted mode is unchanged.
- The minimal build must build and pass, and must have no `psh.data`.
- Mutants: zero missed in the critical modules that the diff touches (`.cargo/mutants.toml`).
- Never print the environment or a secret. Never use `sudo`. Never use `pkill -f`. Put scratch folders in `mktemp -d` only.
- Do not edit AGENTS.md, docs/progress.md, docs/model-routing.md, docs/roadmap.md, the Makefile, `.config/` or `.github/`.
- If a check fails twice, stop and ask the user in this terminal.

## Done when

- On branch `data-lua`, on dev-02, once:
  `flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"` and
  `nix build .#psh` pass, and the branch is pushed.
- `make posix` and `make compat` run once at the end. The report gives the counts.
- The report gives the red and green rows, the net source and test lines, and the real output of the `top` example on a
  terminal.
