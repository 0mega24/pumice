# umask

`umask [-S] [mode]`

Sets the file mode creation mask to `mode`, octal or symbolic as for `chmod`, or shows it.

| Option | Meaning |
|---|---|
| `-S` | Shows the mask in symbolic form, such as `u=rwx,g=rx,o=`. |

## Examples

```console
$ umask 027; umask
0027
```

```console
$ umask 027; umask -S
u=rwx,g=rx,o=
```
