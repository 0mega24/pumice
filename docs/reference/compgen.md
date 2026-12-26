# compgen

`compgen [-abcdefgjksuv] [-o o] [-A a] [-W w] [-F f] [-C c] [-X x] [-P p] [-S s] [word]`

Writes the completions that the options give for `word`, one on each line, as `complete` with the same options offers them.

| Option | Meaning |
|---|---|
| `-a` | Aliases. |
| `-b` | Built-ins. |
| `-c` | Commands. |
| `-d` | Directories. |
| `-e` | Exported variables. |
| `-f` | Files. |
| `-g` | Groups. |
| `-j` | Jobs. |
| `-k` | Reserved words. |
| `-s` | Services. |
| `-u` | Users. |
| `-v` | Variables. |
| `-o o` | A completion option, such as `dirnames` or `plusdirs`. |
| `-A a` | An action by name, such as `file` or `directory`. |
| `-W w` | The words of `w`. |
| `-F f` | The words that the function `f` puts in `COMPREPLY`. |
| `-C c` | The lines that the command `c` writes. |
| `-X x` | Removes the words that match the pattern `x`. |
| `-P p` | Adds `p` before each word. |
| `-S s` | Adds `s` after each word. |

## Examples

```console
$ compgen -W 'apple banana avocado' a
apple
avocado
```

```console
$ compgen -b | grep ^unal
unalias
```
