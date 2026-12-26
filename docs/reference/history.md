# history

`history import zsh|bash|fish [file]`

Adds the entries of a zsh, bash or fish history file to the history of psh; by default it reads `~/.zsh_history`, `~/.bash_history` or the history file of fish. In a `|>` pipeline, `history` is the data command that gives the entries as rows.

## Examples

```console
$ printf ': 1700000000:0;ls -l\n: 1700000001:0;make\n' > h; XDG_DATA_HOME=$PWD history import zsh h
imported 2
```
