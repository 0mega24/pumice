# eval

`eval [argument...]`

Joins the arguments with spaces and runs the result as commands in the current shell.

## Examples

```console
$ x=a; eval "$x=1"; echo $a
1
```
