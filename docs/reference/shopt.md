# shopt

`shopt [-opqsu] [name...]`

Turns bash options on or off, or shows them; exits 1 when a named option is off.

| Option | Meaning |
|---|---|
| `-s` | Turns the options on; with no name, lists the options that are on. |
| `-u` | Turns the options off; with no name, lists the options that are off. |
| `-q` | Shows nothing: only the exit status tells. |
| `-p` | Shows the options as `shopt` commands. |
| `-o` | The names are those of `set -o`. |
| `dotglob, extglob, failglob, globstar, lastpipe, nocaseglob, nocasematch, nullglob` | The options of bash that psh has. |
| `cdable_vars, hostcomplete, localvar_unset, no_empty_cmd_completion, progcomp` | Names with a fixed value, for scripts that ask: `progcomp` is always on, the others always off. |

## Examples

```console
$ shopt -s nullglob; echo *.none end
end
```

```console
$ shopt nullglob
nullglob            	off
```

```console
$ shopt -p globstar
shopt -u globstar
```
