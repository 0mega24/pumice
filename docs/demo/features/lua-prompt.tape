# Records docs/demo/features/lua-prompt.gif: psh.prompt: a left prompt with a function and an async git segment, a right prompt and a transient one.
# Run from the repo root: make demos TAPES=docs/demo/features/lua-prompt.tape

Output docs/demo/features/lua-prompt.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' 'psh.prompt {' '  left = { function() return (psh.var.PWD:match("[^/]*$")) end,' '    { async = { "git", "branch", "--show-current" }, placeholder = "",' '      render = function(out) return " (" .. out:gsub("\n", "") .. ")" end },' '    " > " },' '  right = function() return os.date("%H:%M") end,' '  transient = "> ",' '}' > .config/pumice/config.lua` Enter
Type `rm ~/.pshrc` Enter
Type `git init -q -b main proj && cd proj` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `cat ~/.config/pumice/config.lua` Sleep 400ms Enter Sleep 3500ms
Hide
Type "clear" Enter
Sleep 300ms
Show
Type "psh" Enter Sleep 1500ms
Type "echo the old prompt shrinks to > after Enter" Enter Sleep 1500ms
Type "git switch -q -c docs" Enter Sleep 1500ms
Type "ls" Enter Sleep 1500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
