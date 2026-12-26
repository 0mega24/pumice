# unset

`unset [-fv] name...`

Removes each variable `name`, or with `-f` each function; `name[subscript]` removes an element of an array (bash).

| Option | Meaning |
|---|---|
| `-f` | Removes functions. |
| `-v` | Removes variables (the default). |

## Examples

```console
$ A=1; unset A; echo ${A-none}
none
```
