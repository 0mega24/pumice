---
title: pumice
description: A POSIX shell you can live in.
template: splash
hero:
  title: A POSIX shell you can live in.
  image:
    file: ./img/banner.svg
    alt: pumice
  actions:
    - text: Install
      link: install/
      icon: right-arrow
    - text: Getting started
      link: getting-started/
      variant: minimal
---

pumice runs your scripts unchanged, speaks the bash and zsh you already type, and comes set up like fish. The
program is called `psh`.

![psh at a prompt: a marked typo, a suggestion from history, Tab completion, job control and a history
search](img/interactive.gif)

## Install in one line

```sh
nix run github:0mega24/pumice#psh-full
```

No Nix? [Install](install.md) has the deb, rpm and AUR packages and the static tarballs.

## What you get

<div class="cards">
  <a href="interactive.md"><strong>Interactive</strong>
    Highlighting, suggestions, Tab menus, emacs and vi keys and job control. No plugin to install.</a>
  <a href="scripting.md"><strong>Scripts</strong>
    A valid POSIX script gives the same result as in dash. <code>--posix</code> turns every extension off.</a>
  <a href="scripting.md#bash"><strong>bash and zsh habits</strong>
    Arrays, <code>[[ ]]</code>, <code>${v//a/b}</code> and zsh globs with qualifiers work as you type them.</a>
  <a href="data.md"><strong><code>|&gt;</code> data</strong>
    Tables, JSON, CSV and SQL after <code>|&gt;</code>. The plain <code>|</code> stays a byte pipe.</a>
  <a href="agent.md"><strong>Agent mode</strong>
    Strict defaults, errors as JSON lines, a trace of each command, timeouts and output limits.</a>
  <a href="restricted.md"><strong>Restricted</strong>
    A root-owned list of what may run, with Landlock, seccomp and namespaces below it.</a>
</div>

## A taste

Your POSIX and your bash both run:

```console
$ psh -c 'x=foobar; echo "${x#foo} ${x%bar} $((6*7))"'
bar foo 42
$ psh -c 'a=(one two three); echo "${a[@]:1}"; v=banana; echo "${v//a/o}"'
two three
bonono
```

Data has its own operator, so `sort` is still `/usr/bin/sort`:

```console
$ open sales.csv |> sql "select region, sum(total) as total from it group by 1"
╭───┬────────┬───────╮
│ # │ region │ total │
├───┼────────┼───────┤
│ 0 │ east   │   310 │
│ 1 │ north  │   215 │
│ 2 │ south  │    75 │
╰───┴────────┴───────╯
```

And a program that drives the shell gets errors it can parse:

```console
$ psh --agent -c 'false'
{"col":1,"command":"false","kind":"status","line":1,"message":"exit status 1","status":1,"type":"error"}
```

## What pumice is not

- It is not a bash or zsh clone. It runs the bash and zsh syntax that shell configs and scripts use most, not every
  option of those shells. [Scripting](scripting.md#what-does-not-work) lists what is missing.
- It is not fish. The setup feels like fish, but the language is POSIX.
- It does not change `|`. Structured data comes only after `|>`.

## Where to start

1. [Install](install.md) psh and make it your login shell.
2. [Getting started](getting-started.md): write the starter config and learn which file does what.
3. [The interactive shell](interactive.md): the keys and the menus.
4. [The Lua API](config/lua.md) when you want to change something.

`man psh` lists every option.
