# pumice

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
