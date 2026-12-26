# .

`. file [argument...]`

Runs the commands of `file` in the current shell; a `file` with no `/` is searched in `PATH`. The arguments, a bash form, are the positional parameters while it runs.

## Examples

```console
$ echo 'echo hi $1' > f; . ./f there
hi there
```
