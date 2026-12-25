# Records docs/demo/features/lua-theme.gif: psh.theme: your colors for commands, unknown words, strings and suggestions.
# Run from the repo root: make demos TAPES=docs/demo/features/lua-theme.tape

Output docs/demo/features/lua-theme.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' 'psh.theme {' '  command = "\27[1;36m", unknown = "\27[1;31;4m",' '  string = "\27[33m", suggestion = "\27[2;35m",' '}' > .config/pumice/config.lua` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `cat ~/.config/pumice/config.lua` Sleep 400ms Enter Sleep 3500ms
Hide
Type "clear" Enter
Sleep 300ms
Show
Type "psh" Enter Sleep 1500ms
Type `echo "a string" $HOME` Sleep 1500ms Enter Sleep 1000ms
Type "nosuchcmd" Sleep 1500ms Ctrl+U
Type "ech" Sleep 1800ms Ctrl+U Sleep 500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
