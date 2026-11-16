# 0021: Syntax tree and parse errors

Status: accepted, 2026-11-16

## Context

`psh-syntax` serves three users: the executor, the highlighter and autosuggestions (each key press), and the
restricted mode check of `SSH_ORIGINAL_COMMAND` (0013). 0009 requires a lossless lexer that accepts incomplete
input. Shell token recognition depends on parser context: reserved words, `IO_NUMBER`, assignment words and
here-document bodies.

## Options

| Option | Lossless | Work | Executor use |
|---|---|---|---|
| Lossless tokens plus typed tree with byte spans | Yes, through the tokens | Medium | Direct |
| Concrete syntax tree (green/red tree, rowan style) | Yes, in the tree | High | Needs a typed layer on top |
| Typed tree only, no tokens | No | Low | Direct |

## Decision

Lossless tokens plus a typed tree.

- The parser drives the lexer and classifies tokens in context. The token list (kind and byte range) covers
  the input with no gap and no overlap, blanks, comments and line continuations included.
- The tree is typed enums and structs. Each node has a byte span. The tree does not hold blanks or comments.
- An entry gives the next complete command from a byte offset, because the shell reads and runs one complete
  command at a time (XCU 2.10). A syntax error after a command does not stop the commands before it.
- Command substitution `$(..)` is parsed into a nested program. Backquote text is parsed after backslash
  removal. Arithmetic `$((..))` keeps its raw text; the arithmetic parser belongs to the expansions.
- Errors: 1-based line and column (the column counts characters). Kind `Incomplete` when the input ends inside
  a construct (the shell shows PS2), else `Unexpected`. After `Unexpected`, the parser continues at the next
  newline at depth 0.
- A nesting depth limit gives an error, never a stack overflow.
- POSIX.1-2024 syntax is in scope, including `$'..'` and `;&` (0008). `|>` is not lexed until 0004 is built.

## Consequences

- Alias substitution (XCU 2.3.1) needs a change in the parser when the executor adds aliases.
- The highlighter uses the token kinds and needs no second lexer.
