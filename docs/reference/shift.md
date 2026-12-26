# shift

`shift [n]`

Removes the first `n` positional parameters, 1 by default.

## Examples

```console
$ set -- a b c; shift; echo "$@"
b c
```
