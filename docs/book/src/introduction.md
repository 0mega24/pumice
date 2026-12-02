# Introduction

pumice is a POSIX shell written in Rust, made to be the shell you log in with every day. The program is called `psh`.

Three promises shape it:

- **Your scripts just run.** A valid POSIX script gives the same result as in dash. Everything extra can be turned
  off with `--posix`.
- **Your habits come along.** bash arrays, `[[ ]]`, `${v//a/b}` and zsh globs with qualifiers work as you type them.
- **It is set up out of the box.** Highlighting, suggestions, Tab menus, emacs and vi keys, job control and shared
  history need no plugin.

```sh
$ psh -c 'x=foobar; echo "${x#foo} ${x%bar} $((6*7))"'
bar foo 42
```

## What pumice is not

- It is not a bash or zsh clone. It reads the syntax of a daily `.zshrc` and of the scripts in the wild, not every
  option of those shells. [Scripting](scripting.md) lists what is missing.
- It is not fish. The setup feels like fish, but the language is POSIX.
- It does not change `|`. The pipe is always a byte pipe, so `sort` is still `/usr/bin/sort`. Structured data
  comes only after `|>`.

## The modes

| Mode | How you get it | What it reads |
|---|---|---|
| Interactive | `psh` at a terminal, or `psh -i` | `~/.profile` (login), `~/.pshrc`, `config.lua` |
| Script | `psh file`, `psh -c '...'`, a pipe | `~/.pshrc` up to its guard; never `config.lua` |
| Agent | `psh --agent` | No startup file and no plugin |
| Restricted | a root-owned profile | Only the root-owned policy files |

This book covers the first two. The agent and restricted modes, the data pipeline, plugins and the control socket
are in the second part of the book (the entries with no page yet in the table of contents).

## Where to start

1. [Install](install.md) psh and make it your login shell.
2. [Getting started](getting-started.md): write the starter config and learn which file does what.
3. [The interactive shell](interactive.md): the keys and the menus.
4. [The Lua API](config/lua.md) when you want to change something.

The [README](https://github.com/0mega24/pumice#readme) has the highlights with recordings, and `man psh` lists
every option.
