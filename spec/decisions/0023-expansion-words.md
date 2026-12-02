# 0023: Expanded words and quote tracking

Status: accepted, 2026-11-16

## Context

XCU 2.6 expands a word in steps: tilde, parameter, command substitution and arithmetic; then field
splitting; then pathname expansion; then quote removal. Each later step must know where each character came
from:

- Field splitting acts only on the results of unquoted expansions. Literal text is never split:
  `IFS=x; echo axb` prints `axb`.
- Pathname expansion and pattern matching (`case`, `${v#pat}`) treat a quoted `*`, `?` or `[` as a plain
  character.
- `""` gives one empty field. An unquoted expansion that is empty gives no field.
- `"$@"` gives one field for each positional parameter, also inside other text (`"a$@b"`), and no field when
  there are none.

The tree of 0021 already removes the quotes from the text: `WordPart` knows which parts were quoted. The
values that expansions make (variables, command output, file names) are bytes, not always UTF-8.

## Options

Byte type for values:

| Option | Notes |
|---|---|
| `Vec<u8>` | Holds any file name and any command output. Character operations (`${#v}`, `?`) decode UTF-8 when needed. |
| `String` | Easy API, but a non-UTF-8 file name or output can not be stored. |

Quote tracking in an expanded field:

| Option | Notes |
|---|---|
| A. List of pieces: `Vec<(bytes, origin)>` | Clear and typed. Split and glob must walk pieces and join them; more allocations. |
| B. Bytes plus a parallel origin mask, one entry per byte, in one type with private fields | Index-based split and match. The two vectors must stay the same length; the type's methods enforce it. |
| C. Marker bytes in the string (dash `CTLESC`, `CTLQUOTEMARK`) | Fast and proven, but marker bytes collide with real data, and the code is hard to read and test. |

## Decision

- Values are `Vec<u8>` (`OsString` at the process edge). Source text stays `&str` (0021).
- Option B. An expanded field is `Field { bytes: Vec<u8>, origin: Vec<Origin>, quoted_part: bool }` with
  private fields. `Origin` has three values:
  - `Quoted`: from quotes, a backslash or a tilde result. Not split, not a pattern character.
  - `Literal`: unquoted text from the source. Not split, can be a pattern character.
  - `Expanded`: from an unquoted expansion. Split, can be a pattern character.
- `quoted_part` is true when the word had any quoted part, so `""` and `"$empty"` keep one empty field.
- `"$@"` and `"$*"` (and `$@` unquoted) give field breaks directly in the first step; field splitting then
  runs on `Expanded` bytes only.
- One entry: `expand(shell, word, Mode)`. `Mode::Fields` runs all steps (command words, `for` words).
  `Mode::Single` runs the first step and quote removal only (assignments, here-document bodies, `case`
  subject, redirection targets in a script). `Mode::Pattern` keeps the origin mask for the matcher (`case`
  patterns, `${v#pat}`).
- Quote removal is the last step: drop the mask and keep the bytes.
- The pattern matcher and the directory walk for pathname expansion are own code in `psh`. No glob crate,
  because none takes a quote mask.

## Consequences

- One type (`Field`) holds the invariant; tests for it are small and kill mutants fast.
- Two bytes of memory for each byte of an expanded word. Words are short; this is not a cost that counts.
- dash counts bytes, yash counts characters for `${#v}` in a UTF-8 locale. Own tests for multibyte text must
  be recorded from yash (0020).
- The bare executor brief uses only `Literal` and `Quoted` origins; later briefs add `Expanded`.
- A character is a UTF-8 character; a byte that is not valid UTF-8 is one character (bash). In the C
  locale a character is a byte: the first non-empty of `LC_ALL`, `LC_CTYPE` and `LANG` is `C` or
  `POSIX`, or none is set (as in bash). The shell keeps this as a flag that follows those variables.
