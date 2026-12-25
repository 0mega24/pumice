# Records docs/demo/features/lua-errors.gif: a mistake in config.lua: the file and line are named, and the shell starts with what came before it.
# Run from the repo root: make demos TAPES=docs/demo/features/lua-errors.tape

Output docs/demo/features/lua-errors.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' 'psh.alias("ll", "ls -lh")' 'psh.theme { sugestion = "\27[90m" }' 'psh.alias("la", "ls -A")' > .config/pumice/config.lua` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `cat ~/.config/pumice/config.lua` Sleep 400ms Enter Sleep 3500ms
Hide
Type "clear" Enter
Sleep 300ms
Show
Type "psh" Enter Sleep 1500ms
Sleep 1500ms
Type "alias" Enter Sleep 2000ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
