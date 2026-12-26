# let

`let expression...`

Evaluates each arithmetic expression, as `(( ))` does, and exits 0 when the value of the last one is not 0; not in posix mode.

## Examples

```console
$ let x=2*3; echo $x
6
```

```console
$ let '1 > 2' || echo false
false
```
