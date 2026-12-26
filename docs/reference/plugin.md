# plugin

`plugin add source [tag] | update [name...] | remove name... | list`

Installs, updates, removes or lists the plugins of the user, which are git clones that a lock file pins to a commit; not in restricted mode.

| Option | Meaning |
|---|---|
| `add source [tag]` | Clones the git repository `source`, such as `github.com/user/repo`, at `tag` or at its default branch, and adds it to the lock file. |
| `update [name...]` | Updates the plugins `name`, or all of them. |
| `remove name...` | Removes the plugins `name` and their clones. |
| `list` | Writes a line for each plugin: its name, its commit and its source; `local` for a plugin in a folder. |

## Examples

```console
$ XDG_CONFIG_HOME=$PWD XDG_DATA_HOME=$PWD plugin list | wc -l
0
```
