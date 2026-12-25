# Records docs/demo/features/lua-keys.gif: psh.bind: your own keys, to an action or to a Lua function.
# Run from the repo root: make demos TAPES=docs/demo/features/lua-keys.tape

Output docs/demo/features/lua-keys.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' 'psh.bind("ctrl-o", function(line) return line .. " | wc -l" end)' 'psh.bind("alt-u", function(line, cursor) return (line:gsub("%S+$", string.upper)), cursor end)' 'psh.bind("ctrl-x", "UnixLineDiscard")' > .config/pumice/config.lua` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `cat ~/.config/pumice/config.lua` Sleep 400ms Enter Sleep 3500ms
Hide
Type "clear" Enter
Sleep 300ms
Show
Type "psh" Enter Sleep 1500ms
Type "seq 100" Sleep 600ms Ctrl+O Sleep 1000ms Enter Sleep 1500ms
Type "echo shout" Sleep 600ms Alt+U Sleep 1000ms Enter Sleep 1200ms
Type "a line to drop" Sleep 600ms Ctrl+X Sleep 1200ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
