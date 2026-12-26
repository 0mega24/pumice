# fc

`fc [-lnrs] [-e editor] [old=new] [first [last]]`

Lists commands of the history, or edits them and runs them again; only an interactive shell keeps a history. `first` and `last` are numbers, negative from the end, or the start of a command.

| Option | Meaning |
|---|---|
| `-l` | Lists the commands, the last 16 by default, with their numbers. |
| `-n` | With `-l`, no numbers. |
| `-r` | Reverse order. |
| `-s` | Runs `first`, the last command by default, again with no editor, after each `old=new` change. |
| `-e editor` | The editor to edit the commands in; `FCEDIT`, else `ed`, by default. |

## Examples

```console
$ fc -l 2>/dev/null || echo 'no history'
no history
```
