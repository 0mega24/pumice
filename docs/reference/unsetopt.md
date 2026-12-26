# unsetopt

`unsetopt name...`

Turns off each zsh option `name`; the names are those of `setopt`.

## Examples

```console
$ setopt nullglob; unsetopt nullglob; echo *.none
*.none
```
