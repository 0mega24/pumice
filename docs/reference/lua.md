# lua

`lua chunk`

Runs the Lua code `chunk` in the Lua state of the config, `config.lua`; only in an interactive shell, and not in restricted mode.

## Examples

```console
$ lua 'print(1)' 2>/dev/null || echo 'only in an interactive shell'
only in an interactive shell
```
