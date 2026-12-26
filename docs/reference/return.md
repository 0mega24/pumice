# return

`return [n]`

Ends a function, or a file that `.` runs, with status `n` or the status of the last command.

## Examples

```console
$ f() { return 4; }; f; echo $?
4
```
