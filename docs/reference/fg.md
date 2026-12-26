# fg

`fg [job]`

Continues a job, the current one by default, in the foreground and waits for it; it needs job control (`set -m`).

## Examples

```console
$ set -m; (exit 3) & fg; echo $?
(exit 3)
3
```
