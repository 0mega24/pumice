# popd

`popd [+N|-N]`

Removes the top entry of the directory stack, makes its directory the working directory, and shows the stack.

| Option | Meaning |
|---|---|
| `+N` | Removes entry `N` of `dirs`, counted from 0 at the left, and keeps the working directory. |
| `-N` | The same, with `N` counted from the right. |

## Examples

```console
$ mkdir a b; pushd a >/dev/null; pushd ../b >/dev/null; popd
~/a ~
```
