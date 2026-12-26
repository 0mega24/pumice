# command

`command [-p] [-v|-V] name [argument...]`

Runs the built-in or program `name` with no search for a function or alias, or says how `name` is read.

| Option | Meaning |
|---|---|
| `-p` | Searches a default `PATH` that finds the standard utilities. |
| `-v` | Writes the path of `name`, or its name for a built-in, function or alias. |
| `-V` | Writes in words how `name` is read. |

## Examples

```console
$ echo() { :; }; command echo hi
hi
```

```console
$ command -V cd
cd is a shell builtin
```
