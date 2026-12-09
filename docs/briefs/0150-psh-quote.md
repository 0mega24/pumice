# 0150: one shell-quote helper, `psh.quote` (psh-quote)

bd: psh-64x.7

## Goal

The same `local function quote(text)` (shell single-quote of one word) is copied in about 15 shipped spec and
integration files. Add one public Lua function `psh.quote(text)` in `crates/psh/src/prelude.lua`, make every copy
use it, and delete the copies. No user-visible behavior changes, except the new documented function.

## Files to read

- AGENTS.md; `docs/research/completions-plan.md` (Worker rules).
- `crates/psh/src/prelude.lua` (the `psh` table; `psh.args.from` already quotes `$FLAG` the same way: use the new
  function there too).
- Every copy: `rg -n 'local function quote' crates/psh`. Some copies wrap the `gsub` in parentheses and some do not;
  both give the same text.
- `docs/book/src/config/lua.md` (add `psh.quote` near `psh.run`), and how the docs table / generated pages name the Lua
  API (`make docs`, `crates/psh/tests/docs.rs`), if it lists `psh.*` keys.

## Design

- `psh.quote(text)`: `"'" .. text:gsub("'", "'\\''") .. "'"` with the extra value of `gsub` dropped. A non-string
  argument is an error with the message style of the other `psh.*` functions.
- Replace each copy with `psh.quote`; delete the local function. `psh.args.from` uses it for `$FLAG`.
- No other change in those files.

## Tests

Red first: one row in the existing Lua table test of the prelude functions (find it with
`rg -n "psh.args.flag" crates/psh/tests`) that calls `psh.quote("it's")` and expects `'it'\''s'`, and one for a
non-string argument. The existing rows of each changed spec and integration prove the rest.

Budget: net negative (about +15, -60).

## Done when

- The red row failed because `psh.quote` did not exist, and is green now.
- `rg -n 'local function quote' crates/psh` finds nothing.
- The gate of the Worker rules passes; the branch `psh-quote` is pushed; the report is written.
