# complete

`complete [-abcdefgjksuvprDEI] [-o o] [-A a] [-W w] [-F f] [-C c] [-X x] [-P p] [-S s]`

Sets or shows the completion of a command in the form of bash. The form `complete [--from-help c]` writes a generated spec of the flags in the output of `c --help`.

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
| `-p` | Shows the completions as `complete` commands. |
| `-r` | Removes the completions. |
| `-D` | The default completion. |
| `-E` | The completion of an empty line. |
| `-I` | The completion of the first word. |
| `-o o` | A completion option, such as `filenames` or `nospace`. |
| `-A a` | An action by name, such as `file` or `directory`. |
| `-W w` | The words of `w`. |
| `-F f` | The words that the function `f` puts in `COMPREPLY`. |
| `-C c` | The lines that the command `c` writes. |
| `-X x` | Removes the words that match the pattern `x`. |
| `-P p` | Adds `p` before each word. |
| `-S s` | Adds `s` after each word. |

## Examples

```console
$ complete -W 'a b' foo; complete -p foo
complete -W 'a b' foo
```
