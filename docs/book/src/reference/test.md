# test

`test expression`

Exits 0 when `expression` is true, 1 when it is false and 2 for an error.

| Option | Meaning |
|---|---|
| `-e f` | `f` exists; `-f`, `-d`, `-L` or `-h`, `-p`, `-S`, `-b`, `-c`: it is a regular file, directory, symbolic link, FIFO, socket, block or character device. |
| `-r f, -w f, -x f` | `f` is readable, writable, executable. |
| `-s f` | `f` is not empty. |
| `-u f, -g f, -k f` | `f` has the set-user-ID, set-group-ID, sticky bit. |
| `-t fd` | `fd` is a terminal. |
| `-n s, -z s` | `s` is not empty, is empty; `s` alone is the same as `-n s`. |
| `s1 = s2, s1 != s2` | The strings are equal, are not; `==` is `=` (bash). |
| `s1 < s2, s1 > s2` | `s1` sorts before, after `s2`, byte by byte. |
| `n1 -eq n2` | The integers are equal; also `-ne`, `-lt`, `-le`, `-gt`, `-ge`. |
| `f1 -nt f2, f1 -ot f2, f1 -ef f2` | `f1` is newer, older than `f2`, or the same file. |
| `-v name` | The variable `name` is set (bash; not in posix mode). |
| `-o name` | The shell option `name` is on (bash; not in posix mode). |
| `! e, e1 -a e2, e1 -o e2, ( e )` | Not, and, or (`-a` first), and a group. |

## Examples

```console
$ test -d / && echo dir
dir
```

```console
$ test 2 -lt 10; echo $?
0
```

```console
$ test abc = xyz; echo $?
1
```
