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

## Consequences

- A Lua state is not `Send`. An async segment written in Lua starts an external program (`psh.spawn`); the
  worker thread waits for it.
- Target: a redraw finishes in less than 16 ms for a 1000-character buffer (0017).
