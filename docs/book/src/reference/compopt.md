# compopt

`compopt [-o|+o option]... [name...]`

Turns completion options on or off for each command `name`, or, with no name, for the completion that a completion function runs now.

| Option | Meaning |
|---|---|
| `-o option` | Turns `option` on: `bashdefault`, `default`, `dirnames`, `filenames`, `noquote`, `nosort`, `nospace` or `plusdirs`. |
| `+o option` | Turns `option` off. |

## Examples

```console
$ complete -W x foo; compopt -o nospace foo; complete -p foo
complete -o nospace -W 'x' foo
```
