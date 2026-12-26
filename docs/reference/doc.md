# doc

`doc [name]`

Shows the text of each `## name: text` comment line in the files that the shell read and the `desc` of each command of the Lua config, as `name  text` lines; with `name`, only that one.

## Examples

```console
$ echo '## greet: says hi' > f; . ./f; doc greet
greet  says hi
```
