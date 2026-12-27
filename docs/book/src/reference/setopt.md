# setopt

`setopt [name...]`

Turns on each zsh option `name`, or lists the options that are on. A name can have upper case and `_`, and `no` before it turns the option off.

| Option | Meaning |
|---|---|
| `errexit, unset, xtrace, glob, clobber, exec, allexport, notify, verbose, ignoreeof, monitor, hashcmds, vi, emacs, pipefail` | The options of `set -o`, by their zsh names: `unset`, `glob`, `clobber` and `exec` are the opposites of `nounset`, `noglob`, `noclobber` and `noexec`. |
| `autocd, autopushd, pushdignoredups, pushdsilent, pushdminus, pushdtohome` | The directory options of zsh. |
| `nullglob, globdots, caseglob, kshglob, nomatch` | The glob options of zsh: the same as the bash options `nullglob`, `dotglob`, `nocaseglob` (the opposite), `extglob` and `failglob`. |
| `localoptions, localtraps` | In a function: its end puts the options, or the traps, back. |
| `histignoredups, histignorespace, histreduceblanks` | The history options of zsh. |
| `appendhistory, incappendhistory, sharehistory` | Always on: psh adds each command to the history file at once. |

## Examples

```console
$ setopt nullglob; echo *.none end
end
```

```console
$ setopt autocd; setopt | grep autocd
autocd
```
