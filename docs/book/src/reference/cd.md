# cd

`cd [-LPeq] [dir]`

Changes the working directory to `dir`, or to `HOME` without one.

| Option | Meaning |
|---|---|
| `-L` | Keeps symbolic links in `PWD` (the default). |
| `-P` | Resolves symbolic links in `PWD`. |
| `-e` | With `-P`, exits 1 when the new `PWD` is not known. |
| `-q` | Runs no `chpwd` hook (zsh); not in posix mode. |

## Examples

```console
$ cd /tmp && pwd
/tmp
```
