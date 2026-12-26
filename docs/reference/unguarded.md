# unguarded

`unguarded [name [argument...]]`

Runs the command `name`, and all that it runs, with no check by the guard of `set -o guard`.

## Examples

```console
$ set -o guard; unguarded echo ok
ok
```
