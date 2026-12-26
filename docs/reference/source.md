# source

`source file [argument...]`

The same as `.`, but as it is no special built-in, an error in `file` does not end the shell.

## Examples

```console
$ echo 'echo hi $1' > f; source ./f there
hi there
```
