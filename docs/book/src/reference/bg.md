# bg

`bg [job...]`

Continues each job, the current one by default, in the background; it needs job control (`set -m`).

## Examples

```console
$ set -m; true & bg
[1] true
```
