# set

`set [-abCefhmnuvx] [+abCefhmnuvx] [-o name] [+o name] [--] [argument...]`

Turns shell options on with `-` or off with `+`, and makes the arguments the positional parameters; with no argument, shows the variables.

| Option | Meaning |
|---|---|
| `-a` | `allexport`: exports each variable that gets a value. |
| `-b` | `notify`: reports a background job that ends at once, not at the next prompt. |
| `-C` | `noclobber`: `>` does not overwrite a file. |
| `-e` | `errexit`: exits when a command fails. |
| `-f` | `noglob`: no pathname expansion. |
| `-h` | `hashall`: remembers the path of each command that it finds. |
| `-m` | `monitor`: job control, on by default in an interactive shell. |
| `-n` | `noexec`: reads the commands but does not run them. |
| `-u` | `nounset`: the expansion of an unset variable is an error. |
| `-v` | `verbose`: writes each input line to standard error as it is read. |
| `-x` | `xtrace`: writes each command to standard error before it runs. |
| `-o` | With no name, shows each option and its state; `+o` shows them as `set` commands. |
| `-o pipefail` | The status of a pipeline is that of its last command that failed. |
| `-o posix` | Posix mode: the bash and zsh forms and the data pipeline are off. |
| `-o guard` | Refuses a few commands that are wrong almost every time. |
| `-o vi` | The vi keys in the line editor. |
| `-o emacs` | The emacs keys in the line editor (the default). |
| `-o ignoreeof, -o nolog` | Accepted and shown, as POSIX names them; they change nothing. |
| `-o autocd, autopushd, pushdignoredups, pushdminus, pushdsilent, pushdtohome` | The zsh options of these names, as `setopt` sets them. |
| `-o dotglob, extglob, failglob, globstar, lastpipe, nocaseglob, nocasematch, nullglob` | The bash options of these names, as `shopt -s` sets them. |
| `--` | Ends the options; the arguments after it, also none, are the positional parameters. |

## Examples

```console
$ set -- a b c; echo $2
b
```

```console
$ set -f; echo *
*
```

```console
$ set -o | grep pipefail
pipefail        off
```
