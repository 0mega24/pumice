# 0026: Aliases

Status: accepted, 2026-11-20.

## Context

XCU 2.3.1: when a word in command name position is an unquoted, valid alias name, the shell replaces
it with the alias value before it parses on. The value can contain any syntax (`alias x='if true;
then'`). When the value ends with a blank, the next word is also checked. An alias is not substituted
again inside its own value (no recursion). A new alias takes effect at the next complete command,
because the shell parses a complete command before it runs it (dash: `alias x=y; x` on one line does
not use `x`).

`psh-syntax` keeps no shell state and stays lossless (0009): the tokens join to give back the input,
and every span points into the text that the caller gave. A value that the parser reads from another
string than `src` breaks the spans.

## Decision

- `parse_next(src, offset, alias)` takes a lookup `alias: &dyn Fn(&str, usize, bool) -> bool`. The
  parser calls it for each word of a simple command, and for each word place of `for`, `case`,
  redirections and function definitions, that is one unquoted literal (no quotes, no `$`, no
  backslash): with the word text, its start offset, and true for the command name. A reserved word
  that the grammar expects at that place is not looked up. `parse` (highlighting) gives no lookup.
- When the lookup gives true, the parser stops at once with no syntax error, and `NextCommand.alias`
  gives the span of the word. `command` is `None`.
- The run loop (`script.rs`) replaces the span in `src` with the alias value and calls `parse_next`
  again from the same offset. So the tree and the tokens are lossless for the text that the parser
  read; the tree records no alias use. Function bodies keep that text, as they keep `src` now.
- The run loop keeps the substituted ranges: alias name, start, end, and if the value ends with a
  blank. It moves the ranges after a later replacement in the same text, and drops ranges that end
  before the next command.
- The lookup gives true when the name is an alias and no range of that name contains the offset (no
  recursion; `alias a=b b=a` runs `a`), and one of these is true: the word is the command name, or
  the word starts after only blanks after the end of a range whose value ends with a blank, or the
  word is the first word of a value. The parser does not know about values or ranges.
- Reserved words win: a word that the parser takes as a reserved word is not looked up.
- `alias` and `unalias` are regular built-ins; the table is `Shell.aliases: HashMap<Vec<u8>, Vec<u8>>`.
  A subshell gets a copy.

## Consequences

- `psh-syntax` gets one new parameter and one new field. The tree types do not change.
- Each substitution copies the rest of `src` once. Aliases in scripts are rare, so this is fine.
- A value with a newline moves the line numbers of later diagnostics in that text.
- Aliases in backquotes are not substituted (the inner parser of a backquote has no lookup). dash
  substitutes them.
- A `$(...)` has no lookup in the parser. When the shell has aliases, it reads the text of the
  substitution again at run time, so it gets the aliases of that time (yash, POSIX mode). dash and
  yash outside POSIX mode read it with the function body. The line numbers of its diagnostics then
  count from the start of the text.
