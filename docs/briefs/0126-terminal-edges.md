# 0126: terminal edge cases in one table

## Goal

The Num Lock bug (PR 132) showed a gap: no test sends a key the way a real terminal sends it with a lock key on, an
older encoding, or a split read. Add one table test that sends the same few actions (Up recalls history, Right
accepts the suggestion, Home, End, Delete, Ctrl-Right, a paste, Enter) in each terminal's encoding, and fix each
row that fails. A failing row is a bug: fix the editor, not the row.

## Files to read

- `crates/psh/tests/interactive.rs`: `type_`, `a_kitty_key_reaches_a_bind`, `kitty_keys_decode_to_the_keys_of_the_tables`,
  `a_terminal_that_answers_only_device_attributes_is_not_waited_for`, the paste rows of PR 127.
- `crates/psh/tests/common/mod.rs`: `Pty` (`start_as` with `TERM`, `send`, `expect`, `resize`, `finish`).
- `crates/psh-editor/src/lib.rs`: `read_key`, `strip_locks`, `kitty_key`, `query_kitty`, `read_paste`.
- `crates/psh-editor/src/keymap.rs`: the key table (`\x1b[A`, `\x1bOA`, `\x1b[1~`, `\x1b[7~`, `\x1b[H`, `\x1b[4~`, ...).
- `crates/psh-editor/src/screen.rs`: the `SIGWINCH` resize path.

## Rows (each row: a terminal setup, then keys in its encoding, then what the line or output must be)

1. kitty on (answer `\x1b[?1u`), Num Lock (`;129`), Caps Lock (`;65`), both (`;193`): Up, Right (suggestion),
   Home `\x1b[1;129H`, End, Delete `\x1b[3;129~`, Ctrl-Right `\x1b[1;133C`, a letter `\x1b[97;129u` gives `a`.
2. kitty on with an event type (`\x1b[1;129:1A`): psh pushes flag 1 only, so decide if this can come; if it can,
   it must work.
3. No kitty, legacy xterm (`TERM=xterm`, answers `CSI c` only): `\x1b[A`, `\x1bOA` (application mode), Home
   `\x1b[H` / `\x1bOH`, End `\x1b[F` / `\x1bOF`, Ctrl-Right `\x1b[1;5C`, Alt-B `\x1bb`.
4. Linux console and rxvt (`TERM=linux`, `TERM=rxvt-unicode`): Home `\x1b[1~` / `\x1b[7~`, End `\x1b[4~` /
   `\x1b[8~`, rxvt Ctrl-Right `\x1bOc`.
5. xterm `modifyOtherKeys` form `\x1b[27;5;97~` (Ctrl-A): works or is ignored without a stray character.
6. Split reads: an arrow sequence sent in two writes with a short pause (under the Esc wait); a UTF-8 letter split
   across writes; a paste whose `\x1b[201~` comes in a second write. Esc alone, then a pause, then `b`, is Esc then
   `b`, not Alt-B.
7. Terminal answers: no answer at all (the prompt comes after the wait), a part of the kitty answer, the answer after
   the first key.
8. Environment: `TERM=dumb` (no escape sequences in the output, keys still work), `TERM` unset, `NO_COLOR=1` (no SGR in
   the prompt or highlight), a 20-column window (a long line wraps and Up still recalls), `resize` while a line is typed
   (the line is drawn again, not lost).

Drop a row only if the terminal cannot send it; write the reason in the report.

## Constraints

- One table test (or one per group when the setup differs: kitty, legacy, environment), rows as data, through `Pty`
  and `type_`. No copied test bodies. Lean rules of AGENTS.md.
- Each step that types after a command waits for the next prompt (the lesson of PR 130): never send keys while a
  command runs.
- A fix goes to the cause in `psh-editor` (`read_key`, the keymap, `strip_locks`). No new module, option or flag.
- Do not change existing tests. If one blocks you, stop and say why.
- Budget: tests about 200 lines, fixes about 50. Over it: stop and say why.

## Done when

- `nix develop -c cargo nextest run -p psh --test interactive` passes 20 runs in a row for the new tests
  (`--run-ignored default -E 'test(/<name>/)'` in a loop), and `nix develop -c cargo nextest run -p psh-editor` passes.
- `make check MUTANTS_JOBS=8 BASE=origin/main` and `nix build .#psh` pass on the VM.
- The report lists each row: passed at once, or failed (the bytes seen) and the fix. Red and green for each fix.
  Net source and test lines.
