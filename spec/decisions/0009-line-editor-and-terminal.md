# 0009: Own line editor and terminal protocols

Status: accepted, 2026-11-15

## Context

The interactive shell needs fish-level autosuggestions, highlighting, completion menus and abbreviations, and
modern terminal protocols. A line editor crate limits these features.

## Decision

The crate `psh-editor` is the line editor.

- Terminal mode: termios raw mode through the `nix` crate. The terminal is restored on exit, on suspend
  (`SIGTSTP`) and before each command runs.
- Input: legacy escape sequences, plus the kitty keyboard protocol when the terminal supports it (query with
  `CSI ? u`; push the flags at the prompt, pop them before a command runs).
- Rendering: the editor redraws only the lines that change. It handles wide characters, multi-line buffers and
  terminal resize (`SIGWINCH`).
- Semantic prompts: OSC 133 (A, B, C, D) around prompt, input and output. OSC 7 sends the cwd.
- Transient prompt: after Enter, the prompt is redrawn in its short form.
- Async prompt segments: slow segments run on worker threads. Results come back through a channel and an
  `eventfd`. The prompt draws at once and fills in late segments.
- Event loop: `poll` on the terminal, the `eventfd` and a signal pipe. No async runtime.
- Keymaps: emacs and vi. All actions are named, so Lua can bind them (0010).
- Highlighting and autosuggestions use the token stream of `psh-syntax`.

Contract for `psh-syntax`: the lexer must be lossless (the tokens give back the exact input) and must accept
incomplete input without failing, so it can run on each key press.

## Names in a prompt and in a message

A folder can come from an archive or a clone, so its name is data of a stranger. bash and zsh write it raw, from `\w`
and `%~` and from `$PWD` in `PS1`: a name can then set the title, write the clipboard or move the cursor. psh does not.

- The control characters (C0, DEL, C1) are escapes, as in a table: `\u{1b}`, `\n`. A byte 0x80 to 0x9f that is not UTF-8
  is `\x9b`. Other characters stay, so the width is the one that the editor counts.
- `%~`, `%/`, `%d`, `%c`, `%n`, `%M` and `%m` write names so, in a prompt and in `print -P`.
- A name comes into a prompt in other ways too: `$PWD`, a slice of it, `$(pwd)`, a variable that a hook set, a segment.
  Nothing in the finished text tells it from the text of the user. So psh looks at the folders: while the real current
  folder, `PWD`, `OLDPWD` or a folder of the stack has a control character in its name, it keeps only the newlines and the
  colors (SGR) of the finished `PS1`, `PS2`, Lua prompt and `PS4` on a terminal, and shows each other control character as
  an escape. A color reset ends the text, so a color or a conceal does not reach what the user types. The marks 0x01 and
  0x02 of readline go. The text of an async segment goes through the same filter when it arrives, because it can stay for
  a later prompt.
- In all other folders the text goes through unchanged. The editor leaves a stray control character out of the right
  prompt in every folder, as it did for the left one.
- The price: in such a folder, a title or a link that the user put in the prompt shows as text.
- No variable changes for a prompt. A command in it needs the real path, and a changed `PWD` can stay in `OLDPWD`.
- The messages of the shell, the trace, and the output of `cd`, `pwd`, `dirs`, `pushd`, `popd`, `jobs`, `fg` and `bg`
  have this form on a terminal only, with newlines and tabs as they are. A pipe or a file gets the real bytes.

Limits:

- Through `$PWD` and the other ways but `%~` and its like, a name can still color or hide the rest of its prompt and start
  a new row in it, so it can look like another prompt.
- Another name is not found, and is raw: one that a hook or a prompt function kept from an earlier folder, `$HOME`, or a
  file name that a command in the prompt lists, such as `$(ls -d e*)`.
- What a program or `echo` writes to the terminal itself is not covered.
- The `%` escapes come after the expansion, as in zsh: `$PWD` of a folder `%Sx` turns on reverse video. Colors only.

## Consequences

- A Lua state is not `Send`. An async segment written in Lua starts an external program (`psh.spawn`); the
  worker thread waits for it.
- Target: a redraw finishes in less than 16 ms for a 1000-character buffer (0017).
