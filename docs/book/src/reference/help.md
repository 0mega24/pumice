# help

`help [-s] name...`

Shows the usage of each command `name`, then its summary and options.

| Option | Meaning |
|---|---|
| `-s` | Only the usage line. |

## Examples

```console
$ help -s cd
cd: cd [-LPeq] [dir]
```

```console
$ help pwd
pwd: pwd [-LP]
Shows the working directory.
  -L  The logical path, with symbolic links (the default).
  -P  The physical path, with no symbolic links.
```

```console
$ help nope 2>/dev/null; echo $?
1
```
