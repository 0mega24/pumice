# builtin

`builtin [name [argument...]]`

Runs the built-in `name` with the arguments, with no search for a function, alias or program of that name; exits 1 when `name` is no built-in.

## Examples

```console
$ echo() { :; }; builtin echo hi
hi
```
